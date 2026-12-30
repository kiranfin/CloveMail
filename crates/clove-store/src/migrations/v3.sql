-- 0.3.0, write and send. Existing accounts get no SMTP server here, the app fills it in.
ALTER TABLE accounts ADD smtp_host TEXT NOT NULL DEFAULT '';
ALTER TABLE accounts ADD smtp_port INTEGER NOT NULL DEFAULT 0;
ALTER TABLE accounts ADD smtp_tls INTEGER NOT NULL DEFAULT 0;
ALTER TABLE accounts ADD sender_name TEXT NOT NULL DEFAULT '';
ALTER TABLE accounts ADD signature TEXT NOT NULL DEFAULT '';
ALTER TABLE accounts ADD aliases TEXT NOT NULL DEFAULT '';
-- Whether the provider files sent mails by itself. NULL until it was seen.
ALTER TABLE accounts ADD files_sent INTEGER;

-- What an answer needs from the headers. NULL for contents saved before, which are read
-- again before they are answered.
ALTER TABLE bodies ADD reply_to TEXT;
ALTER TABLE bodies ADD refs TEXT;
ALTER TABLE bodies ADD list TEXT;

CREATE TABLE drafts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    account INTEGER NOT NULL REFERENCES accounts ON DELETE CASCADE,
    sender TEXT NOT NULL,
    recipients TEXT NOT NULL,
    copies TEXT NOT NULL,
    blind_copies TEXT NOT NULL,
    subject TEXT NOT NULL,
    text TEXT NOT NULL,
    cursor INTEGER NOT NULL,
    in_reply_to TEXT,
    refs TEXT NOT NULL,
    server_uid INTEGER,
    server_uidvalidity INTEGER,
    changed INTEGER NOT NULL
);
CREATE TABLE draft_files (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    draft INTEGER NOT NULL REFERENCES drafts ON DELETE CASCADE,
    name TEXT NOT NULL,
    media_type TEXT NOT NULL,
    size INTEGER NOT NULL,
    path TEXT NOT NULL
);
CREATE INDEX files_of_draft ON draft_files (draft);
-- A mail on its way out. Its draft stays until it was sent, so that it can be taken back
-- as it was.
CREATE TABLE outbox (
    draft INTEGER PRIMARY KEY REFERENCES drafts ON DELETE CASCADE,
    message_id TEXT NOT NULL,
    bytes BLOB NOT NULL,
    state INTEGER NOT NULL,
    due INTEGER NOT NULL,
    attempts INTEGER NOT NULL,
    failure INTEGER,
    refused TEXT NOT NULL DEFAULT '',
    -- Whether the sent folder was looked at since the state last changed.
    settled INTEGER NOT NULL DEFAULT 0
);
-- Suggestions for recipients, per account so that they leave with it. A forgotten one is
-- only hidden, or the next mail would bring it back.
CREATE TABLE contacts (
    account INTEGER NOT NULL REFERENCES accounts ON DELETE CASCADE,
    address TEXT NOT NULL COLLATE NOCASE,
    name TEXT NOT NULL,
    written INTEGER NOT NULL DEFAULT 0,
    received INTEGER NOT NULL DEFAULT 0,
    last_seen INTEGER NOT NULL,
    hidden INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (account, address)
);
