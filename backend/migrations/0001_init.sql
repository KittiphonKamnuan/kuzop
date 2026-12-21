-- Aggregated per-story counters.
CREATE TABLE story_stats (
    story_id   TEXT PRIMARY KEY CHECK (char_length(story_id) BETWEEN 1 AND 200),
    views      BIGINT NOT NULL DEFAULT 0 CHECK (views >= 0),
    claps      BIGINT NOT NULL DEFAULT 0 CHECK (claps >= 0),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- One row per (story, daily visitor hash). The visitor hash is an HMAC of
-- (UTC day, client IP, User-Agent) keyed by a server secret; raw IPs are never stored.
-- Rows older than 48h are deleted by a background task.
CREATE TABLE view_dedupe (
    story_id     TEXT NOT NULL,
    visitor_hash BYTEA NOT NULL CHECK (octet_length(visitor_hash) = 32),
    seen_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (story_id, visitor_hash)
);
CREATE INDEX view_dedupe_seen_at_idx ON view_dedupe (seen_at);

-- Claps given by one (stable hashed) visitor to one story, capped at 50.
CREATE TABLE clap_visitors (
    story_id     TEXT NOT NULL,
    visitor_hash BYTEA NOT NULL CHECK (octet_length(visitor_hash) = 32),
    claps        INTEGER NOT NULL DEFAULT 0 CHECK (claps BETWEEN 0 AND 50),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (story_id, visitor_hash)
);

CREATE TABLE subscribers (
    id                   BIGSERIAL PRIMARY KEY,
    email                TEXT NOT NULL CHECK (char_length(email) BETWEEN 3 AND 254),
    email_norm           TEXT NOT NULL UNIQUE,
    lang                 TEXT NOT NULL CHECK (lang IN ('th', 'en')),
    status               TEXT NOT NULL CHECK (status IN ('pending', 'confirmed', 'unsubscribed')),
    -- SHA-256 of the confirmation token; the raw token is only sent by email.
    confirm_token_hash   BYTEA UNIQUE,
    confirm_expires_at   TIMESTAMPTZ,
    confirm_sent_at      TIMESTAMPTZ,
    -- Random per-subscriber nonce; the unsubscribe token is HMAC(secret, id, nonce)
    -- so it is never stored and a database dump alone cannot forge it.
    unsubscribe_nonce    BYTEA NOT NULL CHECK (octet_length(unsubscribe_nonce) = 16),
    created_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    confirmed_at         TIMESTAMPTZ,
    unsubscribed_at      TIMESTAMPTZ
);
CREATE INDEX subscribers_status_idx ON subscribers (status);
CREATE INDEX subscribers_pending_created_idx ON subscribers (created_at) WHERE status = 'pending';

-- Which newsletter issue went to which subscriber (prevents double sends).
CREATE TABLE newsletter_sends (
    story_id      TEXT NOT NULL,
    subscriber_id BIGINT NOT NULL REFERENCES subscribers (id) ON DELETE CASCADE,
    sent_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (story_id, subscriber_id)
);
CREATE INDEX newsletter_sends_subscriber_idx ON newsletter_sends (subscriber_id);
