//! Golden + property tests for the generator. The golden files live under
//! `tests/golden/` and are asserted byte-for-byte; regenerate them with
//! `UPDATE_GOLDEN=1 cargo test -p angie-panel generator::tests` after an
//! intentional template change, then review the diff.

use std::path::PathBuf;

use super::*;
use crate::model::{
    BalanceMethod, CustomHeader, CustomLocation, DeadHost, ErrorPage, ErrorPages, ForwardAuth,
    GeoMode, GeoPolicy, Gzip, HeaderDirection, Maintenance, Mtls, ProxyHost, ProxyTuning,
    RateLimit, RedirectHost, RedirectScheme, Scheme, SniRoute, SniRouter, Stream, StreamTls,
    Upstream, UpstreamPool, UpstreamServer,
};

// --------------------------------------------------------------- fixtures

fn snippets_dir() -> PathBuf {
    PathBuf::from("/usr/share/angie-panel/snippets")
}

const TEST_ACCOUNT_KEY: &str = "/var/lib/angie/acme/angie-panel-account.key";

fn public_dir() -> PathBuf {
    PathBuf::from("/var/lib/angie-panel/public")
}

fn settings(default_site: DefaultSite, ipv6: bool) -> EffectiveSettings {
    EffectiveSettings {
        default_site,
        ipv6_enabled: ipv6,
        resolvers: vec!["127.0.0.53".into()],
    }
}

/// A minimal host: every optional toggle off, except the ones the product
/// turns on by default (http2, force_ssl). Callers mutate fields they care
/// about. force_ssl is inert here until a caller attaches a ready certificate.
fn base_host(id: i64, domain: &str) -> ProxyHost {
    ProxyHost {
        id,
        domains: vec![domain.to_string()],
        forward_scheme: Scheme::Http,
        forward_host: "192.168.1.10".into(),
        forward_port: 8080,
        websockets_upgrade: false,
        block_exploits: false,
        cache_assets: false,
        http2: true,
        http3: false,
        force_ssl: true,
        hsts: false,
        hsts_subdomains: false,
        trust_forwarded_proto: false,
        certificate_id: None,
        access_list_id: None,
        locations: vec![],
        advanced_snippet: None,
        rate_limit: RateLimit::default(),
        upstream: Upstream::default(),
        upstream_pool_id: None,
        mtls: Mtls::default(),
        forward_auth: ForwardAuth::default(),
        custom_headers: vec![],
        maintenance: Maintenance::default(),
        gzip: Gzip::default(),
        error_pages: ErrorPages::default(),
        proxy_tuning: ProxyTuning::default(),
        health_checks: vec![],
        enabled: true,
        created_at: 0,
        updated_at: 0,
    }
}

/// A host that proxies to shared pool `pool_id` — stored the way validation
/// leaves it: no target of its own.
fn pooled_host(id: i64, domain: &str, pool_id: i64) -> ProxyHost {
    let mut host = base_host(id, domain);
    host.forward_host = String::new();
    host.forward_port = 0;
    host.upstream_pool_id = Some(pool_id);
    host
}

fn pool_server(host: &str, port: u16) -> UpstreamServer {
    UpstreamServer {
        host: host.into(),
        port,
        weight: 1,
        backup: false,
        down: false,
    }
}

/// A round-robin pool at the passive-health defaults.
fn base_pool(id: i64, name: &str, servers: Vec<UpstreamServer>) -> UpstreamPool {
    UpstreamPool {
        id,
        name: name.into(),
        servers,
        method: BalanceMethod::RoundRobin,
        max_fails: 1,
        fail_timeout_secs: 10,
        created_at: 0,
        updated_at: 0,
    }
}

fn input(
    hosts: Vec<ProxyHost>,
    certs: Vec<Certificate>,
    settings: EffectiveSettings,
) -> GeneratorInput {
    input_acl(hosts, certs, settings, vec![])
}

fn input_acl(
    hosts: Vec<ProxyHost>,
    certs: Vec<Certificate>,
    settings: EffectiveSettings,
    access_lists: Vec<AccessList>,
) -> GeneratorInput {
    GeneratorInput {
        hosts,
        settings,
        snippets_dir: snippets_dir(),
        status_port: 8100,
        public_dir: public_dir(),
        certificates: certs,
        acme_socket_dir: PathBuf::from("/run/angie-panel"),
        acme_hook_target: "127.0.0.1:8080".into(),
        acme_hook_token: "testtoken".into(),
        access_lists,
        upstream_pools: vec![],
        http_d_dir: PathBuf::from("/etc/angie/http.d"),
        redirect_hosts: vec![],
        dead_hosts: vec![],
        streams: vec![],
        sni_routers: vec![],
        bans: vec![],
        geo_policy: GeoPolicy::default(),
        geo_cidrs: vec![],
    }
}

/// A TCP-only stream forward. Callers flip tcp/udp/enabled as needed.
fn base_stream(id: i64, incoming_port: u16, forward_host: &str, forward_port: u16) -> Stream {
    Stream {
        id,
        incoming_port,
        forward_host: forward_host.into(),
        forward_port,
        tcp: true,
        udp: false,
        tls: StreamTls::None,
        certificate_id: None,
        enabled: true,
        created_at: 0,
        updated_at: 0,
    }
}

/// A ready ECDSA http-01 certificate named `name` covering `domains`.
fn ready_cert(id: i64, name: &str, domains: &[&str]) -> Certificate {
    Certificate {
        id,
        name: name.into(),
        domains: domains.iter().map(|s| s.to_string()).collect(),
        challenge: "http".into(),
        key_type: "ecdsa".into(),
        email: None,
        directory: LE_PROD_DIRECTORY.into(),
        account_key: None,
        eab: None,
        enabled: true,
        ready: true,
        dns_provider: None,
    }
}

/// Assert a single generated file matches its committed golden. Set
/// UPDATE_GOLDEN=1 to (re)write the golden instead of asserting.
#[track_caller]
fn assert_golden(name: &str, actual: &str) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name);
    if std::env::var("UPDATE_GOLDEN").is_ok() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, actual).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "missing golden {}: {e} (run with UPDATE_GOLDEN=1)",
            path.display()
        )
    });
    assert_eq!(
        actual,
        expected,
        "generated output for {name} does not match golden {}",
        path.display()
    );
}

fn only_host_file(files: &FileSet) -> (&String, &String) {
    files
        .iter()
        .find(|(k, _)| k.starts_with("20-host-"))
        .expect("expected exactly one host file")
}

// --------------------------------------------------------------- golden tests

