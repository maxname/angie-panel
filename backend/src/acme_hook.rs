//! ACME DNS-01 provider hook + provider registry API. Angie's `acme_hook`
//! proxies to [`hook`] on each add/remove step of a provider DNS-01 challenge;
//! we set/delete the `_acme-challenge` TXT via the chosen provider's acme.sh
//! dnsapi plugin and return 2xx so issuance proceeds (non-2xx aborts renewal).
//!
//! The bridge: export the operator's stored credentials as the plugin's env
//! vars, source acme.sh's core helpers + the plugin, and call
//! `dns_<plugin>_add`/`_rm "$fqdn" "$value"`. This is exactly how acme.sh runs
//! them; verified on real Angie + pebble (mock plugin issued a cert) and a real
//! plugin (dns_cf) reaching its provider API standalone.
//!
//! SECURITY: [`hook`] is called by Angie, not a browser — no session. It is
//! exempt from the CSRF/role gate (see `security::is_acme_hook`) and instead
//! authenticated by a high-entropy token in the query string; loopback-only
//! (Host allowlist applies). It does NOTHING without a valid token. The type
//! registry + credential-profile CRUD handlers are ordinary admin-gated
//! endpoints. Credentials live only in the hook child's environment.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::Json;
use hickory_resolver::config::{
    ConnectionConfig, LookupIpStrategy, NameServerConfig, ResolverConfig, ResolverOpts, CLOUDFLARE,
};
use hickory_resolver::lookup::Lookup;
use hickory_resolver::net::runtime::TokioRuntimeProvider;
use hickory_resolver::net::NetError;
use hickory_resolver::proto::rr::rdata::CNAME;
use hickory_resolver::proto::rr::{RData, RecordType};
use hickory_resolver::TokioResolver;
use serde_json::{json, Value};

use crate::auth::AuthUser;
use crate::dns_providers::{self, ProviderDef};
use crate::error::{ApiError, ApiResult};
use crate::settings::KEY_ACME_HOOK_TOKEN;
use crate::state::AppState;

/// Constant-time byte comparison so the token check can't be timed.
fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn header<'a>(h: &'a HeaderMap, name: &str) -> &'a str {
    h.get(name).and_then(|v| v.to_str().ok()).unwrap_or("")
}

