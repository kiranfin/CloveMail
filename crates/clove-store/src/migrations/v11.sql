-- 0.5.0, rules.

CREATE TABLE rules (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    account INTEGER NOT NULL REFERENCES accounts ON DELETE CASCADE,
    position INTEGER NOT NULL,
    enabled INTEGER NOT NULL,
    -- Conditions and actions as JSON with a version.
    definition TEXT NOT NULL
);
-- What the rules did in the last 30 days. It outlives its rule and its mail, so that a mail
-- moved by a rule that was deleted since can still be found.
CREATE TABLE rule_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    account INTEGER NOT NULL REFERENCES accounts ON DELETE CASCADE,
    rule INTEGER NOT NULL,
    message INTEGER NOT NULL,
    message_id TEXT,
    received INTEGER NOT NULL,
    action INTEGER NOT NULL,
    target INTEGER,
    at INTEGER NOT NULL
);
CREATE INDEX rule_log_of ON rule_log (account, message_id);

-- The name of the mailing list a mail came through.
ALTER TABLE messages ADD COLUMN list_id TEXT;
-- Set for a mail that arrived in an inbox and that the rules have not looked at yet.
ALTER TABLE messages ADD COLUMN rules_pending INTEGER NOT NULL DEFAULT 0;
CREATE INDEX messages_rules ON messages (folder) WHERE rules_pending;
-- The highest number the inbox had when it was first read. Only mails above it are new.
ALTER TABLE folders ADD COLUMN rules_after INTEGER;
