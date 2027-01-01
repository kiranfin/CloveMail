-- 0.9.0, a side panel that remembers what was opened, hidden folders, favorites and an order
-- of the addresses.

-- Where the address stands among the others.
ALTER TABLE accounts ADD COLUMN place INTEGER NOT NULL DEFAULT 0;
UPDATE accounts SET place = id;

ALTER TABLE folders ADD COLUMN hidden INTEGER NOT NULL DEFAULT 0;
-- NULL, or where the folder stands among the favorites.
ALTER TABLE folders ADD COLUMN favorite INTEGER;

-- What is open in the side panel, by its path: a level of the tree may have no folder. An
-- empty path is the address itself.
CREATE TABLE opened (
    account INTEGER NOT NULL REFERENCES accounts ON DELETE CASCADE,
    path TEXT NOT NULL,
    PRIMARY KEY (account, path)
);
