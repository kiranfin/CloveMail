-- 0.9.0, the trash that is emptied by itself.

CREATE TABLE trash_emptying (
    account INTEGER PRIMARY KEY REFERENCES accounts ON DELETE CASCADE,
    count INTEGER NOT NULL,
    -- 0 days, 1 weeks.
    unit INTEGER NOT NULL,
    enabled INTEGER NOT NULL,
    -- When it was last emptied or switched on, in seconds since 1970.
    since INTEGER NOT NULL,
    -- The folder it was switched on for. Without a foreign key, so that a folder that is
    -- gone is still noticed.
    folder INTEGER,
    -- 1 once it switched itself off because another folder became the trash, 2 once the
    -- user was told.
    stopped INTEGER NOT NULL DEFAULT 0
);
