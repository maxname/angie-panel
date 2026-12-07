BEGIN TRANSACTION;
CREATE TABLE _sqlx_migrations (
    version BIGINT PRIMARY KEY,
    description TEXT NOT NULL,
    installed_on TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    success BOOLEAN NOT NULL,
    checksum BLOB NOT NULL,
    execution_time BIGINT NOT NULL
);
INSERT INTO "_sqlx_migrations" VALUES(1,'init','2026-12-07 20:47:40',1,X'C9D3694C1BBB1C21F779543F7B693E4991060D1BAC5D2792D05D50D5A46D9CCAAFDAC3C634D94724A3DAEECEFB0E4D99',1053503);
INSERT INTO "_sqlx_migrations" VALUES(2,'hosts','2026-12-07 20:47:40',1,X'D6DB6F990C816ABA67566782E6B14FE255F868F35D20B460BD0EEB4507AE11E926E80CA753353AB26587A985F197F504',925060);
INSERT INTO "_sqlx_migrations" VALUES(3,'access lists','2026-12-07 20:47:40',1,X'46EE3DC9B7B872A5C9D3DDE969DEC07B4A70A2CA8DA6FE0D25B01FDFE4A5EE182AAC1035F5FBB5D7F8A0D5E9326C688D',1508101);
INSERT INTO "_sqlx_migrations" VALUES(4,'redirect dead hosts','2026-12-07 20:47:40',1,X'C0970CFD2189B453E762972A7E6BAD67D19E9F03A95D18BF582830E5AF6A0E2984237F381E43CD1B21FFBFAA4BDEDDB6',655472);
INSERT INTO "_sqlx_migrations" VALUES(5,'streams','2026-12-07 20:47:40',1,X'A678B5DECCA88096FCD19AB68B109E22BE12EE97ADB09F71A1774AD31BD5F568A50E213D3A5427653D12668D235BB7D8',466572);
INSERT INTO "_sqlx_migrations" VALUES(6,'rate limits','2026-12-07 20:47:40',1,X'77ACC86DB321B5ECD041F7E87505E6915A8FFA880036007AB0794FEC2FE7D22F10D5706F2211AF50ECD02B78C8765E54',892193);
INSERT INTO "_sqlx_migrations" VALUES(7,'upstreams','2026-12-07 20:47:40',1,X'D3AAA06E115A3C88F8DCF73567AB9C3AB1B61AD03E60152EFEB9F7E26455D3FCAC56E86B8F8C70711462D77541780D2F',887380);
INSERT INTO "_sqlx_migrations" VALUES(8,'http3','2026-12-07 20:47:40',1,X'CBC61231D3E18537DCA3D59C5D9F37F69F56401F1B646C94C647E97598443046072894AF5A00BAAF030CC0A160DE9D50',883396);
INSERT INTO "_sqlx_migrations" VALUES(9,'user roles','2026-12-07 20:47:40',1,X'85BBB0BA231C19B95DF0CB2E1A39AA074E7F8AE3B104D053476C0597D9C230D26F1EB3B04C66D8B71F4F628233E994A0',835522);
INSERT INTO "_sqlx_migrations" VALUES(10,'bans','2026-12-07 20:47:40',1,X'575521F4ED503F32CC2604F58060676B0C10211E1B8A55DC68F04A0EABA59C464AB4EBDFA64B1AF873A563A0FB09FABB',476770);
INSERT INTO "_sqlx_migrations" VALUES(11,'mtls','2026-12-07 20:47:40',1,X'EDA1A96EBAD1463F1AE08559BFEDFDB63C13A3E188EF3595EA8C6A5049D54FC7889A7FAAA73E1A9667A513F09A21E0DC',1191981);
INSERT INTO "_sqlx_migrations" VALUES(12,'stream tls','2026-12-07 20:47:40',1,X'6F2F9479E0B4D907BAC8208E3849A1B9EB1C987D3E38E6B3E19C046EB55382DE3003708BAA3E7140FDC6719639E262D4',920096);
INSERT INTO "_sqlx_migrations" VALUES(13,'forward auth','2026-12-07 20:47:40',1,X'3EA926E1C7B7B0AFB0D9FEF7958941E2BC21C6B9DF76D3CEE88883B965ABAB9896CD4538EFE7EBFE2869B06008AB5F5B',1056324);
INSERT INTO "_sqlx_migrations" VALUES(14,'custom headers','2026-12-07 20:47:40',1,X'B1F9DFCCE7D91FFEA13784F6ACCFF107619C185FBEC1E6775CB9AEF033FF605ABCC2C768AAD7185CA24B74918D6A5AA9',851087);
INSERT INTO "_sqlx_migrations" VALUES(15,'maintenance','2026-12-07 20:47:40',1,X'35148F97565BC096D8E8D9D97823342B974351E86C6A08DB273AC91B3BA2CE791243B773F10FE906957E7F6825AC8362',1051374);
INSERT INTO "_sqlx_migrations" VALUES(16,'gzip','2026-12-07 20:47:40',1,X'13E02EE391EBF81D0E8B6AC3264C71881E35CA6EA964AD991A80309AAABF757A72CDAFA1699DC5A3724BAAF57DE7A5A9',851597);
INSERT INTO "_sqlx_migrations" VALUES(17,'audit log','2026-12-07 20:47:40',1,X'4704AC93E4CBFBA5B64D930914A481B64DF0B9C8D6EFA39280DC15304425ACB537D85D29D2B257743B3D474B02746CE4',577616);
INSERT INTO "_sqlx_migrations" VALUES(18,'error pages','2026-12-07 20:47:40',1,X'2127984C7E5EC14B80B8D8A9CA8A747AE721E2AFEB56F068685350E9DC82E501E60A7948A75FC4D84E3B49E3AA7CCA1F',934218);
INSERT INTO "_sqlx_migrations" VALUES(19,'sni routers','2026-12-07 20:47:40',1,X'4F8AE22964976A385BE3605F78A9F978CB1F715887FE963E995916F23787B0A6D069D2F07527612DA747F2363C729186',461937);
INSERT INTO "_sqlx_migrations" VALUES(20,'cert dns provider','2026-12-07 20:47:40',1,X'25526F6A326C1A8DAD27107C9EB3D7EFBCAE7CF26D06CFD81CFB96F86AD6C0208A5D8E536DC669BB9A48ECD2721084C4',1127868);
INSERT INTO "_sqlx_migrations" VALUES(21,'dns credentials','2026-12-07 20:47:40',1,X'3148DBC670D8D4C76453ED08B3D4AD5176D2514FB9152EB9130849903A326BC422C649F0EC3639350A87476153F164D1',424495);
INSERT INTO "_sqlx_migrations" VALUES(22,'proxy tuning','2026-12-07 20:47:40',1,X'634D0A4EDE953B34B6E4844A584339441AE80F7AE22BF87A2527CE91B50398141F9A7BE102D9F001A8FD630D7EAC0671',1219104);
INSERT INTO "_sqlx_migrations" VALUES(23,'reset orphan cert dns provider','2026-12-07 20:47:40',1,X'AB0F1288A8C626904C18AA3A9936E60AE4AF7067A48EBFF3E977D8029C3153ACC501107EA612AC8AEBEB5531EF9BEE4C',266089);
INSERT INTO "_sqlx_migrations" VALUES(24,'force ssl backfill','2026-12-07 20:47:40',1,X'98A8EAF4346D950CE32467AB3E86A4727D20D235A60F098F2E144B49571C0A6EF14FE14E245C6928DFB7FC1CEFCBE138',291757);
INSERT INTO "_sqlx_migrations" VALUES(25,'health checks','2026-12-07 20:47:40',1,X'9EAEC1D68120869F90FE5DBB0F405C85D47AA08D03775F5A00D4F7C2AFD084DBE546539374D85C87A7F7CB2875525963',1564813);
INSERT INTO "_sqlx_migrations" VALUES(26,'api tokens','2026-12-07 20:47:40',1,X'4D356354D508143014D03AECA1F31F70F74A48093E2A2EE75FDECA6C7105436E5F6844C91B58CD91E95AAF0B2104AD66',776323);
INSERT INTO "_sqlx_migrations" VALUES(27,'cert ca','2026-12-07 20:47:40',1,X'4E6A76A5EFD8CCAE0E90903AE5C984D16096B5A2BC2F1237E85B936BDB7EA195A0198ECC8EA3356AEBCC208C7493353D',1227128);
INSERT INTO "_sqlx_migrations" VALUES(28,'upstream pools','2026-12-07 20:47:40',1,X'517A56C19FB5F970B37202F5BA3A004036A62BCF9E2889F38038C851D07A0852F4FBB0DFA131A7B69A38C2834F6DB3F1',1607104);
INSERT INTO "_sqlx_migrations" VALUES(29,'templates','2026-12-07 20:47:40',1,X'4044A3D1F09BF8972FA5C9E5EB9D596C4DB1E741F7CFAC3C44D7E595849B3DC533D81795F99A70AA6BB98BB0CAE123F6',480656);
CREATE TABLE access_list_clients (
    id             INTEGER PRIMARY KEY,
    access_list_id INTEGER NOT NULL REFERENCES access_lists (id) ON DELETE CASCADE,
    directive      TEXT    NOT NULL,             -- 'allow' | 'deny'
    address        TEXT    NOT NULL              -- IP / CIDR / 'all'
);
CREATE TABLE access_list_users (
    id             INTEGER PRIMARY KEY,
    access_list_id INTEGER NOT NULL REFERENCES access_lists (id) ON DELETE CASCADE,
    username       TEXT    NOT NULL,
    password_hash  TEXT    NOT NULL              -- bcrypt
);
CREATE TABLE access_lists (
    id         INTEGER PRIMARY KEY,
    name       TEXT    NOT NULL,
    satisfy    TEXT    NOT NULL DEFAULT 'all',  -- 'any' | 'all'
    pass_auth  INTEGER NOT NULL DEFAULT 0,      -- pass the Authorization header upstream
    created_at INTEGER NOT NULL
);
CREATE TABLE api_tokens (
    id           INTEGER PRIMARY KEY,
    name         TEXT    NOT NULL,
    token_hash   TEXT    NOT NULL UNIQUE,  -- hex sha256 of the secret
    prefix       TEXT    NOT NULL,         -- first 8 chars, shown in the UI to tell tokens apart
    user_id      INTEGER REFERENCES users (id) ON DELETE CASCADE,
    is_local     INTEGER NOT NULL DEFAULT 0, -- the bootstrapped machine-local token
    created_at   INTEGER NOT NULL,
    last_used_at INTEGER,
    expires_at   INTEGER                   -- NULL = never expires
);
CREATE TABLE apply_history (
    id          INTEGER PRIMARY KEY,
    timestamp   INTEGER NOT NULL,
    db_revision INTEGER NOT NULL,
    result      TEXT    NOT NULL,  -- ok | validation_failed | reload_failed | error
    report      TEXT    NOT NULL   -- full ApplyReport JSON (includes the diff)
);
CREATE TABLE audit_log (
    id         INTEGER PRIMARY KEY,
    user_email TEXT,               -- NULL for unauthenticated requests (e.g. login)
    method     TEXT    NOT NULL,   -- POST / PUT / DELETE
    path       TEXT    NOT NULL,   -- request path, e.g. /api/hosts/5
    status     INTEGER NOT NULL,   -- response status code
    created_at INTEGER NOT NULL
);
CREATE TABLE bans (
    id         INTEGER PRIMARY KEY,
    address    TEXT    NOT NULL UNIQUE,  -- bare IP or IP/CIDR (v4 or v6)
    reason     TEXT,                     -- optional note (UI metadata only)
    created_at INTEGER NOT NULL
);
CREATE TABLE certificates (
    id           INTEGER PRIMARY KEY,
    -- acme_client name; immutable after creation (interpolated into
    -- $acme_cert_<name> variables): ^[a-z0-9_]{1,32}$
    name         TEXT    NOT NULL UNIQUE,
    domains      TEXT    NOT NULL,              -- JSON array, authoritative SAN
    challenge    TEXT    NOT NULL DEFAULT 'http',  -- http | dns | alpn
    key_type     TEXT    NOT NULL DEFAULT 'ecdsa', -- ecdsa | rsa
    email        TEXT,
    staging      INTEGER NOT NULL DEFAULT 0,
    status_cache TEXT,                          -- JSON, refreshed from /status API
    created_at   INTEGER NOT NULL
, dns_provider TEXT, ca TEXT NOT NULL DEFAULT 'letsencrypt');
INSERT INTO "certificates" VALUES(1,'example','["example.com"]','http','ecdsa',NULL,0,NULL,1700000000,NULL,'letsencrypt');
CREATE TABLE dead_hosts (
    id               INTEGER PRIMARY KEY,
    domains          TEXT    NOT NULL,               -- JSON array
    certificate_id   INTEGER REFERENCES certificates (id) ON DELETE RESTRICT,
    force_ssl        INTEGER NOT NULL DEFAULT 0,
    hsts             INTEGER NOT NULL DEFAULT 0,
    hsts_subdomains  INTEGER NOT NULL DEFAULT 0,
    http2            INTEGER NOT NULL DEFAULT 1,
    advanced_snippet TEXT,
    enabled          INTEGER NOT NULL DEFAULT 1,
    created_at       INTEGER NOT NULL,
    updated_at       INTEGER NOT NULL
);
CREATE TABLE dns_credentials (
    id         INTEGER PRIMARY KEY,
    provider   TEXT    NOT NULL,   -- provider TYPE id (dns_providers registry)
    name       TEXT    NOT NULL,   -- UI label, e.g. "Cloudflare — work"
    created_at INTEGER NOT NULL
);
CREATE TABLE health_beats (
    host_id    INTEGER NOT NULL,
    kind       TEXT    NOT NULL,          -- 'tcp' | 'http'
    ts         INTEGER NOT NULL,          -- unix seconds
    ok         INTEGER NOT NULL,          -- 1 = up
    latency_ms INTEGER,                   -- NULL when the attempt never connected
    error      TEXT                       -- NULL when ok
);
CREATE TABLE proxy_hosts (
    id                    INTEGER PRIMARY KEY,
    domains               TEXT    NOT NULL,      -- JSON array, idna-normalized
    forward_scheme        TEXT    NOT NULL DEFAULT 'http',
    forward_host          TEXT    NOT NULL,
    forward_port          INTEGER NOT NULL,
    websockets_upgrade    INTEGER NOT NULL DEFAULT 0,
    block_exploits        INTEGER NOT NULL DEFAULT 0,
    cache_assets          INTEGER NOT NULL DEFAULT 0,
    http2                 INTEGER NOT NULL DEFAULT 1,
    force_ssl             INTEGER NOT NULL DEFAULT 0,
    hsts                  INTEGER NOT NULL DEFAULT 0,
    hsts_subdomains       INTEGER NOT NULL DEFAULT 0,
    trust_forwarded_proto INTEGER NOT NULL DEFAULT 0,
    certificate_id        INTEGER REFERENCES certificates (id) ON DELETE RESTRICT,
    locations             TEXT    NOT NULL DEFAULT '[]',  -- JSON array
    advanced_snippet      TEXT,
    enabled               INTEGER NOT NULL DEFAULT 1,
    created_at            INTEGER NOT NULL,
    updated_at            INTEGER NOT NULL
, access_list_id INTEGER REFERENCES access_lists (id) ON DELETE SET NULL, rate_limit TEXT, upstream TEXT, http3 INTEGER NOT NULL DEFAULT 0, mtls TEXT, forward_auth TEXT, custom_headers TEXT, maintenance TEXT, gzip TEXT, error_pages TEXT, proxy_tuning TEXT, health_checks TEXT, upstream_pool_id INTEGER REFERENCES upstream_pools (id) ON DELETE RESTRICT);
INSERT INTO "proxy_hosts" VALUES(1,'["example.com"]','http','127.0.0.1',8080,0,0,0,1,0,0,0,0,1,'[]',NULL,1,1700000000,1700000000,NULL,NULL,NULL,0,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
CREATE TABLE redirect_hosts (
    id               INTEGER PRIMARY KEY,
    domains          TEXT    NOT NULL,               -- JSON array
    forward_scheme   TEXT    NOT NULL DEFAULT 'auto', -- auto | http | https (target scheme)
    forward_domain   TEXT    NOT NULL,               -- where to redirect to
    forward_http_code INTEGER NOT NULL DEFAULT 301,   -- 300-308
    preserve_path    INTEGER NOT NULL DEFAULT 1,
    certificate_id   INTEGER REFERENCES certificates (id) ON DELETE RESTRICT,
    force_ssl        INTEGER NOT NULL DEFAULT 0,
    hsts             INTEGER NOT NULL DEFAULT 0,
    hsts_subdomains  INTEGER NOT NULL DEFAULT 0,
    http2            INTEGER NOT NULL DEFAULT 1,
    block_exploits   INTEGER NOT NULL DEFAULT 0,
    advanced_snippet TEXT,
    enabled          INTEGER NOT NULL DEFAULT 1,
    created_at       INTEGER NOT NULL,
    updated_at       INTEGER NOT NULL
);
CREATE TABLE sessions (
    id         TEXT    PRIMARY KEY,
    user_id    INTEGER NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    created_at INTEGER NOT NULL,
    expires_at INTEGER NOT NULL
);
CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
INSERT INTO "settings" VALUES('fixture','sqlx-0.8.6');
CREATE TABLE sni_routers (
    id            INTEGER PRIMARY KEY,
    name          TEXT    NOT NULL,               -- UI label (also a config comment)
    incoming_port INTEGER NOT NULL,               -- stream port Angie listens on
    routes        TEXT    NOT NULL DEFAULT '[]',  -- JSON: [{sni, forward_host, forward_port}]
    default_host  TEXT    NOT NULL DEFAULT '',    -- catch-all backend host ('' = none)
    default_port  INTEGER NOT NULL DEFAULT 0,     -- catch-all backend port (0 = none)
    enabled       INTEGER NOT NULL DEFAULT 1,
    created_at    INTEGER NOT NULL,
    updated_at    INTEGER NOT NULL
);
CREATE TABLE streams (
    id             INTEGER PRIMARY KEY,
    incoming_port  INTEGER NOT NULL,               -- port Angie listens on
    forward_host   TEXT    NOT NULL,               -- upstream IP or hostname
    forward_port   INTEGER NOT NULL,
    tcp            INTEGER NOT NULL DEFAULT 1,
    udp            INTEGER NOT NULL DEFAULT 0,
    certificate_id INTEGER REFERENCES certificates (id) ON DELETE RESTRICT, -- optional TLS termination
    enabled        INTEGER NOT NULL DEFAULT 1,
    created_at     INTEGER NOT NULL,
    updated_at     INTEGER NOT NULL
, tls TEXT NOT NULL DEFAULT 'none');
INSERT INTO "streams" VALUES(1,2222,'127.0.0.1',22,1,0,NULL,1,1700000000,1700000000,'none');
CREATE TABLE templates (
    id         INTEGER PRIMARY KEY,
    kind       TEXT    NOT NULL,   -- 'proxy_host' | 'stream'
    name       TEXT    NOT NULL,   -- UI label; unique within a kind
    config     TEXT    NOT NULL,   -- JSON object, see above
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    UNIQUE (kind, name)
);
CREATE TABLE upstream_pools (
    id                INTEGER PRIMARY KEY,
    name              TEXT    NOT NULL UNIQUE,                 -- UI label, also a config comment
    servers           TEXT    NOT NULL DEFAULT '[]',           -- JSON array, see above
    method            TEXT    NOT NULL DEFAULT 'round_robin',  -- round_robin | least_conn | ip_hash
    max_fails         INTEGER NOT NULL DEFAULT 1,
    fail_timeout_secs INTEGER NOT NULL DEFAULT 10,
    created_at        INTEGER NOT NULL,
    updated_at        INTEGER NOT NULL
);
CREATE TABLE users (
    id            INTEGER PRIMARY KEY,
    email         TEXT    NOT NULL UNIQUE,
    password_hash TEXT    NOT NULL,
    created_at    INTEGER NOT NULL
, role TEXT NOT NULL DEFAULT 'admin');
INSERT INTO "users" VALUES(1,'admin@example.com','x',1700000000,'admin');
CREATE INDEX idx_sessions_expires ON sessions (expires_at);
CREATE INDEX idx_audit_created ON audit_log (created_at DESC);
CREATE INDEX idx_health_beats_lookup ON health_beats (host_id, kind, ts DESC);
CREATE INDEX idx_api_tokens_hash ON api_tokens (token_hash);
CREATE UNIQUE INDEX idx_api_tokens_local ON api_tokens (is_local) WHERE is_local = 1;
COMMIT;