async fn setting(state: &AppState, key: &str) -> String {
    crate::repo::get_setting(&state.db, key)
        .await
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// Gather a credential profile's stored values as (env var, value) pairs, keyed
/// by the profile id. `ptype` is the provider TYPE (its fields define which env
/// vars). Returns None if any field is unset (⇒ not configured).
async fn profile_creds(
    state: &AppState,
    profile_id: i64,
    ptype: &ProviderDef,
) -> Option<Vec<(String, String)>> {
    let key = profile_id.to_string();
    // Credentials are sealed at rest; unseal them here (and only here — the
    // generic `setting` helper also serves the un-sealed hook token).
    let secret = crate::secretbox::load_or_create_key(&state.cfg.data_dir).ok()?;
    let mut out = Vec::with_capacity(ptype.fields.len());
    for field in ptype.fields {
        let stored = setting(state, &dns_providers::cred_key(&key, field.env)).await;
        if stored.is_empty() {
            return None;
        }
        let v = match crate::secretbox::open(&secret, &stored) {
            Ok(v) => v,
            Err(e) => {
                tracing::error!(
                    field = field.env,
                    error = %e,
                    "cannot open a stored DNS credential — re-enter it in the panel"
                );
                return None;
            }
        };
        out.push((field.env.to_string(), v));
    }
    Some(out)
}

pub async fn hook(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // 1. Authenticate by the shared token (constant-time). No token → 403, no
    //    side effects.
    let expected = setting(&state, KEY_ACME_HOOK_TOKEN).await;
    let given = params.get("t").map(String::as_str).unwrap_or("");
    if expected.is_empty() || !ct_eq(expected.as_bytes(), given.as_bytes()) {
        return (StatusCode::FORBIDDEN, "forbidden").into_response();
    }

    let action = header(&headers, "x-acme-hook"); // add | remove
    let challenge = header(&headers, "x-acme-challenge"); // dns
    let domain = header(&headers, "x-acme-domain");
    let keyauth = header(&headers, "x-acme-keyauth");

    // Only DNS-01 involves a TXT record; anything else is a no-op success.
    if challenge != "dns" {
        return StatusCode::OK.into_response();
    }

    // 2. Which credential PROFILE? (baked into the hook URL by the generator as
    //    the profile id.) Resolve it → its provider type → the acme.sh plugin.
    let profile_id: i64 = match params.get("provider").and_then(|s| s.parse().ok()) {
        Some(id) => id,
        None => {
            tracing::error!(provider = ?params.get("provider"), "ACME hook: bad profile id");
            return (StatusCode::INTERNAL_SERVER_ERROR, "bad profile").into_response();
        }
    };
    let profile = match crate::repo::get_dns_credential(&state.db, profile_id).await {
        Ok(Some(p)) => p,
        _ => {
            tracing::error!(profile_id, "ACME hook: credential profile not found");
            return (StatusCode::INTERNAL_SERVER_ERROR, "unknown profile").into_response();
        }
    };
    let ptype = match dns_providers::get(&profile.provider) {
        Some(t) => t,
        None => {
            tracing::error!(
                provider = profile.provider,
                "ACME hook: unknown provider type"
            );
            return (StatusCode::INTERNAL_SERVER_ERROR, "unknown provider").into_response();
        }
    };
    let creds = match profile_creds(&state, profile_id, ptype).await {
        Some(c) => c,
        None => {
            tracing::error!(profile_id, "ACME hook: credentials not configured");
            return (StatusCode::INTERNAL_SERVER_ERROR, "no credentials").into_response();
        }
    };

    // acme.sh dnsapi function suffix: "add" | "rm".
    let fn_action = match action {
        "add" => "add",
        "remove" => "rm",
        other => {
            tracing::warn!(action = other, "ACME hook: unknown action");
            return StatusCode::OK.into_response();
        }
    };

    if let Err(e) = run_dnsapi(&state, ptype, fn_action, domain, keyauth, &creds).await {
        tracing::error!(error = %e, profile_id, domain, action, "ACME dnsapi hook failed");
        return (StatusCode::BAD_GATEWAY, "hook failed").into_response();
    }

    // For an `add`, block until the TXT is actually live on the zone's
    // authoritative nameservers before returning. Angie validates the DNS-01
    // challenge immediately after the hook returns and has no propagation wait
    // of its own; every renewal retry uses a fresh keyauth, so a slow DNS
    // provider (e.g. reg.ru, minutes to publish) would otherwise never issue.
    // `rm` needs no wait. The hook's proxy_read_timeout (set by the generator)
    // is sized above PROPAGATION_TIMEOUT so Angie waits for us.
    if fn_action == "add" {
        let fqdn = challenge_fqdn(domain);
        let base = domain.strip_prefix("*.").unwrap_or(domain);
        let p = wait_for_txt_propagation(&fqdn, keyauth, base).await;
        if p.confirmed {
            tracing::info!(
                domain,
                profile_id,
                waited_secs = p.waited.as_secs(),
                "ACME hook: TXT published + visible on authoritative NS"
            );
        } else {
            tracing::warn!(
                domain,
                profile_id,
                waited_secs = p.waited.as_secs(),
                "ACME hook: TXT set but not visible on authoritative NS before timeout — \
                 the CA check may fail; DNS provider may be slow to propagate"
            );
        }
    } else {
        tracing::info!(domain, profile_id, "ACME hook: TXT removed");
    }
    StatusCode::OK.into_response()
}

/// The `_acme-challenge` FQDN for a (possibly wildcard) domain.
fn challenge_fqdn(domain: &str) -> String {
    format!(
        "_acme-challenge.{}",
        domain.strip_prefix("*.").unwrap_or(domain)
    )
}

/// How long the challenge TXT took to become visible on the authoritative
/// nameservers (or that it did not, before the timeout).
struct Propagation {
    confirmed: bool,
    waited: Duration,
}

/// Block until `value` is served for `fqdn`'s TXT by the zone's authoritative
/// nameservers — the source of truth the CA will query — or a timeout. Polling
/// the authoritative servers directly (not a recursive resolver) avoids
/// negative-caching: a recursive resolver can pin "no record" for the zone's
/// negative-TTL long after the record is live.
async fn wait_for_txt_propagation(fqdn: &str, value: &str, base_domain: &str) -> Propagation {
    // Budget generous enough for slow providers. reg.ru is a known-bad case: a
    // freshly-added TXT reaches its ~8 authoritative servers very unevenly
    // (~75s on the fastest, >240s across the whole fleet), and the CA fails if it
    // hits a lagging one — so we wait for full-fleet convergence. Kept below the
    // hook location's proxy_read_timeout (set by the generator) so Angie waits
    // for us. `waited_secs` in the success log is the real convergence time.
    const TIMEOUT: Duration = Duration::from_secs(540);
    const INTERVAL: Duration = Duration::from_secs(10);
    let start = Instant::now();

    // v4-only public meta-resolver to discover the zone's authoritative NS and
    // their addresses. Many self-hosted boxes have no working IPv6, and trying
    // AAAA there just wastes time.
    let opts = resolver_opts();
    // Cloudflare's 1.1.1.1 / 1.0.0.1 (+ their v6 twins), plain UDP with TCP
    // fallback on port 53.
    let meta = match build_resolver(ResolverConfig::udp_and_tcp(&CLOUDFLARE), &opts) {
        Ok(r) => r,
        Err(e) => return resolver_unavailable(e, start),
    };

    // One resolver per authoritative NS. The CA may query ANY of the zone's
    // nameservers, and slow providers publish inconsistently across them
    // (reg.ru: two datacenters, ~8 NS IPs — the record showed on one server
    // while the CA hit a lagging one and failed). So we require the value on
    // EVERY authoritative server before telling Angie to proceed. If the NS
    // can't be discovered, fall back to the recursive meta-resolver.
    let ns_resolvers = match authoritative_ns_resolvers(&meta, base_domain, &opts).await {
        Ok(r) => r,
        Err(e) => return resolver_unavailable(e, start),
    };
    let resolvers: Vec<&TokioResolver> = if ns_resolvers.is_empty() {
        vec![&meta]
    } else {
        ns_resolvers.iter().collect()
    };

    loop {
        let mut all_live = true;
        for r in &resolvers {
            if !txt_contains(r, fqdn, value).await {
                all_live = false;
                break;
            }
        }
        if all_live {
            return Propagation {
                confirmed: true,
                waited: start.elapsed(),
            };
        }
        if start.elapsed() >= TIMEOUT {
            return Propagation {
                confirmed: false,
                waited: start.elapsed(),
            };
        }
        tokio::time::sleep(INTERVAL).await;
    }
}

/// Options shared by the meta-resolver and the per-NS resolvers.
fn resolver_opts() -> ResolverOpts {
    let mut opts = ResolverOpts::default();
    opts.ip_strategy = LookupIpStrategy::Ipv4Only;
    // No caching at all: we poll for a record that is about to appear, so a
    // cached "no record" would defeat the whole wait.
    opts.cache_size = 0;
    // Plain DNS without an EDNS OPT record, as this check has always sent
    // (hickory-resolver 0.26 flipped the default to on).
    opts.edns0 = false;
    opts
}

/// Build a resolver over `cfg`. Fails only if the resolver cannot be set up at
/// all (never on a lookup), which no plain UDP/TCP configuration does today.
fn build_resolver(cfg: ResolverConfig, opts: &ResolverOpts) -> Result<TokioResolver, NetError> {
    TokioResolver::builder_with_config(cfg, TokioRuntimeProvider::default())
        .with_options(opts.clone())
        .build()
}

/// A resolver could not even be constructed, so nothing can be confirmed.
/// Report "not confirmed" rather than skipping a nameserver: the caller logs
/// it the same way as a timeout.
fn resolver_unavailable(e: NetError, start: Instant) -> Propagation {
    tracing::error!(error = %e, "ACME hook: cannot build a DNS resolver for the TXT check");
    Propagation {
        confirmed: false,
        waited: start.elapsed(),
    }
}

/// The record data that answers `lookup`'s own question: records of the
/// queried type and class, owned by the queried name or by the end of its
/// CNAME chain, from any section. The resolver hands back the whole response
/// message, so the match on owner name and type is done here.
fn answer_rdata(lookup: &Lookup) -> impl Iterator<Item = &RData> {
    let query = lookup.query();
    // Follow the CNAME chain (in answer order) to the name finally asked.
    let target = lookup
        .answers()
        .iter()
        .fold(query.name(), |name, r| match &r.data {
            RData::CNAME(CNAME(cname)) if &r.name == name => cname,
            _ => name,
        });
    lookup
        .message()
        .all_sections()
        .filter(move |r| {
            r.dns_class == query.query_class()
                && r.record_type() == query.query_type()
                && (&r.name == query.name() || &r.name == target)
        })
        .map(|r| &r.data)
}

/// A resolver that asks exactly one server at `addr`, no recursion on our side
/// and (via `opts`) no caching. Queries go over UDP; TCP is there only for the
/// one case UDP cannot serve — a truncated (TC) response, which a server sends
/// when the TXT RRset does not fit a 512-byte datagram (several stale challenge
/// values left behind is enough). The query is then repeated over TCP to the
/// same server, so the full RRset is checked instead of the lookup failing and
/// the wait burning its whole budget. A UDP error or timeout does NOT fall
/// back to TCP.
fn single_ns_resolver(addr: SocketAddr, opts: &ResolverOpts) -> Result<TokioResolver, NetError> {
    let mut udp = ConnectionConfig::udp();
    udp.port = addr.port();
    let mut tcp = ConnectionConfig::tcp();
    tcp.port = addr.port();
    let ns = NameServerConfig::new(addr.ip(), true, vec![udp, tcp]);
    build_resolver(ResolverConfig::from_parts(None, vec![], vec![ns]), opts)
}

/// One direct resolver per authoritative nameserver IP of the zone (no
/// recursion, caching disabled). Empty if the NS can't be discovered, so the
/// caller can fall back. Querying each server individually — rather than one
/// resolver over the whole set — lets us insist every server serves the value.
async fn authoritative_ns_resolvers(
    meta: &TokioResolver,
    base_domain: &str,
    opts: &ResolverOpts,
) -> Result<Vec<TokioResolver>, NetError> {
    let mut out = Vec::new();
    let ns = match meta.lookup(format!("{base_domain}."), RecordType::NS).await {
        Ok(n) => n,
        Err(_) => return Ok(out),
    };
    let mut ips: Vec<IpAddr> = Vec::new();
    for rdata in answer_rdata(&ns) {
        if let RData::NS(name) = rdata {
            if let Ok(addrs) = meta.lookup_ip(name.0.to_utf8()).await {
                ips.extend(addrs.iter());
            }
        }
    }
    ips.sort();
    ips.dedup();
    for ip in ips {
        out.push(single_ns_resolver(SocketAddr::new(ip, 53), opts)?);
    }
    Ok(out)
}

/// True if the fqdn's TXT RRset contains exactly `value`.
async fn txt_contains(resolver: &TokioResolver, fqdn: &str, value: &str) -> bool {
    let name = format!("{fqdn}.");
    match resolver.lookup(name, RecordType::TXT).await {
        Ok(lookup) => answer_rdata(&lookup).any(|rdata| {
            if let RData::TXT(txt) = rdata {
                // A TXT record is one or more character-strings; concatenate.
                let joined: Vec<u8> = txt.txt_data.iter().flatten().copied().collect();
                joined == value.as_bytes()
            } else {
                false
            }
        }),
        Err(_) => false,
    }
}

/// Run the provider's acme.sh dnsapi plugin: source acme.sh core + the plugin,
/// then call `dns_<plugin>_<add|rm> "$fqdn" "$value"`. Credentials + paths go in
/// via the child environment only. `plugin`/`fn_action` come from the validated
/// registry / a fixed map (no injection); fqdn/value are passed as positional
/// args, not interpolated into the script.
async fn run_dnsapi(
    state: &AppState,
    provider: &ProviderDef,
    fn_action: &str,
    domain: &str,
    keyauth: &str,
    creds: &[(String, String)],
) -> anyhow::Result<()> {
    let acme_dir = &state.cfg.angie.acme_sh_dir;
    let acme_sh = acme_dir.join("acme.sh");
    let dnsapi = acme_dir.join("dnsapi");
    // acme.sh reads/writes account.conf under HOME/.acme.sh — give it a writable
    // spot inside the panel's data dir.
    let home = state.cfg.data_dir.join("acme-home");
    tokio::fs::create_dir_all(&home).await.ok();

    let fqdn = challenge_fqdn(domain);

    // Script uses positional args ($1 plugin, $2 action) so nothing is
    // interpolated. acme.sh core (sourced) provides _get/_post/… the plugins
    // need. NO `set -eu`: sourcing acme.sh references unset vars, which `set -u`
    // would abort on (verified). Sourcing output is muted; the exit status is the
    // plugin function's own — that is what tells us success/failure.
    const SCRIPT: &str = r#"plugin="$1"; action="$2"
. "$AP_ACME_SH" >/dev/null 2>&1
. "$AP_DNSAPI/dns_${plugin}.sh" >/dev/null 2>&1
"dns_${plugin}_${action}" "$AP_FQDN" "$AP_VALUE""#;

    let mut cmd = tokio::process::Command::new("bash");
    cmd.arg("-c")
        .arg(SCRIPT)
        .arg("bash") // $0
        .arg(provider.plugin)
        .arg(fn_action)
        .env("HOME", &home)
        .env("LE_WORKING_DIR", &home)
        .env("AP_ACME_SH", &acme_sh)
        .env("AP_DNSAPI", &dnsapi)
        .env("AP_FQDN", &fqdn)
        .env("AP_VALUE", keyauth)
        .kill_on_drop(true);
    for (env, value) in creds {
        cmd.env(env, value);
    }

    let out = cmd.output().await?;
    if out.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let tail: String = stderr.lines().rev().take(3).collect::<Vec<_>>().join(" | ");
        anyhow::bail!("dns_{}_{} failed: {tail}", provider.plugin, fn_action);
    }
}

