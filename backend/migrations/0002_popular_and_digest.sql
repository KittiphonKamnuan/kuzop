-- Distinct visitors who clapped, used by the popularity score.
ALTER TABLE story_stats
    ADD COLUMN clappers BIGINT NOT NULL DEFAULT 0 CHECK (clappers >= 0);

UPDATE story_stats s
   SET clappers = c.n
  FROM (SELECT story_id, count(*) AS n FROM clap_visitors WHERE claps > 0 GROUP BY story_id) c
 WHERE c.story_id = s.story_id;

-- Per-story per-UTC-day aggregates for windowed popularity.
-- Primary key leads with day so window queries are an index range scan.
CREATE TABLE story_daily (
    day      DATE NOT NULL,
    story_id TEXT NOT NULL,
    views    BIGINT NOT NULL DEFAULT 0 CHECK (views >= 0),
    claps    BIGINT NOT NULL DEFAULT 0 CHECK (claps >= 0),
    clappers BIGINT NOT NULL DEFAULT 0 CHECK (clappers >= 0),
    PRIMARY KEY (day, story_id)
);
CREATE INDEX story_daily_story_day_idx ON story_daily (story_id, day);

-- Backfill: counts recorded before this migration are attributed to the day the
-- story row was last updated (the site went live the day before this migration).
INSERT INTO story_daily (day, story_id, views, claps, clappers)
SELECT (updated_at AT TIME ZONE 'UTC')::date, story_id, views, claps, clappers
  FROM story_stats;

-- Stories seen in STORIES_FILE. Rows inserted by the first sync are the baseline
-- (already published before digests existed) and are never treated as new.
CREATE TABLE story_catalog (
    story_id      TEXT PRIMARY KEY CHECK (char_length(story_id) BETWEEN 1 AND 200),
    first_seen_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    baseline      BOOLEAN NOT NULL DEFAULT false
);
CREATE INDEX story_catalog_new_idx ON story_catalog (first_seen_at) WHERE NOT baseline;

-- Newsletter digest drafts. Bodies hold the literal placeholder %%UNSUBSCRIBE_URL%%,
-- replaced per recipient at send time.
CREATE TABLE newsletter_drafts (
    id         BIGSERIAL PRIMARY KEY,
    status     TEXT NOT NULL DEFAULT 'draft'
               CHECK (status IN ('draft', 'superseded', 'sending', 'sent')),
    story_ids  TEXT[] NOT NULL,
    subject_th TEXT,
    html_th    TEXT,
    text_th    TEXT,
    subject_en TEXT,
    html_en    TEXT,
    text_en    TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    sent_at    TIMESTAMPTZ
);
CREATE INDEX newsletter_drafts_status_idx ON newsletter_drafts (status);

CREATE TABLE newsletter_draft_sends (
    draft_id      BIGINT NOT NULL REFERENCES newsletter_drafts (id) ON DELETE CASCADE,
    subscriber_id BIGINT NOT NULL REFERENCES subscribers (id) ON DELETE CASCADE,
    sent_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (draft_id, subscriber_id)
);
CREATE INDEX newsletter_draft_sends_subscriber_idx ON newsletter_draft_sends (subscriber_id);
