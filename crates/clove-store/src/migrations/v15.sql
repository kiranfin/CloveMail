-- 0.6.0, the start page.

-- Ticked off there. Only on this PC, since not every server keeps such a mark.
ALTER TABLE messages ADD COLUMN done INTEGER NOT NULL DEFAULT 0;
-- When an address was last up to date, in seconds since 1970, so that the start page can say
-- how old what it shows is.
ALTER TABLE accounts ADD COLUMN synced INTEGER;
CREATE INDEX messages_arrived ON messages (folder, received);
