-- 0.6.0, what the user says about senders and mails, and answers that are waited for.

CREATE TABLE senders (
    address TEXT PRIMARY KEY COLLATE NOCASE,
    important INTEGER NOT NULL
);
CREATE TRIGGER judge_sender_said AFTER INSERT ON senders BEGIN
    UPDATE messages SET judged = 0 WHERE sender_address = new.address COLLATE NOCASE;
END;
CREATE TRIGGER judge_sender_resaid AFTER UPDATE ON senders BEGIN
    UPDATE messages SET judged = 0 WHERE sender_address = new.address COLLATE NOCASE;
END;
CREATE TRIGGER judge_sender_unsaid AFTER DELETE ON senders BEGIN
    UPDATE messages SET judged = 0 WHERE sender_address = old.address COLLATE NOCASE;
END;

-- What a rule said about a mail: 1 important, 0 not.
ALTER TABLE messages ADD COLUMN rule_choice INTEGER;
CREATE TRIGGER judge_rule_said AFTER UPDATE OF rule_choice ON messages
WHEN old.rule_choice IS NOT new.rule_choice
BEGIN
    UPDATE messages SET judged = 0 WHERE id = new.id;
END;

ALTER TABLE drafts ADD COLUMN awaits INTEGER NOT NULL DEFAULT 0;
-- Own mails that wait for an answer, by their Message-ID without brackets, so that the mark
-- is there before the sent copy is.
CREATE TABLE awaited (message_id TEXT PRIMARY KEY);
-- An answer ends the waiting. Sent mails (role 3) and drafts (role 4) are none.
CREATE TRIGGER answered_directly AFTER INSERT ON messages
WHEN new.in_reply_to IS NOT NULL
    AND coalesce((SELECT role FROM folders WHERE id = new.folder), -1) NOT IN (3, 4)
BEGIN
    DELETE FROM awaited WHERE message_id = new.in_reply_to;
END;
CREATE TRIGGER answered_in_conversation AFTER INSERT ON bodies
WHEN new.refs IS NOT NULL AND new.refs <> ''
    AND EXISTS (
        SELECT 1 FROM messages JOIN folders ON folders.id = messages.folder
        WHERE messages.id = new.message AND coalesce(folders.role, -1) NOT IN (3, 4)
    )
BEGIN
    DELETE FROM awaited
    WHERE instr(char(10) || new.refs || char(10), char(10) || message_id || char(10)) > 0;
END;
