-- 0.9.0, rules that delete what they moved to the trash after some days.

-- The row of the mail is not enough: it can go and come back while the mail moves. So it is
-- known by its Message-ID and the date the server received it.
CREATE TABLE trash_deadlines (
    account INTEGER NOT NULL REFERENCES accounts ON DELETE CASCADE,
    message_id TEXT NOT NULL,
    received INTEGER NOT NULL,
    -- From when on it is deleted, in seconds since 1970.
    due INTEGER NOT NULL,
    PRIMARY KEY (account, message_id, received)
);

-- The days of the deadline, for the log of the rules.
ALTER TABLE rule_log ADD COLUMN days INTEGER;
