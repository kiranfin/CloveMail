-- 0.5.0, every folder of an account. A folder of the user's own has no role, which the old
-- table did not allow, so it is made anew. Foreign keys are off during an upgrade, so the
-- mails stay.
CREATE TABLE folders_new (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    account INTEGER NOT NULL REFERENCES accounts ON DELETE CASCADE,
    role INTEGER,
    name TEXT NOT NULL,
    uidvalidity INTEGER NOT NULL DEFAULT 0,
    -- What separates the levels of the name, NULL where there are none.
    delimiter TEXT,
    selectable INTEGER NOT NULL DEFAULT 1,
    -- The server's mark of the last change the local flags have seen, zero without one.
    modseq INTEGER NOT NULL DEFAULT 0,
    -- What the server said about the folder when it was last read, NULL before that.
    total INTEGER,
    uidnext INTEGER,
    unread INTEGER,
    status_modseq INTEGER,
    UNIQUE (account, role),
    UNIQUE (account, name)
);
INSERT INTO folders_new (id, account, role, name, uidvalidity)
SELECT id, account, role, name, uidvalidity FROM folders;
DROP TABLE folders;
ALTER TABLE folders_new RENAME TO folders;
