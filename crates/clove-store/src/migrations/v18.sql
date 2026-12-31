-- 0.6.0, messages of Windows.

-- 1 while a mail that is new in an inbox, or comes back to it, was not looked at for one.
ALTER TABLE messages ADD COLUMN notify INTEGER NOT NULL DEFAULT 0;
CREATE INDEX messages_notify ON messages (notify) WHERE notify;

-- A mail that the user puts aside is told of when its time comes. One that is brought back
-- by hand is not, and neither is one that an answer woke: the answer is told of.
CREATE TRIGGER notify_when_back AFTER UPDATE OF snoozed_until, snoozed_at ON messages
BEGIN
    UPDATE messages SET notify = coalesce(
        new.snoozed_at IS NOT old.snoozed_at AND new.snoozed_until > new.snoozed_at, 0)
    WHERE id = new.id;
END;
