-- Server copies of drafts that are not wanted any more: the draft was thrown away or moved
-- to another account. They are removed from the drafts folder when the server is reached.
CREATE TABLE discarded_drafts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    account INTEGER NOT NULL REFERENCES accounts ON DELETE CASCADE,
    uid INTEGER NOT NULL,
    uidvalidity INTEGER NOT NULL
);