// -------------------------------------------- provider types + profiles API

/// GET /api/dns-providers — the static registry of provider TYPES (id, label,
/// credential fields). Used by the UI to build the "add profile" form.
pub async fn list_providers(_u: AuthUser) -> ApiResult<Json<Value>> {
    let providers: Vec<Value> = dns_providers::PROVIDERS
        .iter()
        .map(|p| {
            json!({
                "id": p.id,
                "label": p.label,
                "fields": p.fields.iter().map(|f| json!({"env": f.env, "label": f.label})).collect::<Vec<_>>(),
            })
        })
        .collect();
    Ok(Json(json!({ "providers": providers })))
}

/// Serialise a profile with its provider label + configured flag.
async fn profile_json(state: &AppState, c: &crate::model::DnsCredential) -> Value {
    let ptype = dns_providers::get(&c.provider);
    let configured = match ptype {
        Some(t) => profile_creds(state, c.id, t).await.is_some(),
        None => false,
    };
    json!({
        "id": c.id,
        "provider": c.provider,
        "provider_label": ptype.map(|t| t.label).unwrap_or(&c.provider),
        "name": c.name,
        "configured": configured,
    })
}

/// GET /api/dns-credentials — the operator's credential profiles.
pub async fn list_credentials(
    _u: AuthUser,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Value>> {
    let rows = crate::repo::list_dns_credentials(&state.db).await?;
    let mut profiles = Vec::with_capacity(rows.len());
    for c in &rows {
        profiles.push(profile_json(&state, c).await);
    }
    Ok(Json(json!({ "credentials": profiles })))
}

#[derive(serde::Deserialize)]
pub struct CreateCredentialBody {
    provider: String,
    name: String,
    #[serde(default)]
    credentials: HashMap<String, String>,
}

/// POST /api/dns-credentials — create a profile (provider type + name) and store
/// its credentials. Only the type's own credential fields are accepted.
pub async fn create_credential(
    _u: AuthUser,
    State(state): State<Arc<AppState>>,
    Json(body): Json<CreateCredentialBody>,
) -> ApiResult<Json<Value>> {
    let input = crate::model::validate_dns_credential_input(crate::model::DnsCredentialInput {
        provider: body.provider,
        name: body.name,
    })?;
    let ptype = dns_providers::get(&input.provider).expect("validated");
    reject_unknown_fields(ptype, &body.credentials)?;
    let id = crate::repo::insert_dns_credential(&state.db, &input).await?;
    store_creds(&state, id, &body.credentials).await?;
    let profile = crate::repo::get_dns_credential(&state.db, id)
        .await?
        .expect("just inserted");
    Ok(Json(profile_json(&state, &profile).await))
}

#[derive(serde::Deserialize)]
pub struct UpdateCredentialBody {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    credentials: Option<HashMap<String, String>>,
}

/// PUT /api/dns-credentials/{id} — rename and/or update a profile's credentials.
pub async fn update_credential(
    _u: AuthUser,
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
    Json(body): Json<UpdateCredentialBody>,
) -> ApiResult<Json<Value>> {
    let profile = crate::repo::get_dns_credential(&state.db, id)
        .await?
        .ok_or_else(|| ApiError::not_found(format!("no DNS credential profile #{id}")))?;
    let ptype = dns_providers::get(&profile.provider)
        .ok_or_else(|| ApiError::internal("profile has an unknown provider type"))?;

    if let Some(name) = body.name {
        // Reuse the input validator for the name (provider is unchanged).
        let checked =
            crate::model::validate_dns_credential_input(crate::model::DnsCredentialInput {
                provider: profile.provider.clone(),
                name,
            })?;
        crate::repo::update_dns_credential_name(&state.db, id, &checked.name).await?;
    }
    if let Some(creds) = &body.credentials {
        reject_unknown_fields(ptype, creds)?;
        store_creds(&state, id, creds).await?;
    }
    let updated = crate::repo::get_dns_credential(&state.db, id)
        .await?
        .expect("exists");
    Ok(Json(profile_json(&state, &updated).await))
}

/// DELETE /api/dns-credentials/{id} — remove a profile (and its stored creds).
/// Blocked while a certificate references it.
pub async fn delete_credential(
    _u: AuthUser,
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    if crate::repo::dns_credential_in_use(&state.db, id).await? {
        return Err(ApiError::new(
            axum::http::StatusCode::CONFLICT,
            "in_use",
            "a certificate uses this DNS provider profile; detach it first",
        ));
    }
    if !crate::repo::delete_dns_credential(&state.db, id).await? {
        return Err(ApiError::not_found(format!(
            "no DNS credential profile #{id}"
        )));
    }
    Ok(Json(json!({ "ok": true })))
}

/// Reject any credential key that is not one of the provider type's fields.
fn reject_unknown_fields(ptype: &ProviderDef, creds: &HashMap<String, String>) -> ApiResult<()> {
    for env in creds.keys() {
        if !ptype.fields.iter().any(|f| f.env == env) {
            return Err(ApiError::bad_request(
                "unknown_field",
                format!("'{env}' is not a credential field of {}", ptype.id),
            ));
        }
    }
    Ok(())
}

/// Store a profile's credentials (write-only) under `dns_cred:<id>:<env>`,
/// sealed with the data-dir key so a database that travels without that key
/// (backup, snapshot, copied panel.db) carries ciphertext rather than the
/// provider's API token. See `secretbox` for what this does and does not buy.
async fn store_creds(state: &AppState, id: i64, creds: &HashMap<String, String>) -> ApiResult<()> {
    let key = id.to_string();
    let secret =
        crate::secretbox::load_or_create_key(&state.cfg.data_dir).map_err(ApiError::internal)?;
    for (env, value) in creds {
        let sealed = crate::secretbox::seal(&secret, value.trim()).map_err(ApiError::internal)?;
        crate::repo::set_setting(&state.db, &dns_providers::cred_key(&key, env), &sealed)
            .await
            .map_err(ApiError::internal)?;
    }
    Ok(())
}

/// Seal any credential still stored in the clear from before encryption landed.
/// Runs once at startup; after it, no plaintext token remains in the settings
/// table. Idempotent — already-sealed values are skipped.
pub async fn seal_legacy_credentials(state: &AppState) -> anyhow::Result<usize> {
    let all = crate::repo::all_settings(&state.db).await?;
    let legacy: Vec<(String, String)> = all
        .into_iter()
        .filter(|(k, v)| dns_providers::is_cred_key(k) && !crate::secretbox::is_sealed(v))
        .collect();
    if legacy.is_empty() {
        return Ok(0);
    }
    let secret = crate::secretbox::load_or_create_key(&state.cfg.data_dir)?;
    let mut sealed_count = 0;
    for (k, v) in legacy {
        let sealed = crate::secretbox::seal(&secret, &v)?;
        crate::repo::set_setting(&state.db, &k, &sealed).await?;
        sealed_count += 1;
    }
    Ok(sealed_count)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    use hickory_resolver::proto::op::{Message, OpCode, ResponseCode};
    use hickory_resolver::proto::rr::rdata::{SOA, TXT};
    use hickory_resolver::proto::rr::{Name, Record};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, UdpSocket};

    use super::*;

    const FQDN: &str = "_acme-challenge.example.test";
    const VALUE: &str = "LoqXcYV8q5ONbJQxbmR7SCTNo3tiAXDfowyjxAjEuX0";

    /// What the fake authoritative server saw and how it should answer.
    #[derive(Default)]
    struct FakeNs {
        /// Serve the TXT RRset (true) or NXDOMAIN + SOA (false).
        live: AtomicBool,
        /// Answer over UDP with the TC flag and no records, as a server does
        /// when the RRset does not fit the datagram. TCP still answers in full.
        truncate_udp: AtomicBool,
        /// Receive UDP queries but never answer them (a lost datagram).
        drop_udp: AtomicBool,
        /// Queries received over UDP.
        queries: AtomicUsize,
        /// Queries received over TCP.
        tcp_queries: AtomicUsize,
        /// Any query carried an EDNS OPT record.
        saw_edns: AtomicBool,
        /// Any query was not for `FQDN` TXT with a single question.
        saw_other_question: AtomicBool,
    }

    impl FakeNs {
        /// Note what the query looked like and build the full answer to it:
        /// NXDOMAIN with a one-hour negative TTL while not `live`, otherwise
        /// the TXT RRset — a stale value, then the wanted one split across two
        /// character-strings.
        fn answer(&self, wire: &[u8]) -> Message {
            let request = Message::from_vec(wire).unwrap();
            if request.edns.is_some() {
                self.saw_edns.store(true, Ordering::SeqCst);
            }
            let query = request.queries[0].clone();
            let name = query.name().clone();
            if request.queries.len() != 1
                || query.query_type() != RecordType::TXT
                || name != Name::from_ascii(format!("{FQDN}.")).unwrap()
            {
                self.saw_other_question.store(true, Ordering::SeqCst);
            }

            let mut response = Message::response(request.metadata.id, OpCode::Query);
            response.metadata.authoritative = true;
            response.add_query(query);
            if self.live.load(Ordering::SeqCst) {
                let (head, tail) = VALUE.split_at(10);
                response.add_answer(Record::from_rdata(
                    name.clone(),
                    60,
                    RData::TXT(TXT::try_new(["stale-value".as_bytes()].into_iter()).unwrap()),
                ));
                response.add_answer(Record::from_rdata(
                    name,
                    60,
                    RData::TXT(
                        TXT::try_new([head.as_bytes(), tail.as_bytes()].into_iter()).unwrap(),
                    ),
                ));
            } else {
                let zone = Name::from_ascii("example.test.").unwrap();
                response.metadata.response_code = ResponseCode::NXDomain;
                response.add_authority(Record::from_rdata(
                    zone,
                    3600,
                    RData::SOA(SOA::new(
                        Name::from_ascii("ns1.example.test.").unwrap(),
                        Name::from_ascii("hostmaster.example.test.").unwrap(),
                        1,
                        7200,
                        3600,
                        1_209_600,
                        3600,
                    )),
                ));
            }
            response
        }
    }

    /// A fake "authoritative nameserver" on loopback, listening on the same
    /// port over UDP and TCP like a real one. While not `live` it answers
    /// NXDOMAIN with a one-hour negative TTL — exactly the answer a caching
    /// resolver would pin; once `live` it serves the TXT RRset.
    async fn spawn_fake_ns(state: Arc<FakeNs>) -> SocketAddr {
        // An ephemeral TCP port whose UDP twin is free too.
        let (listener, socket) = loop {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            if let Ok(socket) = UdpSocket::bind(listener.local_addr().unwrap()).await {
                break (listener, socket);
            }
        };
        let addr = socket.local_addr().unwrap();

        let udp_state = state.clone();
        tokio::spawn(async move {
            let mut buf = [0u8; 1500];
            loop {
                let (n, peer) = socket.recv_from(&mut buf).await.unwrap();
                udp_state.queries.fetch_add(1, Ordering::SeqCst);
                let mut response = udp_state.answer(&buf[..n]);
                if udp_state.drop_udp.load(Ordering::SeqCst) {
                    continue;
                }
                if udp_state.truncate_udp.load(Ordering::SeqCst) {
                    response.metadata.truncation = true;
                    response.answers.clear();
                }
                socket
                    .send_to(&response.to_vec().unwrap(), peer)
                    .await
                    .unwrap();
            }
        });

        tokio::spawn(async move {
            loop {
                let (mut stream, _) = listener.accept().await.unwrap();
                let state = state.clone();
                tokio::spawn(async move {
                    // DNS over TCP: each message is prefixed by its length.
                    // The client closing the connection ends the loop.
                    while let Ok(len) = stream.read_u16().await {
                        let mut wire = vec![0u8; usize::from(len)];
                        stream.read_exact(&mut wire).await.unwrap();
                        state.tcp_queries.fetch_add(1, Ordering::SeqCst);
                        let response = state.answer(&wire).to_vec().unwrap();
                        stream
                            .write_u16(u16::try_from(response.len()).unwrap())
                            .await
                            .unwrap();
                        stream.write_all(&response).await.unwrap();
                    }
                });
            }
        });
        addr
    }

    /// The propagation wait re-asks the same resolver until the record shows
    /// up, so a "no such name" answer must never be remembered — however long
    /// its negative TTL — and every poll must reach the server.
    #[tokio::test]
    async fn txt_check_sees_a_record_published_after_a_negative_answer() {
        let state = Arc::new(FakeNs::default());
        let addr = spawn_fake_ns(state.clone()).await;
        let resolver = single_ns_resolver(addr, &resolver_opts()).unwrap();

        assert!(!txt_contains(&resolver, FQDN, VALUE).await);
        assert!(!txt_contains(&resolver, FQDN, VALUE).await);
        assert_eq!(state.queries.load(Ordering::SeqCst), 2);

        state.live.store(true, Ordering::SeqCst);
        assert!(txt_contains(&resolver, FQDN, VALUE).await);
        // Still asked the server, not a cache, once the record is live.
        assert!(txt_contains(&resolver, FQDN, VALUE).await);
        assert_eq!(state.queries.load(Ordering::SeqCst), 4);

        // And a record that is withdrawn again is noticed just the same.
        state.live.store(false, Ordering::SeqCst);
        assert!(!txt_contains(&resolver, FQDN, VALUE).await);
        assert_eq!(state.queries.load(Ordering::SeqCst), 5);

        // Complete UDP answers — negative ones included — never go to TCP.
        assert_eq!(state.tcp_queries.load(Ordering::SeqCst), 0);
        assert!(!state.saw_edns.load(Ordering::SeqCst));
        assert!(!state.saw_other_question.load(Ordering::SeqCst));
    }

    /// Only the exact value counts: a different value in the same RRset, or a
    /// prefix of the right one, is not a published challenge.
    #[tokio::test]
    async fn txt_check_requires_the_exact_value() {
        let state = Arc::new(FakeNs::default());
        state.live.store(true, Ordering::SeqCst);
        let addr = spawn_fake_ns(state.clone()).await;
        let resolver = single_ns_resolver(addr, &resolver_opts()).unwrap();

        assert!(txt_contains(&resolver, FQDN, VALUE).await);
        assert!(txt_contains(&resolver, FQDN, "stale-value").await);
        assert!(!txt_contains(&resolver, FQDN, &VALUE[..10]).await);
        assert!(!txt_contains(&resolver, FQDN, "another-value").await);
    }

    /// A TXT RRset too big for a UDP datagram comes back truncated (TC, no
    /// records). The check must repeat the query over TCP to the same server
    /// and judge the full RRset — not treat it as "not published yet" and wait
    /// out the whole propagation budget.
    #[tokio::test]
    async fn txt_check_retries_a_truncated_udp_answer_over_tcp() {
        let state = Arc::new(FakeNs::default());
        state.live.store(true, Ordering::SeqCst);
        state.truncate_udp.store(true, Ordering::SeqCst);
        let addr = spawn_fake_ns(state.clone()).await;
        let resolver = single_ns_resolver(addr, &resolver_opts()).unwrap();

        assert!(txt_contains(&resolver, FQDN, VALUE).await);
        // UDP was asked first and exactly once, then TCP exactly once.
        assert_eq!(state.queries.load(Ordering::SeqCst), 1);
        assert_eq!(state.tcp_queries.load(Ordering::SeqCst), 1);

        // The value still has to be the exact one, and a record that is not
        // there over TCP either is still "not published".
        assert!(!txt_contains(&resolver, FQDN, "another-value").await);
        state.live.store(false, Ordering::SeqCst);
        assert!(!txt_contains(&resolver, FQDN, VALUE).await);

        // Every poll starts over UDP again — nothing is remembered.
        assert_eq!(state.queries.load(Ordering::SeqCst), 3);
        assert_eq!(state.tcp_queries.load(Ordering::SeqCst), 3);

        assert!(!state.saw_edns.load(Ordering::SeqCst));
        assert!(!state.saw_other_question.load(Ordering::SeqCst));
    }

    /// TCP is for truncated answers only. A UDP query that gets no answer at
    /// all is a failed poll, retried over UDP — the TXT is still there over
    /// TCP here, and must not be picked up that way.
    #[tokio::test]
    async fn txt_check_does_not_use_tcp_when_udp_times_out() {
        let state = Arc::new(FakeNs::default());
        state.live.store(true, Ordering::SeqCst);
        state.drop_udp.store(true, Ordering::SeqCst);
        let addr = spawn_fake_ns(state.clone()).await;
        // Same options as production, only a shorter per-query timeout so the
        // test does not sit through the real 5 s twice.
        let mut opts = resolver_opts();
        opts.timeout = Duration::from_millis(300);
        let resolver = single_ns_resolver(addr, &opts).unwrap();

        assert!(!txt_contains(&resolver, FQDN, VALUE).await);
        assert!(state.queries.load(Ordering::SeqCst) >= 1);
        assert_eq!(state.tcp_queries.load(Ordering::SeqCst), 0);

        // The server answering again is picked up on the next poll, over UDP.
        state.drop_udp.store(false, Ordering::SeqCst);
        assert!(txt_contains(&resolver, FQDN, VALUE).await);
        assert_eq!(state.tcp_queries.load(Ordering::SeqCst), 0);
    }
}
