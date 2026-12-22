-- First-party, cookieless traffic counts. Only daily totals are kept.
-- Days are Asia/Bangkok days.
CREATE TABLE traffic_daily (
    day      DATE NOT NULL,
    -- total (key ''), page (path), source, country, device
    kind     TEXT NOT NULL CHECK (kind IN ('total', 'page', 'source', 'country', 'device')),
    key      TEXT NOT NULL CHECK (char_length(key) <= 200),
    visitors BIGINT NOT NULL DEFAULT 0,
    views    BIGINT NOT NULL DEFAULT 0,
    PRIMARY KEY (day, kind, key)
);

-- Who was already counted today, as a daily-rotating HMAC. Deleted after 48 hours,
-- so a visitor cannot be followed from one day to the next. path '' = the whole site.
CREATE TABLE visit_dedupe (
    visitor_hash BYTEA NOT NULL CHECK (octet_length(visitor_hash) = 32),
    path         TEXT NOT NULL,
    seen_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (visitor_hash, path)
);
CREATE INDEX visit_dedupe_seen_at_idx ON visit_dedupe (seen_at);

-- Accounts that may open /stats/. Managed with `kuzop-api owner-add`.
CREATE TABLE site_owners (
    email_norm TEXT PRIMARY KEY,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
