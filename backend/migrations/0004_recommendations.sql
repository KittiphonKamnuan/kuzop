-- Reading history of signed-in readers, used only to recommend stories to that reader.
-- Anonymous readers' history stays in their browser and is never stored here.
ALTER TABLE users
    ADD COLUMN personalize      BOOLEAN NOT NULL DEFAULT true,
    -- Reads at or before this moment are refused, so another device that still holds
    -- old local history cannot bring back what the reader cleared.
    ADD COLUMN reads_cleared_at TIMESTAMPTZ;

CREATE TABLE user_reads (
    user_id      BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    story_id     TEXT NOT NULL CHECK (char_length(story_id) BETWEEN 1 AND 200),
    -- 0..1 = how much of the story was read; up to +0.5 when the reader clapped.
    interest     REAL NOT NULL CHECK (interest BETWEEN 0 AND 1.5),
    last_read_at TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (user_id, story_id)
);
CREATE INDEX user_reads_last_read_idx ON user_reads (last_read_at);