#[test]
fn golden_00_panel() {
    let files = generate(&input(
        vec![],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    assert_golden("00-panel.conf", &files["00-panel.conf"]);
}

#[test]
fn golden_10_acme_empty() {
    let files = generate(&input(
        vec![],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    assert_golden("10-acme.conf", &files["10-acme.conf"]);
}

#[test]
fn golden_10_acme_clients() {
    // http-01 (default), dns-01 wildcard (staging), and a paused rsa cert —
    // exercises directory URL, challenge/key_type params, enabled=off,
    // acme_dns_port, and the unix-socket collector blocks.
    let http = ready_cert(1, "web", &["app.example.com", "www.example.com"]);
    let mut wild = ready_cert(2, "wild", &["*.example.com", "example.com"]);
    wild.challenge = "dns".into();
    wild.directory = LE_STAGING_DIRECTORY.into();
    wild.email = Some("admin@example.com".into());
    let mut paused = ready_cert(3, "legacy", &["old.example.com"]);
    paused.key_type = "rsa".into();
    paused.enabled = false;

    let files = generate(&input(
        vec![],
        vec![http, wild, paused],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    assert_golden("10-acme-clients.conf", &files["10-acme.conf"]);
}

#[test]
fn acme_client_carries_ca_account_key_and_eab() {
    // A non-LE CA with EAB, on the shared account key: all three land on the
    // acme_client line, and the result stays lint-clean (account_key is pinned).
    let mut cert = ready_cert(1, "web", &["app.example.com"]);
    cert.directory = "https://acme.zerossl.com/v2/DV90".into();
    cert.account_key = Some(TEST_ACCOUNT_KEY.into());
    cert.eab = Some("kid_1:aGVsbG8".into());
    let files = generate(&input(
        vec![],
        vec![cert],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    assert!(
        files["10-acme.conf"].contains(&format!(
            "acme_client web https://acme.zerossl.com/v2/DV90 \
             account_key={TEST_ACCOUNT_KEY} eab=kid_1:aGVsbG8;"
        )),
        "{}",
        files["10-acme.conf"]
    );
    let policy = lint::LintPolicy {
        snippets_dir: snippets_dir(),
        public_dir: public_dir(),
        allow_advanced_snippets: true,
        acme_account_key: PathBuf::from(TEST_ACCOUNT_KEY),
        allow_loopback_upstreams: false,
    };
    let violations = lint::check_fileset(&files, &policy);
    assert!(violations.is_empty(), "{violations:#?}");
}

#[test]
fn golden_acme_dns_provider_hook() {
    // A wildcard DNS-01 cert fulfilled via a provider hook: the collector gains
    // an @acme_hook_location that proxies to the panel with the credential
    // profile id, and acme_dns_port is NOT emitted (Angie doesn't answer DNS).
    // Verified on real Angie + pebble: the hook sets the TXT and the cert issues.
    let mut wild = ready_cert(1, "web", &["*.example.com", "example.com"]);
    wild.challenge = "dns".into();
    wild.dns_provider = Some("7".into()); // credential-profile id
    let files = generate(&input(
        vec![],
        vec![wild],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let acme = &files["10-acme.conf"];
    assert!(
        !acme.contains("acme_dns_port"),
        "provider certs must not self-answer DNS"
    );
    assert!(acme.contains("location @acme_hook_location"));
    // The hook's URI (path + query) lives on the acme_hook directive's `uri=`
    // parameter — evaluated by the ACME module at hook time — so proxy_pass
    // carries no URI part, which Angie forbids inside a named location. This is
    // the documented Angie pattern and works at runtime (a `set` variable does
    // not: it isn't populated in the hook's internal request).
    // The hook URI must match the real route: the API router is nested under
    // /api, so it is /api/acme/hook (is_acme_hook gates exactly that path).
    assert!(acme.contains("acme_hook web uri=/api/acme/hook?t=testtoken&provider=7;"));
    assert!(acme.contains("proxy_pass http://127.0.0.1:8080;"));
    // The hook blocks until the TXT propagates; Angie must wait for it.
    assert!(acme.contains("proxy_read_timeout 560s;"));
    assert!(acme.contains("proxy_set_header X-Acme-Keyauth $acme_hook_keyauth;"));
    assert_golden("10-acme-hook.conf", acme);
    // The hook's proxy_pass targets the panel's own /acme/hook endpoint; the
    // linter exempts it via the preceding acme_hook directive (only the status
    // port stays denied) — the whole fileset is lint-clean.
    let policy = lint::LintPolicy {
        snippets_dir: snippets_dir(),
        public_dir: public_dir(),
        allow_advanced_snippets: true,
        acme_account_key: PathBuf::from(TEST_ACCOUNT_KEY),
        allow_loopback_upstreams: false,
    };
    let violations = lint::check_fileset(&files, &policy);
    assert!(
        violations.is_empty(),
        "provider-hook fileset must lint clean, got: {violations:#?}"
    );
}

#[test]
fn acme_dns_port_still_emitted_for_self_answered() {
    // A self-answered dns cert (no provider) keeps acme_dns_port; a provider one
    // alongside it doesn't add a hook to the self-answered block.
    let mut selfans = ready_cert(1, "web", &["*.a.example.com"]);
    selfans.challenge = "dns".into();
    let files = generate(&input(
        vec![],
        vec![selfans],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let acme = &files["10-acme.conf"];
    assert!(acme.contains("acme_dns_port 53;"));
    assert!(!acme.contains("@acme_hook_location"));
}

#[test]
fn golden_default_site_variants() {
    let cases = [
        (DefaultSite::NotFound, "05-default-notfound.conf"),
        (DefaultSite::Drop444, "05-default-drop444.conf"),
        (
            DefaultSite::Redirect("https://example.com/".into()),
            "05-default-redirect.conf",
        ),
        (DefaultSite::Html, "05-default-html.conf"),
    ];
    for (site, golden) in cases {
        let files = generate(&input(vec![], vec![], settings(site, false))).unwrap();
        assert_golden(golden, &files["05-default.conf"]);
    }
}

#[test]
fn golden_default_site_ipv6() {
    // The ipv6 flag adds [::]:80 / [::]:443 listen lines.
    let files = generate(&input(
        vec![],
        vec![],
        settings(DefaultSite::NotFound, true),
    ))
    .unwrap();
    assert_golden("05-default-ipv6.conf", &files["05-default.conf"]);
}

#[test]
fn golden_plain_http_host() {
    let host = base_host(1, "app.example.com");
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (name, body) = only_host_file(&files);
    assert_eq!(name, "20-host-1-app-example-com.conf");
    assert_golden("20-host-plain-http.conf", body);
}

#[test]
fn golden_host_load_balanced() {
    // Primary + two extra servers, least_conn, weights, a backup, a down, and
    // tuned passive health (max_fails/fail_timeout on every peer).
    let mut host = base_host(4, "lb.example.com");
    host.upstream = Upstream {
        method: BalanceMethod::LeastConn,
        primary_weight: 3,
        max_fails: 2,
        fail_timeout_secs: 20,
        servers: vec![
            UpstreamServer {
                host: "10.0.0.2".into(),
                port: 8080,
                weight: 1,
                backup: false,
                down: false,
            },
            UpstreamServer {
                host: "10.0.0.3".into(),
                port: 8080,
                weight: 1,
                backup: true,
                down: false,
            },
        ],
    };
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert_golden("20-host-load-balanced.conf", body);
}

#[test]
fn golden_shared_upstream_pool() {
    // Two hosts proxy to the same pool: it is defined ONCE, in its own file,
    // and each host's proxy_pass names it — no per-host upstream block. The
    // pool carries everything a host's own upstream can: method, weights, a
    // backup, a down peer, tuned passive health.
    let mut tuned = base_pool(
        3,
        "app backends",
        vec![
            UpstreamServer {
                weight: 3,
                ..pool_server("10.0.0.2", 8080)
            },
            UpstreamServer {
                backup: true,
                ..pool_server("10.0.0.3", 8080)
            },
            UpstreamServer {
                down: true,
                ..pool_server("app.internal", 9000)
            },
        ],
    );
    tuned.method = BalanceMethod::LeastConn;
    tuned.max_fails = 2;
    tuned.fail_timeout_secs = 20;
    let plain = base_pool(5, "api", vec![pool_server("10.0.1.1", 3000)]);

    let mut https_host = pooled_host(12, "b.example.com", 3);
    https_host.forward_scheme = Scheme::Https;
    let mut inp = input(
        vec![
            pooled_host(11, "a.example.com", 3),
            https_host,
            pooled_host(13, "api.example.com", 5),
        ],
        vec![],
        settings(DefaultSite::NotFound, false),
    );
    inp.upstream_pools = vec![plain, tuned];
    let files = generate(&inp).unwrap();

    // Sorted by id whatever order the pools arrive in, one block each.
    assert_golden("17-upstream-pools.conf", &files["17-upstream-pools.conf"]);
    assert_golden(
        "20-host-shared-pool.conf",
        &files["20-host-11-a-example-com.conf"],
    );
    // The scheme stays the host's: the same pool can be reached over TLS.
    let b = &files["20-host-12-b-example-com.conf"];
    assert!(b.contains("proxy_pass https://pool_3;"), "{b}");
    assert!(!b.contains("upstream host_12"), "{b}");

    let policy = lint::LintPolicy {
        snippets_dir: snippets_dir(),
        public_dir: public_dir(),
        allow_advanced_snippets: false,
        acme_account_key: PathBuf::from(TEST_ACCOUNT_KEY),
        allow_loopback_upstreams: false,
    };
    let violations = lint::check_fileset(&files, &policy);
    assert!(violations.is_empty(), "{violations:#?}");
}

#[test]
fn upstream_pool_emitted_only_while_an_enabled_host_uses_it() {
    // An `upstream` block resolves its hostnames when the config loads, so a
    // pool nothing proxies to must not be emitted: a stale hostname in a parked
    // pool would fail `angie -t` and block every apply.
    let pools = vec![
        base_pool(1, "used", vec![pool_server("10.0.0.2", 80)]),
        base_pool(2, "parked", vec![pool_server("gone.internal", 80)]),
        base_pool(3, "only-disabled", vec![pool_server("10.0.0.4", 80)]),
    ];
    let mut disabled = pooled_host(22, "off.example.com", 3);
    disabled.enabled = false;
    let mut inp = input(
        vec![pooled_host(21, "on.example.com", 1), disabled],
        vec![],
        settings(DefaultSite::NotFound, false),
    );
    inp.upstream_pools = pools.clone();
    let files = generate(&inp).unwrap();
    let body = &files["17-upstream-pools.conf"];
    assert!(body.contains("upstream pool_1 {"), "{body}");
    assert!(!body.contains("pool_2"), "{body}");
    assert!(!body.contains("pool_3"), "{body}");

    // No host on a pool at all → no file, like the other optional ones.
    let mut inp = input(
        vec![base_host(23, "own.example.com")],
        vec![],
        settings(DefaultSite::NotFound, false),
    );
    inp.upstream_pools = pools;
    let files = generate(&inp).unwrap();
    assert!(!files.contains_key("17-upstream-pools.conf"));
}

#[test]
fn dangling_upstream_pool_reference_fails_generation() {
    // Cannot happen through the API (checked on write, held by a foreign key).
    // If it does, refuse to generate: emitting `proxy_pass http://pool_9` with
    // no such upstream would make Angie resolve "pool_9" as a hostname.
    let inp = input(
        vec![pooled_host(31, "lost.example.com", 9)],
        vec![],
        settings(DefaultSite::NotFound, false),
    );
    let err = generate(&inp).unwrap_err().to_string();
    assert!(err.contains("upstream pool #9"), "{err}");
}

#[test]
fn plain_host_upstream_unchanged() {
    // A default upstream must emit exactly the classic single-server block.
    let files = generate(&input(
        vec![base_host(9, "plain.example.com")],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert!(
        body.contains("upstream host_9 {\n    zone host_9 64k;\n    server 192.168.1.10:8080;\n}")
    );
    assert!(!body.contains("least_conn"));
    assert!(!body.contains("max_fails"));
}

#[test]
fn golden_host_rate_limited() {
    // Requests/sec + burst + nodelay AND a per-IP connection cap.
    let mut host = base_host(2, "api.example.com");
    host.rate_limit = RateLimit {
        enabled: true,
        rps: 10,
        burst: 20,
        nodelay: true,
        conn: 5,
    };
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    // The zone file is emitted with both zones.
    assert_golden("15-rate-limits.conf", &files["15-rate-limits.conf"]);
    // The host server block carries the limit_req/limit_conn directives.
    let (_, body) = only_host_file(&files);
    assert_golden("20-host-rate-limited.conf", body);
}

#[test]
fn rate_limit_zone_omitted_when_inactive() {
    // Enabled but all-zero → validator would reject, but a stored zeroed config
    // (or a disabled host) must emit no zone file and no directives.
    let mut host = base_host(3, "plain.example.com");
    host.rate_limit = RateLimit {
        enabled: false,
        rps: 10,
        burst: 5,
        nodelay: false,
        conn: 0,
    };
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    assert!(!files.contains_key("15-rate-limits.conf"));
    let (_, body) = only_host_file(&files);
    assert!(!body.contains("limit_req"), "no directives when disabled");
    assert!(!body.contains("limit_conn"), "no directives when disabled");
}

#[test]
fn golden_bans() {
    use crate::model::Ban;
    let mut inp = input(vec![], vec![], settings(DefaultSite::NotFound, false));
    inp.bans = vec![
        Ban {
            id: 1,
            address: "203.0.113.7".into(),
            reason: Some("brute force".into()),
            created_at: 0,
        },
        Ban {
            id: 2,
            address: "198.51.100.0/24".into(),
            reason: None,
            created_at: 0,
        },
        Ban {
            id: 3,
            address: "2001:db8::/32".into(),
            reason: None,
            created_at: 0,
        },
    ];
    let files = generate(&inp).unwrap();
    assert_golden("03-bans.conf", &files["03-bans.conf"]);
}

#[test]
fn no_bans_file_when_empty() {
    let files = generate(&input(
        vec![],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    assert!(!files.contains_key("03-bans.conf"));
}

#[test]
fn golden_streams_tcp_udp() {
    let mut inp = input(vec![], vec![], settings(DefaultSite::NotFound, false));
    inp.streams = vec![
        // TCP-only forward (e.g. Postgres).
        base_stream(1, 5432, "192.168.1.20", 5432),
        // UDP-only forward (e.g. DNS).
        {
            let mut s = base_stream(2, 5353, "10.0.0.53", 53);
            s.tcp = false;
            s.udp = true;
            s
        },
        // Both protocols on one port to a hostname upstream.
        {
            let mut s = base_stream(3, 8443, "nas.lan", 443);
            s.udp = true;
            s
        },
        // Disabled — must NOT be emitted.
        {
            let mut s = base_stream(4, 9999, "192.168.1.99", 9999);
            s.enabled = false;
            s
        },
    ];
    let files = generate(&inp).unwrap();
    assert!(
        !files.contains_key("stream.d/stream-4.conf"),
        "disabled stream must not be emitted"
    );
    assert_golden("stream-1-tcp.conf", &files["stream.d/stream-1.conf"]);
    assert_golden("stream-2-udp.conf", &files["stream.d/stream-2.conf"]);
    assert_golden("stream-3-tcp-udp.conf", &files["stream.d/stream-3.conf"]);
}

#[test]
fn golden_stream_tls_terminate() {
    // A TLS-terminating stream decrypts on its port with a panel cert and
    // forwards plaintext. The cert need not be `ready` — the `$acme_cert_<name>`
    // variable is lazy — so an unready cert still emits the ssl listener.
    let cert = ready_cert(7, "streamcert", &["db.example.com"]);
    let mut inp = input(vec![], vec![cert], settings(DefaultSite::NotFound, false));
    inp.streams = vec![{
        let mut s = base_stream(1, 5432, "192.168.1.20", 5432);
        s.tls = StreamTls::Terminate;
        s.certificate_id = Some(7);
        s
    }];
    let files = generate(&inp).unwrap();
    assert_golden("stream-1-tls.conf", &files["stream.d/stream-1.conf"]);
}

#[test]
fn stream_tls_skipped_when_cert_missing() {
    // Defensive: a terminate stream whose cert reference dangles is skipped
    // entirely, never downgraded to a plaintext forward.
    let mut inp = input(vec![], vec![], settings(DefaultSite::NotFound, false));
    inp.streams = vec![{
        let mut s = base_stream(1, 5432, "192.168.1.20", 5432);
        s.tls = StreamTls::Terminate;
        s.certificate_id = Some(999);
        s
    }];
    let files = generate(&inp).unwrap();
    assert!(
        !files.contains_key("stream.d/stream-1.conf"),
        "terminate stream with a missing cert must be skipped, not emitted"
    );
}

#[test]
fn golden_sni_router() {
    // SNI passthrough router: map $ssl_preread_server_name → one upstream per
    // route (+ a catch-all), ssl_preread on, proxy_pass the variable. Verified
    // on real Angie (a.test→A, *.wild→B, other→default, all TLS end-to-end).
    let mut inp = input(vec![], vec![], settings(DefaultSite::NotFound, false));
    inp.sni_routers = vec![
        SniRouter {
            id: 1,
            name: "edge".into(),
            incoming_port: 443,
            routes: vec![
                SniRoute {
                    sni: "app.example.com".into(),
                    forward_host: "10.0.0.10".into(),
                    forward_port: 443,
                },
                SniRoute {
                    sni: "*.internal.example.com".into(),
                    forward_host: "10.0.0.20".into(),
                    forward_port: 8443,
                },
            ],
            default_host: "10.0.0.1".into(),
            default_port: 443,
            enabled: true,
            created_at: 0,
            updated_at: 0,
        },
        // Disabled — must NOT be emitted.
        SniRouter {
            id: 2,
            name: "off".into(),
            incoming_port: 9443,
            routes: vec![SniRoute {
                sni: "x.example.com".into(),
                forward_host: "10.0.0.99".into(),
                forward_port: 443,
            }],
            default_host: String::new(),
            default_port: 0,
            enabled: false,
            created_at: 0,
            updated_at: 0,
        },
    ];
    let files = generate(&inp).unwrap();
    assert!(
        !files.contains_key("stream.d/sni-2.conf"),
        "disabled SNI router must not be emitted"
    );
    let body = &files["stream.d/sni-1.conf"];
    assert!(body.contains("ssl_preread on;"));
    assert!(body.contains("proxy_pass $sni_router_1;"));
    assert!(body.contains("default sni_1_default;"));
    assert_golden("stream-sni-1.conf", body);
}

#[test]
fn sni_router_without_default_omits_default() {
    // No catch-all → no `default` map entry and no default upstream; unmatched
    // SNI leaves the variable empty and Angie drops the connection.
    let mut inp = input(vec![], vec![], settings(DefaultSite::NotFound, false));
    inp.sni_routers = vec![SniRouter {
        id: 5,
        name: "no-default".into(),
        incoming_port: 8443,
        routes: vec![SniRoute {
            sni: "only.example.com".into(),
            forward_host: "10.0.0.5".into(),
            forward_port: 443,
        }],
        default_host: String::new(),
        default_port: 0,
        enabled: true,
        created_at: 0,
        updated_at: 0,
    }];
    let body = &generate(&inp).unwrap()["stream.d/sni-5.conf"];
    assert!(
        !body.contains("default sni_"),
        "no catch-all → no default entry"
    );
    assert!(!body.contains("sni_5_default"));
}

#[test]
fn golden_https_host_with_cert() {
    let mut host = base_host(7, "secure.example.com");
    host.certificate_id = Some(42);
    host.force_ssl = true;
    host.http2 = true;
    let cert = ready_cert(42, "secure", &["secure.example.com"]);
    let files = generate(&input(
        vec![host],
        vec![cert],
        settings(DefaultSite::NotFound, true),
    ))
    .unwrap();
    let (name, body) = only_host_file(&files);
    assert_eq!(name, "20-host-7-secure-example-com.conf");
    assert_golden("20-host-https.conf", body);
}

#[test]
fn golden_https_host_force_ssl_off() {
    // Force SSL off with a ready certificate: :80 keeps serving the site over
    // plain HTTP (no 301) next to the :443 server, and both carry the same
    // status_zone — Angie aggregates them. Regression guard: the :80 redirect
    // used to be emitted for every host with a ready cert, ignoring the flag.
    let mut host = base_host(7, "secure.example.com");
    host.certificate_id = Some(42);
    host.force_ssl = false;
    host.http2 = true;
    let cert = ready_cert(42, "secure", &["secure.example.com"]);
    let files = generate(&input(
        vec![host],
        vec![cert],
        settings(DefaultSite::NotFound, true),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert!(
        !body.contains("return 301"),
        "force_ssl=false must not redirect"
    );
    assert!(body.contains("listen 443 ssl;"), "TLS is still served");
    assert_golden("20-host-https-no-force-ssl.conf", body);
}

#[test]
fn force_ssl_needs_a_ready_cert() {
    // force_ssl is inert without a certificate to redirect to: emitting the 301
    // would bounce visitors into a TLS error during the first-issuance window
    // (PLAN.md §4). base_host already has force_ssl = true.
    let host = base_host(1, "app.example.com");
    assert!(host.force_ssl);
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert!(!body.contains("return 301"), "no cert -> no redirect");
    assert!(!body.contains("listen 443"), "no cert -> no TLS listener");
}

#[test]
fn golden_https_host_http3() {
    // HTTP/3 adds quic listeners (v4 + v6), `http3 on;`, and the Alt-Svc header
    // alongside the normal TLS listener. Verified valid by angie -t on real Angie.
    let mut host = base_host(8, "quic.example.com");
    host.certificate_id = Some(1);
    host.force_ssl = true;
    host.http2 = true;
    host.http3 = true;
    let cert = ready_cert(1, "quic", &["quic.example.com"]);
    let files = generate(&input(
        vec![host],
        vec![cert],
        settings(DefaultSite::NotFound, true),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert_golden("20-host-http3.conf", body);
}

#[test]
fn golden_https_host_mtls() {
    // Client-cert verification: the :443 block gets ssl_client_certificate (a
    // RELATIVE http.d path) + ssl_verify_client, and the CA is materialized as
    // a managed file. Verified valid by angie -t on real Angie.
    let mut host = base_host(11, "mtls.example.com");
    host.certificate_id = Some(1);
    host.mtls = Mtls {
        ca_pem: Some(
            "-----BEGIN CERTIFICATE-----\nMIIBdummyCAdata==\n-----END CERTIFICATE-----".into(),
        ),
        optional: false,
    };
    let cert = ready_cert(1, "mtls", &["mtls.example.com"]);
    let files = generate(&input(
        vec![host],
        vec![cert],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    // The CA bundle is emitted as a managed file.
    assert!(files["client-ca-host-11.pem"].contains("BEGIN CERTIFICATE"));
    let (_, body) = only_host_file(&files);
    assert_golden("20-host-mtls.conf", body);
}

#[test]
fn mtls_only_over_tls_and_omitted_when_inactive() {
    // A plain-HTTP host (no ready cert) never emits client-cert directives or
    // the CA file — mTLS is TLS-only.
    let mut host = base_host(12, "plain.example.com");
    host.mtls = Mtls {
        ca_pem: Some("-----BEGIN CERTIFICATE-----\nx\n-----END CERTIFICATE-----".into()),
        optional: false,
    };
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    assert!(!files.contains_key("client-ca-host-12.pem"));
    let (_, body) = only_host_file(&files);
    assert!(!body.contains("ssl_verify_client"));
}

#[test]
fn golden_forward_auth() {
    // Forward auth: the internal verify location (with its own header set), a
    // 401 → sign-in redirect, per-location auth_request + identity capture, and
    // the captured identity headers in the host's server-scope set.
    let mut host = base_host(14, "app.example.com");
    host.forward_auth = ForwardAuth {
        enabled: true,
        verify_url: "http://10.0.0.9:9091/api/verify".into(),
        sign_in_url: Some("https://auth.example.com".into()),
        copy_headers: vec!["Remote-User".into(), "Remote-Groups".into()],
    };
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert_golden("20-host-forward-auth.conf", body);
}

#[test]
fn golden_gzip() {
    // gzip on + gzip_proxied any (so proxied responses compress) + tuning +
    // a custom type list. Verified by angie -t (and a live gzipped response)
    // on real Angie.
    let mut host = base_host(21, "app.example.com");
    host.gzip = Gzip {
        enabled: true,
        comp_level: 6,
        min_length: 256,
        types: vec!["text/css".into(), "application/json".into()],
    };
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert!(body.contains("gzip_proxied any;"));
    assert_golden("20-host-gzip.conf", body);
}

#[test]
fn golden_proxy_tuning() {
    // Body size + timeouts + buffering off at server scope. Every directive was
    // verified by angie -t on real Angie (and client_max_body_size enforced at
    // runtime: 413 over the limit, passthrough under it).
    let mut host = base_host(23, "app.example.com");
    host.proxy_tuning = ProxyTuning {
        client_max_body_size: "50m".into(),
        connect_timeout_secs: 30,
        read_timeout_secs: 120,
        send_timeout_secs: 30,
        disable_buffering: true,
    };
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert!(body.contains("client_max_body_size 50m;"));
    assert!(body.contains("proxy_read_timeout 120s;"));
    assert!(body.contains("proxy_buffering off;"));
    assert_golden("20-host-proxy-tuning.conf", body);
}

#[test]
fn gzip_uses_default_types_when_empty() {
    let mut host = base_host(22, "a.example.com");
    host.gzip = Gzip {
        enabled: true,
        ..Default::default()
    };
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    // Empty type list → curated default; level/min_length omitted at 0.
    assert!(body.contains("image/svg+xml"));
    assert!(!body.contains("gzip_comp_level"));
    assert!(!body.contains("gzip_min_length"));
}

#[test]
fn golden_maintenance() {
    // Maintenance mode replaces the proxy locations with a single 503 page and
    // skips upstreams/auth. Verified by angie -t (and a live 503 response) on
    // real Angie. The `<` from the escaped title proves HTML-escaping.
    let mut host = base_host(20, "app.example.com");
    host.maintenance = Maintenance {
        enabled: true,
        title: "Back <soon>".into(),
        message: "Upgrading the database.".into(),
    };
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert!(body.contains("return 503"));
    assert!(
        body.contains("Back &lt;soon&gt;"),
        "title must be HTML-escaped"
    );
    assert!(
        !body.contains("proxy_pass"),
        "maintenance host must not proxy"
    );
    assert_golden("20-host-maintenance.conf", body);
}

#[test]
fn golden_error_pages() {
    // Custom 404 + 5xx pages: proxy_intercept_errors on, an error_page mapping
    // per enabled code, and a named location that returns the styled page. The
    // 404 keeps its status; the 5xx page returns 503. Verified on real Angie
    // (upstream 404 -> CUSTOM-404/404, upstream & dead 5xx -> CUSTOM-5XX/503).
    let mut host = base_host(20, "app.example.com");
    host.error_pages = ErrorPages {
        not_found: ErrorPage {
            enabled: true,
            title: "Not <here>".into(),
            message: "We couldn't find that page.".into(),
        },
        server_error: ErrorPage {
            enabled: true,
            title: "Oops".into(),
            message: "The backend is having trouble.".into(),
        },
    };
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert!(body.contains("proxy_intercept_errors on;"));
    assert!(body.contains("error_page 404 = @ap_err_404;"));
    assert!(body.contains("error_page 500 502 503 504 = @ap_err_5xx;"));
    assert!(body.contains("return 404 \""), "404 page keeps its status");
    assert!(
        body.contains("Not &lt;here&gt;"),
        "title must be HTML-escaped"
    );
    // The host still proxies normally — error pages only intercept error codes.
    assert!(body.contains("proxy_pass"), "error-page host still proxies");
    assert_golden("20-host-error-pages.conf", body);
}

#[test]
fn error_pages_only_not_found_omits_5xx() {
    // Only the 404 sub-page enabled → no 5xx error_page / named location.
    let mut host = base_host(23, "b.example.com");
    host.error_pages = ErrorPages {
        not_found: ErrorPage {
            enabled: true,
            ..Default::default()
        },
        server_error: ErrorPage::default(),
    };
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert!(body.contains("@ap_err_404"));
    assert!(!body.contains("@ap_err_5xx"), "5xx page must be absent");
    // Blank title/message fall back to the built-in defaults.
    assert!(body.contains("Page not found"));
}

#[test]
fn golden_geo_deny() {
    // Deny mode: the geo block defaults 0 and flags blocked CIDRs 1; each proxy
    // host gets `if ($ap_geo_deny) return 403`. Verified by angie -t on real Angie.
    let host = base_host(17, "app.example.com");
    let mut inp = input(vec![host], vec![], settings(DefaultSite::NotFound, false));
    inp.geo_policy = GeoPolicy {
        mode: GeoMode::Deny,
        countries: vec!["RU".into(), "CN".into()],
    };
    inp.geo_cidrs = vec![
        "1.2.3.0/24".into(),
        "5.6.0.0/16".into(),
        "2001:db8::/32".into(),
    ];
    let files = generate(&inp).unwrap();
    assert_golden("12-geo-deny.conf", &files["12-geo.conf"]);
    let (_, body) = only_host_file(&files);
    assert!(body.contains("if ($ap_geo_deny) { return 403; }"));
}

#[test]
fn geo_allow_defaults_inverted_and_inert_without_cidrs() {
    // Allow mode inverts the geo default (deny everyone, allow the listed CIDRs).
    let mut inp = input(
        vec![base_host(18, "a.example.com")],
        vec![],
        settings(DefaultSite::NotFound, false),
    );
    inp.geo_policy = GeoPolicy {
        mode: GeoMode::Allow,
        countries: vec!["DE".into()],
    };
    inp.geo_cidrs = vec!["9.10.0.0/16".into()];
    let files = generate(&inp).unwrap();
    assert!(files["12-geo.conf"].contains("default 1;"));
    assert!(files["12-geo.conf"].contains("9.10.0.0/16 0;"));

    // A policy with NO resolved CIDRs (missing dataset) is inert — no geo file,
    // no guard — so an allow-list can never lock every visitor out.
    let mut inert = input(
        vec![base_host(19, "b.example.com")],
        vec![],
        settings(DefaultSite::NotFound, false),
    );
    inert.geo_policy = GeoPolicy {
        mode: GeoMode::Allow,
        countries: vec!["DE".into()],
    };
    inert.geo_cidrs = vec![];
    let files = generate(&inert).unwrap();
    assert!(!files.contains_key("12-geo.conf"));
    let (_, body) = only_host_file(&files);
    assert!(!body.contains("ap_geo_deny"));
}

#[test]
fn golden_custom_headers() {
    // Response headers → add_header at server scope; request headers →
    // proxy_set_header at server scope too, after the standard ones, where
    // every location inherits the one set.
    let mut host = base_host(16, "app.example.com");
    host.custom_headers = vec![
        CustomHeader {
            name: "X-Frame-Options".into(),
            value: "SAMEORIGIN".into(),
            direction: HeaderDirection::Response,
        },
        CustomHeader {
            name: "Content-Security-Policy".into(),
            value: "default-src 'self'; img-src 'self' data:".into(),
            direction: HeaderDirection::Response,
        },
        CustomHeader {
            name: "X-Tenant".into(),
            value: "acme-corp".into(),
            direction: HeaderDirection::Request,
        },
    ];
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert_golden("20-host-custom-headers.conf", body);
}

#[test]
fn custom_header_value_may_carry_nginx_variable() {
    // A request header whose value is an nginx variable (e.g. forwarding the
    // real client IP to the upstream, as Cloudflare's CF-Connecting-IP) is
    // emitted verbatim inside the quoted proxy_set_header, so Angie
    // interpolates it per request. Regression test for issue #5 item 1.
    let mut host = base_host(16, "app.example.com");
    host.custom_headers = vec![CustomHeader {
        name: "CF-Connecting-IP".into(),
        value: "$remote_addr".into(),
        direction: HeaderDirection::Request,
    }];
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert!(
        body.contains("proxy_set_header CF-Connecting-IP \"$remote_addr\";"),
        "variable header should render verbatim, got:\n{body}"
    );
}

// ------------------------------------------------- request header scope

/// The text of one generated `location` block, from its opening line to the
/// closing brace at the same indent.
fn location_block<'a>(body: &'a str, opening: &str) -> &'a str {
    let start = body
        .find(opening)
        .unwrap_or_else(|| panic!("no `{opening}` in:\n{body}"));
    let end = body[start..]
        .find("\n    }\n")
        .unwrap_or_else(|| panic!("`{opening}` is never closed in:\n{body}"));
    &body[start..start + end]
}

/// `proxy_set_header` lines written at server scope (four-space indent), i.e.
/// not inside any location.
fn server_scope_headers(body: &str) -> Vec<&str> {
    body.lines()
        .filter(|l| l.starts_with("    proxy_set_header "))
        .map(str::trim)
        .collect()
}

fn custom_location(path: &str, snippet: Option<&str>) -> CustomLocation {
    CustomLocation {
        path: path.into(),
        forward_scheme: Scheme::Http,
        forward_host: "10.0.0.2".into(),
        forward_port: 9000,
        rewrite: None,
        snippet: snippet.map(str::to_string),
    }
}

fn request_header(name: &str, value: &str) -> CustomHeader {
    CustomHeader {
        name: name.into(),
        value: value.into(),
        direction: HeaderDirection::Request,
    }
}

fn host_body(host: ProxyHost, acls: Vec<AccessList>) -> String {
    let files = generate(&input_acl(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
        acls,
    ))
    .unwrap();
    only_host_file(&files).1.clone()
}

#[test]
fn request_headers_are_declared_once_per_host_at_server_scope() {
    // Everything that sets a request header at once: websockets, an access
    // list that strips Authorization, forward auth identity headers, a custom
    // header — and three proxy locations to share them. Issue #5 item 3.
    let mut host = base_host(40, "app.example.com");
    host.websockets_upgrade = true;
    host.access_list_id = Some(5);
    host.forward_auth = ForwardAuth {
        enabled: true,
        verify_url: "http://10.0.0.9:9091/api/verify".into(),
        sign_in_url: None,
        copy_headers: vec!["Remote-User".into()],
    };
    host.custom_headers = vec![request_header("X-Tenant", "acme")];
    host.locations = vec![
        custom_location("/api", None),
        // A snippet that has nothing to do with headers does not need them.
        custom_location("/upload", Some("client_max_body_size 1g;")),
    ];
    let acl = AccessList {
        id: 5,
        satisfy: "all".into(),
        pass_auth: false,
        users: vec![("alice".into(), "$2b$10$abcdefghijklmnopqrstuv".into())],
        clients: vec![],
    };
    let body = host_body(host, vec![acl]);

    // One set, in one place, in a fixed order: standard, then what the host's
    // features add, then the operator's own.
    assert_eq!(
        server_scope_headers(&body),
        vec![
            "proxy_set_header Host $host;",
            "proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;",
            "proxy_set_header X-Forwarded-Proto $scheme;",
            "proxy_set_header Upgrade $http_upgrade;",
            "proxy_set_header Connection $connection_upgrade;",
            "proxy_set_header Authorization \"\";",
            "proxy_set_header Remote-User $fa_0;",
            "proxy_set_header X-Tenant \"acme\";",
        ],
        "{body}"
    );

    // The proxy locations carry none of their own — that is what lets them
    // inherit. What stays per location is what is not a header: the proxy
    // target, HTTP/1.1 for the upgrade, and the auth subrequest with the
    // capture of its identity header.
    for opening in ["location / {", "location /api {", "location /upload {"] {
        let block = location_block(&body, opening);
        assert!(!block.contains("proxy_set_header"), "{opening}:\n{block}");
        assert!(block.contains("proxy_pass http"), "{block}");
        assert!(block.contains("proxy_http_version 1.1;"), "{block}");
        assert!(block.contains("auth_request /_forward_auth;"), "{block}");
        assert!(
            block.contains("auth_request_set $fa_0 $upstream_http_remote_user;"),
            "{block}"
        );
    }

    // The auth subrequest location is the deliberate exception: it declares
    // its own headers, so it inherits none of the host's — the identity
    // service is not sent the upstream's header set.
    let verify = location_block(&body, "location = /_forward_auth {");
    assert!(
        verify.contains("proxy_set_header X-Original-URL"),
        "{verify}"
    );
    assert!(!verify.contains("X-Tenant"), "{verify}");
}

#[test]
fn custom_request_header_replaces_the_standard_one_it_names() {
    // Angie sends every proxy_set_header it is given, so a second line for a
    // name puts the header on the wire twice. An override must therefore
    // REPLACE the generated line, not follow it.
    let mut host = base_host(41, "app.example.com");
    host.websockets_upgrade = true;
    host.custom_headers = vec![
        // Behind another TLS terminator: assert https whatever $scheme says.
        request_header("X-Forwarded-Proto", "https"),
        // Header names are case-insensitive; so is the match.
        request_header("host", "$http_host"),
        // An empty value drops the header from the upstream request.
        request_header("X-Forwarded-For", ""),
        // Not a generated name: added as-is, and kept as entered even twice.
        request_header("X-Trace", "a"),
        request_header("X-Trace", "b"),
        // A response header of the same name is a different header entirely.
        CustomHeader {
            name: "Connection".into(),
            value: "keep-alive".into(),
            direction: HeaderDirection::Response,
        },
    ];
    let body = host_body(host, vec![]);

    assert_eq!(
        server_scope_headers(&body),
        vec![
            // Untouched generated headers first…
            "proxy_set_header Upgrade $http_upgrade;",
            "proxy_set_header Connection $connection_upgrade;",
            // …then the operator's, in the order they were entered.
            "proxy_set_header X-Forwarded-Proto \"https\";",
            "proxy_set_header host \"$http_host\";",
            "proxy_set_header X-Forwarded-For \"\";",
            "proxy_set_header X-Trace \"a\";",
            "proxy_set_header X-Trace \"b\";",
        ],
        "{body}"
    );
    for gone in [
        "proxy_set_header Host $host;",
        "proxy_set_header X-Forwarded-Proto $scheme;",
        "$proxy_add_x_forwarded_for",
    ] {
        assert!(!body.contains(gone), "`{gone}` should be replaced:\n{body}");
    }
}

#[test]
fn location_whose_snippet_sets_headers_carries_the_shared_set_too() {
    // A level that declares any proxy_set_header inherits none from above. A
    // custom location whose snippet sets one (directly, or through an include)
    // would be cut off from the server's set and reach its upstream with the
    // snippet's header alone — no Host, no X-Forwarded-*, no Authorization
    // strip. So that location gets the full set written into it as well.
    let mut host = base_host(42, "app.example.com");
    host.custom_headers = vec![request_header("X-Tenant", "acme")];
    host.locations = vec![
        custom_location("/own", Some("proxy_set_header X-Real-IP $remote_addr;")),
        custom_location(
            "/inc",
            Some("include /usr/share/angie-panel/snippets/extra.conf;"),
        ),
        custom_location("/plain", Some("client_max_body_size 1g;")),
        custom_location("/bare", None),
    ];
    let body = host_body(host, vec![]);

    let full_set = [
        "proxy_set_header Host $host;",
        "proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;",
        "proxy_set_header X-Forwarded-Proto $scheme;",
        "proxy_set_header X-Tenant \"acme\";",
    ];
    // The server still declares the set for everything that inherits.
    assert_eq!(server_scope_headers(&body), full_set, "{body}");

    for opening in ["location /own {", "location /inc {"] {
        let block = location_block(&body, opening);
        for line in full_set {
            assert!(block.contains(line), "{opening} lacks `{line}`:\n{block}");
        }
    }
    // The snippet's own header comes after the set it adds to.
    let own = location_block(&body, "location /own {");
    assert!(
        own.find("X-Tenant").unwrap() < own.find("X-Real-IP").unwrap(),
        "{own}"
    );

    for opening in ["location / {", "location /plain {", "location /bare {"] {
        let block = location_block(&body, opening);
        assert!(!block.contains("proxy_set_header"), "{opening}:\n{block}");
    }
}

#[test]
fn advanced_snippet_that_touches_proxying_keeps_headers_per_location() {
    // The advanced snippet is inserted verbatim at server scope. With a header
    // set next to it, three things in it would start to mean something else:
    // its own proxy_set_header (merged in, where it has been inert), a raw
    // location (would inherit Host $host and the rest), an include (could be
    // either). Config is re-applied unreviewed when the generator changes, so
    // such hosts keep every header inside the generated locations and nothing
    // at server scope — exactly the layout from before headers were shared.
    for snippet in [
        "proxy_set_header X-Real-IP $remote_addr;",
        "location /raw {\n    proxy_pass http://10.0.0.9:8000;\n}",
        "include /usr/share/angie-panel/snippets/extra.conf;",
        // Matched on the bare word, whatever the case or the context.
        "# see LOCATION notes\nclient_max_body_size 100m;",
    ] {
        let mut host = base_host(43, "app.example.com");
        host.advanced_snippet = Some(snippet.into());
        host.custom_headers = vec![request_header("X-Tenant", "acme")];
        host.locations = vec![custom_location("/api", None)];
        let body = host_body(host, vec![]);

        // Nothing of ours at server scope (the snippet's own line, if it has
        // one, is the snippet's).
        let ours: Vec<&str> = server_scope_headers(&body)
            .into_iter()
            .filter(|l| !l.contains("X-Real-IP"))
            .collect();
        assert!(ours.is_empty(), "snippet {snippet:?}: {ours:?}\n{body}");

        for opening in ["location / {", "location /api {"] {
            let block = location_block(&body, opening);
            for line in [
                "proxy_set_header Host $host;",
                "proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;",
                "proxy_set_header X-Forwarded-Proto $scheme;",
                "proxy_set_header X-Tenant \"acme\";",
            ] {
                assert!(
                    block.contains(line),
                    "snippet {snippet:?}: {opening} lacks `{line}`:\n{block}"
                );
            }
        }
        // A raw location in the snippet is left exactly as written.
        if snippet.contains("/raw") {
            let raw = location_block(&body, "location /raw {");
            assert!(!raw.contains("proxy_set_header"), "{raw}");
        }
    }

    // A snippet that cannot be affected does not hold the host back.
    let mut host = base_host(43, "app.example.com");
    host.advanced_snippet = Some("client_max_body_size 100m;\nproxy_read_timeout 300s;".into());
    let body = host_body(host, vec![]);
    assert_eq!(server_scope_headers(&body).len(), 3, "{body}");
    assert!(!location_block(&body, "location / {").contains("proxy_set_header"));
}

#[test]
fn shared_request_headers_pass_the_linter() {
    // Both layouts, with a snippet in play, through the output linter.
    let mut shared = base_host(44, "a.example.com");
    shared.websockets_upgrade = true;
    shared.custom_headers = vec![request_header("CF-Connecting-IP", "$remote_addr")];
    shared.locations = vec![custom_location(
        "/own",
        Some("proxy_set_header X-Real-IP $remote_addr;"),
    )];
    let mut per_location = base_host(45, "b.example.com");
    per_location.advanced_snippet = Some("proxy_set_header X-Real-IP $remote_addr;".into());
    let files = generate(&input(
        vec![shared, per_location],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let policy = lint::LintPolicy {
        snippets_dir: snippets_dir(),
        public_dir: public_dir(),
        allow_advanced_snippets: true,
        acme_account_key: PathBuf::from(TEST_ACCOUNT_KEY),
        allow_loopback_upstreams: false,
    };
    let violations = lint::check_fileset(&files, &policy);
    assert!(violations.is_empty(), "{violations:#?}");
}

#[test]
fn forward_auth_omitted_when_disabled() {
    // A host without forward auth emits no auth_request / verify location.
    let host = base_host(15, "plain.example.com");
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert!(!body.contains("auth_request"));
    assert!(!body.contains("_forward_auth"));
}

#[test]
fn http3_only_over_tls() {
    // http3 on a plain-HTTP host (no cert) emits NOTHING quic — QUIC is TLS-only.
    let mut host = base_host(9, "plain.example.com");
    host.http3 = true;
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert!(!body.contains("quic"), "no QUIC listener without TLS");
    assert!(!body.contains("http3"), "no http3 directive without TLS");
    assert!(!body.contains("Alt-Svc"), "no Alt-Svc without TLS");
}

#[test]
fn golden_host_websockets_hsts_block_exploits() {
    let mut host = base_host(3, "ws.example.com");
    host.certificate_id = Some(1);
    host.websockets_upgrade = true;
    host.hsts = true;
    host.hsts_subdomains = true;
    host.block_exploits = true;
    host.cache_assets = true;
    host.trust_forwarded_proto = true;
    let cert = ready_cert(1, "ws", &["ws.example.com"]);
    let files = generate(&input(
        vec![host],
        vec![cert],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert_golden("20-host-ws-hsts-exploits.conf", body);
}

#[test]
fn golden_host_custom_locations() {
    let mut host = base_host(5, "multi.example.com");
    host.locations = vec![
        CustomLocation {
            path: "/api".into(),
            forward_scheme: Scheme::Http,
            forward_host: "10.0.0.2".into(),
            forward_port: 9000,
            rewrite: None,
            snippet: None,
        },
        CustomLocation {
            path: "/legacy".into(),
            forward_scheme: Scheme::Https,
            forward_host: "backend.lan".into(),
            forward_port: 8443,
            rewrite: Some("/v2".into()),
            snippet: None,
        },
    ];
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert_golden("20-host-custom-locations.conf", body);
}

#[test]
fn golden_host_advanced_snippet() {
    let mut host = base_host(9, "snip.example.com");
    host.advanced_snippet = Some("client_max_body_size 100m;\nproxy_read_timeout 300s;".into());
    // Also exercise a per-location snippet.
    host.locations = vec![CustomLocation {
        path: "/upload".into(),
        forward_scheme: Scheme::Http,
        forward_host: "10.0.0.9".into(),
        forward_port: 8000,
        rewrite: None,
        snippet: Some("client_max_body_size 1g;".into()),
    }];
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert_golden("20-host-advanced-snippet.conf", body);
}

fn base_redirect(id: i64, domain: &str, target: &str) -> RedirectHost {
    RedirectHost {
        id,
        domains: vec![domain.into()],
        forward_scheme: RedirectScheme::Https,
        forward_domain: target.into(),
        forward_http_code: 301,
        preserve_path: true,
        certificate_id: None,
        force_ssl: false,
        hsts: false,
        hsts_subdomains: false,
        http2: true,
        block_exploits: false,
        advanced_snippet: None,
        enabled: true,
        created_at: 0,
        updated_at: 0,
    }
}

fn input_redirect(redirects: Vec<RedirectHost>, certs: Vec<Certificate>) -> GeneratorInput {
    let mut gi = input(vec![], certs, settings(DefaultSite::NotFound, false));
    gi.redirect_hosts = redirects;
    gi
}

fn input_dead(deads: Vec<DeadHost>, certs: Vec<Certificate>) -> GeneratorInput {
    let mut gi = input(vec![], certs, settings(DefaultSite::NotFound, false));
    gi.dead_hosts = deads;
    gi
}

#[test]
fn golden_redirect_http_only() {
    // No cert → HTTP-only redirect preserving the path.
    let files = generate(&input_redirect(
        vec![base_redirect(1, "old.example.com", "new.example.com")],
        vec![],
    ))
    .unwrap();
    let body = files
        .iter()
        .find(|(k, _)| k.starts_with("30-redirect-"))
        .unwrap();
    assert_eq!(body.0, "30-redirect-1-old-example-com.conf");
    assert_golden("30-redirect-http.conf", body.1);
}

#[test]
fn golden_redirect_https_force_ssl_no_preserve() {
    // Cert ready + force_ssl + no path preservation + custom 302 code.
    let mut rh = base_redirect(2, "go.example.com", "dest.example.com");
    rh.certificate_id = Some(1);
    rh.force_ssl = true;
    rh.hsts = true;
    rh.preserve_path = false;
    rh.forward_http_code = 302;
    rh.forward_scheme = RedirectScheme::Http;
    let files = generate(&input_redirect(
        vec![rh],
        vec![ready_cert(1, "go", &["go.example.com"])],
    ))
    .unwrap();
    let body = files
        .iter()
        .find(|(k, _)| k.starts_with("30-redirect-"))
        .unwrap()
        .1;
    assert_golden("30-redirect-https.conf", body);
}

#[test]
fn golden_dead_host_https() {
    let dh = DeadHost {
        id: 3,
        domains: vec!["parked.example.com".into()],
        certificate_id: Some(1),
        force_ssl: true,
        hsts: false,
        hsts_subdomains: false,
        http2: true,
        advanced_snippet: None,
        enabled: true,
        created_at: 0,
        updated_at: 0,
    };
    let files = generate(&input_dead(
        vec![dh],
        vec![ready_cert(1, "parked", &["parked.example.com"])],
    ))
    .unwrap();
    let body = files
        .iter()
        .find(|(k, _)| k.starts_with("40-dead-"))
        .unwrap();
    assert_eq!(body.0, "40-dead-3-parked-example-com.conf");
    assert_golden("40-dead-https.conf", body.1);
}

#[test]
fn redirect_and_dead_disabled_emit_no_file() {
    let mut rh = base_redirect(1, "a.example.com", "b.example.com");
    rh.enabled = false;
    let mut dh = DeadHost {
        id: 2,
        domains: vec!["c.example.com".into()],
        certificate_id: None,
        force_ssl: false,
        hsts: false,
        hsts_subdomains: false,
        http2: true,
        advanced_snippet: None,
        enabled: false,
        created_at: 0,
        updated_at: 0,
    };
    let _ = &mut dh;
    let mut gi = input(vec![], vec![], settings(DefaultSite::NotFound, false));
    gi.redirect_hosts = vec![rh];
    gi.dead_hosts = vec![dh];
    let files = generate(&gi).unwrap();
    assert!(!files
        .keys()
        .any(|k| k.starts_with("30-redirect-") || k.starts_with("40-dead-")));
}

#[test]
fn golden_host_with_access_list() {
    // A host gated by an access list with both basic-auth users and IP rules
    // (satisfy all), pass_auth off → emits auth_basic + allow/deny + deny all +
    // Authorization strip, plus a separate access-<id>.htpasswd file.
    let mut host = base_host(2, "admin.example.com");
    host.access_list_id = Some(5);
    let acl = AccessList {
        id: 5,
        satisfy: "all".into(),
        pass_auth: false,
        users: vec![
            ("alice".into(), "$2b$10$abcdefghijklmnopqrstuv".into()),
            ("bob".into(), "$2b$10$0123456789012345678901".into()),
        ],
        clients: vec![
            ("allow".into(), "192.168.0.0/16".into()),
            ("deny".into(), "192.168.5.5".into()),
        ],
    };
    let files = generate(&input_acl(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
        vec![acl],
    ))
    .unwrap();
    let host_body = files
        .iter()
        .find(|(k, _)| k.starts_with("20-host-"))
        .unwrap()
        .1;
    assert_golden("20-host-access-list.conf", host_body);
    // The htpasswd file is emitted with the users' hashes.
    let htp = files.get("access-5.htpasswd").expect("htpasswd file");
    assert_golden("access-5.htpasswd", htp);
}

#[test]
fn access_list_htpasswd_only_when_referenced_and_has_users() {
    // An access list with users but NOT referenced by any host → no file.
    let acl = AccessList {
        id: 9,
        satisfy: "all".into(),
        pass_auth: true,
        users: vec![("x".into(), "$2b$10$zzzzzzzzzzzzzzzzzzzzzz".into())],
        clients: vec![],
    };
    let files = generate(&input_acl(
        vec![base_host(1, "a.example.com")],
        vec![],
        settings(DefaultSite::NotFound, false),
        vec![acl],
    ))
    .unwrap();
    assert!(
        !files.keys().any(|k| k.ends_with(".htpasswd")),
        "unreferenced access list must not emit an htpasswd file"
    );
}

// --------------------------------------------------------------- behaviour

#[test]
fn disabled_host_produces_no_file() {
    let mut host = base_host(2, "off.example.com");
    host.enabled = false;
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    assert!(
        !files.keys().any(|k| k.starts_with("20-host-")),
        "disabled host must not emit a file, got {:?}",
        files.keys().collect::<Vec<_>>()
    );
    // The three fixed files are always present.
    assert!(files.contains_key("00-panel.conf"));
    assert!(files.contains_key("05-default.conf"));
    assert!(files.contains_key("10-acme.conf"));
}

#[test]
fn cert_not_ready_falls_back_to_http_only() {
    // A host with a cert that hasn't been issued yet (ready=false) must render
    // HTTP-only: no 443 server, no force-ssl redirect (PLAN.md §4).
    let mut host = base_host(4, "pending.example.com");
    host.certificate_id = Some(11);
    host.force_ssl = true;
    let mut cert = ready_cert(11, "pending", &["pending.example.com"]);
    cert.ready = false;
    let files = generate(&input(
        vec![host],
        vec![cert],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert!(
        !body.contains("listen 443"),
        "should not emit 443 when cert not ready:\n{body}"
    );
    assert!(
        !body.contains("return 301 https://"),
        "should not force-ssl when cert not ready:\n{body}"
    );
    assert!(body.contains("listen 80;"));
    assert!(body.contains("proxy_pass http://host_4;"));
}

#[test]
fn missing_cert_row_renders_http_only() {
    // certificate_id points at a cert that isn't in the input list at all.
    let mut host = base_host(6, "orphan.example.com");
    host.certificate_id = Some(999);
    let files = generate(&input(
        vec![host],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let (_, body) = only_host_file(&files);
    assert!(!body.contains("listen 443"));
    assert!(body.contains("listen 80;"));
}

#[test]
fn resolver_omitted_when_empty() {
    let mut s = settings(DefaultSite::NotFound, false);
    s.resolvers = vec![];
    let files = generate(&input(vec![], vec![], s)).unwrap();
    assert!(
        !files["00-panel.conf"].contains("resolver"),
        "empty resolver list must omit the directive"
    );
    // But the cache path and status server are still there.
    assert!(files["00-panel.conf"].contains("proxy_cache_path"));
    assert!(files["00-panel.conf"].contains("api /status/;"));
}

#[test]
fn multiple_hosts_sorted_and_named() {
    let files = generate(&input(
        vec![
            base_host(20, "b.example.com"),
            base_host(3, "a.example.com"),
        ],
        vec![],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    let host_files: Vec<&String> = files.keys().filter(|k| k.starts_with("20-host-")).collect();
    assert_eq!(
        host_files,
        vec![
            "20-host-20-b-example-com.conf",
            "20-host-3-a-example-com.conf"
        ]
    );
}

#[test]
fn slugify_sanitizes_domains() {
    assert_eq!(slugify("app.example.com"), "app-example-com");
    assert_eq!(slugify("*.example.com"), "example-com");
    assert_eq!(slugify("XN--80A1ACNY.XN--P1AI"), "xn--80a1acny-xn--p1ai");
    assert_eq!(slugify("a__b"), "a-b");
    assert_eq!(slugify("...---..."), "host");
    assert_eq!(slugify(""), "host");
}

#[test]
fn redirect_url_injection_rejected() {
    // A hostile redirect target must fail generation rather than escape the
    // `return` directive (defence in depth atop upstream validation).
    for evil in [
        "https://x.com/; return 200 \"pwned\"",
        "https://x.com/\nserver_name evil;",
        "javascript:alert(1)",
        "https://x.com/{}",
        "https://x.com/$host",
    ] {
        let s = settings(DefaultSite::Redirect(evil.into()), false);
        assert!(
            generate(&input(vec![], vec![], s)).is_err(),
            "redirect url should be rejected: {evil:?}"
        );
    }
    // A clean absolute URL is accepted.
    let s = settings(
        DefaultSite::Redirect("https://good.example.com/path".into()),
        false,
    );
    assert!(generate(&input(vec![], vec![], s)).is_ok());
}

// --------------------------------------------------------------- header/meta

#[test]
fn header_roundtrips_and_detects_drift() {
    let body = "server {\n    listen 80;\n}\n";
    let wrapped = with_header(body);
    assert!(wrapped.starts_with("# MANAGED BY angie-panel "));
    // Body after the header is byte-identical to the input.
    let after_header = wrapped.split_once('\n').unwrap().1;
    assert_eq!(after_header, body);

    let meta = managed_meta(&wrapped).expect("should parse our own header");
    assert!(meta.hash_matches, "freshly wrapped file must verify");
    assert_eq!(meta.generator_version, env!("CARGO_PKG_VERSION"));

    // Tamper with the body → hash no longer matches.
    let tampered = wrapped.replace("listen 80;", "listen 81;");
    let meta2 = managed_meta(&tampered).unwrap();
    assert!(!meta2.hash_matches, "edited body must be detected");
}

#[test]
fn header_hash_is_stable() {
    // Re-wrapping the same body yields an identical header (determinism is what
    // keeps drift detection from crying wolf).
    let body = "a\nb\nc\n";
    assert_eq!(with_header(body), with_header(body));
}

#[test]
fn managed_meta_ignores_foreign_files() {
    assert!(managed_meta("# some hand-written file\nserver {}\n").is_none());
    assert!(managed_meta("").is_none());
    assert!(managed_meta("no newline at all").is_none());
}

#[test]
fn full_fileset_is_lint_clean() {
    // Everything the generator emits for a rich host set must pass its own
    // level-2 linter — the generator is never allowed to produce a config the
    // trust boundary would reject.
    let mut https = base_host(7, "secure.example.com");
    https.certificate_id = Some(42);
    https.force_ssl = true;
    https.hsts = true;
    https.hsts_subdomains = true;
    https.block_exploits = true;
    https.cache_assets = true;
    https.websockets_upgrade = true;
    https.locations = vec![CustomLocation {
        path: "/api".into(),
        forward_scheme: Scheme::Http,
        forward_host: "10.0.0.2".into(),
        forward_port: 9000,
        rewrite: Some("/v2".into()),
        snippet: Some("client_max_body_size 50m;".into()),
    }];
    https.advanced_snippet = Some("proxy_buffering on;".into());
    let cert = ready_cert(42, "secure", &["secure.example.com"]);
    let plain = base_host(8, "plain.example.com");

    for site in [
        DefaultSite::NotFound,
        DefaultSite::Drop444,
        DefaultSite::Redirect("https://example.com/".into()),
        DefaultSite::Html,
    ] {
        let files = generate(&input(
            vec![https.clone(), plain.clone()],
            vec![cert.clone()],
            settings(site, true),
        ))
        .unwrap();
        let policy = lint::LintPolicy {
            snippets_dir: snippets_dir(),
            public_dir: public_dir(),
            allow_advanced_snippets: true,
            acme_account_key: PathBuf::from(TEST_ACCOUNT_KEY),
            allow_loopback_upstreams: false,
        };
        let violations = lint::check_fileset(&files, &policy);
        assert!(
            violations.is_empty(),
            "generator output must be lint-clean, got: {violations:#?}"
        );
    }
}

// ------------------------------------------------- e2e fixture binding

/// The Angie config `e2e/run.sh` boots into pebble. It is derived from the
/// generator here rather than written by hand: the harness exists to prove the
/// panel's ACME structure really issues against a live CA, and that proves
/// nothing about the panel if the file it runs has drifted from what the panel
/// emits. Regenerate with
/// `UPDATE_E2E_FIXTURE=1 cargo test -p angie-panel e2e_acme_fixture`.
const E2E_ACME_PATH: &str = "../e2e/angie/http.d/10-acme.conf";
/// The host file in its two states, under the name the panel really writes.
/// The harness starts from `pre/` and overwrites it with `ready/` in phase 2 —
/// the same re-apply the reconciler does when it observes the cert is issued.
const E2E_HOST_FILE: &str = "20-host-1-test-example-com.conf";
const E2E_HOST_PRE_DIR: &str = "../e2e/angie/generated/pre";
const E2E_HOST_READY_DIR: &str = "../e2e/angie/generated/ready";

const E2E_FIXTURE_HEADER: &str = "\
# GENERATED — do not edit by hand.
#
# Derived from generator::gen_acme by the test of the same name in
# backend/src/generator/tests.rs, which fails if this file drifts. Regenerate:
#   UPDATE_E2E_FIXTURE=1 cargo test -p angie-panel e2e_acme_fixture
#
# One http-01 certificate, exactly as the panel emits it: the collector server
# block on a unix socket carries `acme` + `server_name` (the authoritative SAN)
# and drives issuance; it never serves traffic.
#
# Two deltas from production, applied by that test and no others:
#   * the ACME directory points at pebble — the generator takes it from the
#     certificate's CA, so it is not reachable from a fixture;
#   * retry_after_error=5s (Angie's default is 2h) so the harness converges
#     when pebble isn't ready at Angie's first attempt.
";

/// The pebble-flavoured e2e config, built from real generator output.
fn e2e_acme_fixture() -> String {
    // Pre-issuance: the state the harness starts from.
    let cert = Certificate {
        ready: false,
        ..ready_cert(1, "web", &["test.example.com"])
    };
    let generated = gen_acme(&input(
        vec![],
        vec![cert],
        settings(DefaultSite::NotFound, false),
    ));

    let production = format!("acme_client web {LE_PROD_DIRECTORY};");
    assert!(
        generated.contains(&production),
        "the generator no longer emits `{production}`, so the e2e transform \
         below is silently doing nothing — fix the transform:\n{generated}"
    );
    let pebbled = generated.replace(
        &production,
        "acme_client web https://pebble:14000/dir retry_after_error=5s;",
    );
    format!("{E2E_FIXTURE_HEADER}{pebbled}")
}

/// The proxy host the harness serves, in the state named by `ready`. It points
/// at the harness's own origin (90-harness.conf) so the generated `proxy_pass`
/// has something real to reach.
fn e2e_host_fixture(ready: bool) -> String {
    let cert = Certificate {
        ready,
        ..ready_cert(1, "web", &["test.example.com"])
    };
    let mut host = base_host(1, "test.example.com");
    host.forward_host = "127.0.0.1".into();
    host.forward_port = 8080;
    host.certificate_id = Some(1);
    let files = generate(&input(
        vec![host],
        vec![cert],
        settings(DefaultSite::NotFound, false),
    ))
    .unwrap();
    files
        .get(E2E_HOST_FILE)
        .unwrap_or_else(|| {
            panic!(
                "the generator no longer emits {E2E_HOST_FILE}; it emits {:?} — \
                 update E2E_HOST_FILE and the compose mount together",
                files.keys().collect::<Vec<_>>()
            )
        })
        .clone()
}

/// Assert a committed e2e fixture still equals generator output, or rewrite it
/// under UPDATE_E2E_FIXTURE=1.
#[track_caller]
fn assert_e2e_fixture(path: PathBuf, actual: &str) {
    if std::env::var("UPDATE_E2E_FIXTURE").is_ok() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, actual).unwrap();
        return;
    }
    let committed = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
    assert_eq!(
        committed,
        actual,
        "{} no longer matches what the generator emits, so the ACME e2e is \
         testing a config the panel never produces. Regenerate: \
         UPDATE_E2E_FIXTURE=1 cargo test -p angie-panel e2e_",
        path.display()
    );
}

#[test]
fn e2e_acme_fixture_is_generator_output() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    assert_e2e_fixture(root.join(E2E_ACME_PATH), &e2e_acme_fixture());
}

#[test]
fn e2e_host_fixtures_are_generator_output() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    assert_e2e_fixture(
        root.join(E2E_HOST_PRE_DIR).join(E2E_HOST_FILE),
        &e2e_host_fixture(false),
    );
    assert_e2e_fixture(
        root.join(E2E_HOST_READY_DIR).join(E2E_HOST_FILE),
        &e2e_host_fixture(true),
    );
}

/// The states must actually differ in the way the harness relies on, or phase 2
/// would prove nothing: HTTP-only before issuance, a $acme_cert_* 443 block
/// after.
#[test]
fn e2e_host_states_differ_as_the_harness_assumes() {
    let pre = e2e_host_fixture(false);
    let ready = e2e_host_fixture(true);
    assert!(
        !pre.contains("listen 443"),
        "pre-issuance must be HTTP-only:\n{pre}"
    );
    assert!(
        !pre.contains("$acme_cert_"),
        "pre-issuance must not reference a cert:\n{pre}"
    );
    assert!(
        ready.contains("listen 443 ssl;"),
        "ready state must serve HTTPS:\n{ready}"
    );
    assert!(
        ready.contains("ssl_certificate     $acme_cert_web;"),
        "ready state must use the acme_client's cert variable:\n{ready}"
    );
    // Issuance is the collector block's job; a serving block carrying `acme`
    // would be a different structure than the panel's.
    assert!(
        !ready.contains("acme web;"),
        "serving block must not drive issuance:\n{ready}"
    );
}

/// Every `add_header` this generator emits must sit at server scope, never
/// inside a `location`.
///
/// Angie inherits add_header down a level only while the lower level declares
/// none of its own — one there drops ALL of them from above. That is silent:
/// the config still passes `angie -t`, the golden files still match byte for
/// byte, and the headers simply never reach the client. It shipped exactly that
/// way: cache-assets.conf carried `add_header X-Cache-Status` inside
/// `location /`, so every host with Cache assets on lost its HSTS, its Alt-Svc
/// (killing h3 discovery) and any custom response headers the operator had set,
/// while the panel went on reporting all three as enabled. Reproduced against
/// Angie 1.11.8, where the response carried X-Cache-Status and nothing else.
///
/// String-comparing goldens cannot see this — 20-host-ws-hsts-exploits.conf
/// contains both directives and passed throughout. So assert the invariant
/// instead of the bytes: any future snippet or feature that adds a header in a
/// location trips this, and has to move the header up or repeat the rest down.
#[test]
fn no_add_header_inside_a_location() {
    // Turn on everything that emits a header or a location.
    let mut host = base_host(1, "all.example.com");
    host.certificate_id = Some(1);
    host.cache_assets = true;
    host.hsts = true;
    host.hsts_subdomains = true;
    host.http3 = true;
    host.custom_headers = vec![CustomHeader {
        name: "X-Demo".into(),
        value: "1".into(),
        direction: HeaderDirection::Response,
    }];
    host.locations = vec![CustomLocation {
        path: "/api".into(),
        forward_scheme: Scheme::Http,
        forward_host: "192.168.1.11".into(),
        forward_port: 9000,
        rewrite: None,
        snippet: None,
    }];
    let cert = ready_cert(1, "all", &["all.example.com"]);
    let files = generate(&input(
        vec![host],
        vec![cert],
        settings(DefaultSite::NotFound, true),
    ))
    .expect("generate");

    // The generator only writes `include <path>;` — the snippet's own text never
    // reaches the output, and the path it prints (/usr/share/...) does not exist
    // on a dev box. So follow each include into the repo copy that gets packaged;
    // scanning the generated bytes alone is precisely how this shipped.
    let packaged = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packaging/snippets");

    for (name, body) in &files {
        let mut depth_of_location: Option<usize> = None;
        let mut depth = 0usize;
        for (n, line) in body.lines().enumerate() {
            let trimmed = line.trim();
            if depth_of_location.is_some() && trimmed.starts_with("add_header") {
                panic!(
                    "{name}:{} — add_header inside a location:\n  {trimmed}\n\
                     This drops every server-scope add_header (HSTS, Alt-Svc, \
                     custom headers) without any error. Emit it at server scope.",
                    n + 1
                );
            }
            if depth_of_location.is_some() && trimmed.starts_with("include ") {
                let file = trimmed
                    .trim_start_matches("include ")
                    .trim_end_matches(';')
                    .rsplit('/')
                    .next()
                    .unwrap_or_default();
                let src = packaged.join(file);
                let text = std::fs::read_to_string(&src).unwrap_or_else(|e| {
                    panic!(
                        "{name}:{} includes {file} inside a location, but {} is unreadable: {e}",
                        n + 1,
                        src.display()
                    )
                });
                for (m, sl) in text.lines().enumerate() {
                    assert!(
                        !sl.trim_start().starts_with("add_header"),
                        "{file}:{} — add_header inside a snippet included by \
                         {name}:{} (a location):\n  {}\n\
                         Angie drops every add_header above it: HSTS, Alt-Svc and \
                         the operator's custom headers, silently, with `angie -t` \
                         still passing. Move it to server scope in the generator.",
                        m + 1,
                        n + 1,
                        sl.trim()
                    );
                }
            }
            if trimmed.starts_with("location ") && trimmed.ends_with('{') {
                depth_of_location = Some(depth);
            }
            depth += line.matches('{').count();
            depth = depth.saturating_sub(line.matches('}').count());
            if let Some(d) = depth_of_location {
                if depth <= d {
                    depth_of_location = None;
                }
            }
        }
    }
}

/// The header hash is sha256 of the body, fixed by a known value
/// (sha256("hello world\n")) so a sha2/digest upgrade cannot change what
/// earlier releases wrote to disk without this failing.
#[test]
fn header_hash_matches_known_vector() {
    let out = with_header("hello world\n");
    let (header, body) = out.split_once('\n').unwrap();
    assert_eq!(body, "hello world\n");
    assert!(
        header
            .ends_with(" sha256:a948904f2f0f479b8f8197694b30184b0d2ed1c1cd2a1ec0fb85d299a192a447"),
        "unexpected header: {header}"
    );
}
