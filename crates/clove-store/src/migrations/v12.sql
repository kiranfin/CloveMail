-- 0.5.0, spam filter.

-- What the provider found when it checked the sender.
ALTER TABLE messages ADD COLUMN checks INTEGER NOT NULL DEFAULT 0;
-- How much a mail looks like spam, from 0 to 1. NULL until the filter has learned enough.
ALTER TABLE messages ADD COLUMN spam_score REAL;
-- How many of the learned mails of each kind had a word.
CREATE TABLE spam_words (
    word TEXT PRIMARY KEY,
    spam INTEGER NOT NULL,
    good INTEGER NOT NULL
) WITHOUT ROWID;
-- What was learned from each mail, so that it can be taken back exactly. Without a foreign key
-- to its account: what was learned stays when the address goes, unless the user says not.
CREATE TABLE spam_learned (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    account INTEGER NOT NULL,
    message INTEGER NOT NULL,
    message_id TEXT,
    received INTEGER NOT NULL,
    spam INTEGER NOT NULL,
    words TEXT NOT NULL
);
CREATE INDEX spam_learned_of ON spam_learned (account, message_id);
CREATE INDEX spam_learned_as ON spam_learned (spam);
