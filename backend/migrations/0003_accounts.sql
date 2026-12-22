-- Reader accounts. Sign-in is passwordless: a 6-digit code sent by email.
CREATE TABLE users (
    id            BIGSERIAL PRIMARY KEY,
    email         TEXT NOT NULL CHECK (char_length(email) BETWEEN 3 AND 254),
    email_norm    TEXT NOT NULL UNIQUE,
    display_name  TEXT CHECK (char_length(display_name) BETWEEN 1 AND 50),
    avatar_color  TEXT NOT NULL DEFAULT 'clay'
                  CHECK (avatar_color IN ('clay', 'ochre', 'moss', 'teal', 'indigo', 'plum')),
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_login_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- At most one live code per address. The code is stored as an HMAC keyed by the server
-- secret (a plain hash of 6 digits could be reversed from a database dump).
CREATE TABLE login_codes (
    email_norm        TEXT PRIMARY KEY,
    code_hash         BYTEA NOT NULL CHECK (octet_length(code_hash) = 32),
    expires_at        TIMESTAMPTZ NOT NULL,
    attempts          INT NOT NULL DEFAULT 0,
    sent_at           TIMESTAMPTZ NOT NULL,
    window_started_at TIMESTAMPTZ NOT NULL,
    sent_count        INT NOT NULL
);

-- SHA-256 of the session token; the raw token exists only in the reader's cookie.
CREATE TABLE sessions (
    token_hash   BYTEA PRIMARY KEY CHECK (octet_length(token_hash) = 32),
    user_id      BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_seen_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at   TIMESTAMPTZ NOT NULL
);
CREATE INDEX sessions_user_idx ON sessions (user_id);
CREATE INDEX sessions_expires_idx ON sessions (expires_at);
