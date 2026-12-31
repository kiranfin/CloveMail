-- 0.6.0, putting a mail aside. Only on this PC, like "done".

-- Until when and since when, in seconds since 1970. A time that has passed stays, it says
-- that the mail came back.
ALTER TABLE messages ADD COLUMN snoozed_until INTEGER;
ALTER TABLE messages ADD COLUMN snoozed_at INTEGER;
CREATE INDEX messages_snoozed ON messages (folder, snoozed_until)
WHERE snoozed_until IS NOT NULL;

-- A new mail of an inbox (role 0) that answers one that waits brings it back.
CREATE TRIGGER wake_on_reply AFTER INSERT ON messages
WHEN new.in_reply_to IS NOT NULL AND (SELECT role FROM folders WHERE id = new.folder) = 0
BEGIN
    UPDATE messages SET snoozed_until = new.received
    WHERE message_id = new.in_reply_to AND snoozed_until > new.received
        AND snoozed_at <= new.received;
END;
-- The content names the whole conversation before it, for an answer further down.
CREATE TRIGGER wake_on_conversation AFTER INSERT ON bodies
WHEN new.refs IS NOT NULL AND new.refs <> ''
BEGIN
    UPDATE messages SET snoozed_until = answer.received
    FROM (SELECT received FROM messages JOIN folders ON folders.id = messages.folder
          WHERE messages.id = new.message AND folders.role = 0) AS answer
    WHERE messages.snoozed_until > answer.received AND messages.snoozed_at <= answer.received
        AND instr(char(10) || new.refs || char(10),
                  char(10) || messages.message_id || char(10)) > 0;
END;
