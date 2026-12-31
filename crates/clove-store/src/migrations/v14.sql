-- 0.6.0, importance and kinds.

-- What the header says about being a newsletter or urgent. Mails saved before say neither.
ALTER TABLE messages ADD COLUMN bulk INTEGER NOT NULL DEFAULT 0;
ALTER TABLE messages ADD COLUMN urgent INTEGER NOT NULL DEFAULT 0;
-- The version of the rules that judged a mail, 0 while it waits to be judged.
ALTER TABLE messages ADD COLUMN judged INTEGER NOT NULL DEFAULT 0;
ALTER TABLE messages ADD COLUMN important INTEGER NOT NULL DEFAULT 0;
ALTER TABLE messages ADD COLUMN points INTEGER NOT NULL DEFAULT 0;
-- The names of the signs apart by commas, a deadline with its day.
ALTER TABLE messages ADD COLUMN reasons TEXT NOT NULL DEFAULT '';
ALTER TABLE messages ADD COLUMN code TEXT;
ALTER TABLE messages ADD COLUMN kind INTEGER NOT NULL DEFAULT 0;
CREATE INDEX messages_judged ON messages (judged, received DESC);
-- For finding what a change touches.
CREATE INDEX messages_id ON messages (message_id);
CREATE INDEX messages_replies ON messages (in_reply_to);
CREATE INDEX messages_sender ON messages (sender_address COLLATE NOCASE);

-- A change of what a verdict was made from makes the mail wait again, whoever changed it.
CREATE TRIGGER judge_changed AFTER UPDATE OF flagged, spam_score, folder ON messages
WHEN old.flagged IS NOT new.flagged OR old.spam_score IS NOT new.spam_score
    OR old.folder IS NOT new.folder
BEGIN
    UPDATE messages SET judged = 0 WHERE id = new.id;
END;
CREATE TRIGGER judge_content AFTER INSERT ON bodies BEGIN
    UPDATE messages SET judged = 0 WHERE id = new.message;
END;
-- A sent mail (role 3) may turn others into answers to the user.
CREATE TRIGGER judge_replies AFTER INSERT ON messages
WHEN (SELECT role FROM folders WHERE id = new.folder) = 3
BEGIN
    UPDATE messages SET judged = 0 WHERE in_reply_to = new.message_id;
END;
-- The first mail to somebody makes them known.
CREATE TRIGGER judge_new_contact AFTER INSERT ON contacts WHEN new.written > 0 BEGIN
    UPDATE messages SET judged = 0 WHERE sender_address = new.address COLLATE NOCASE;
END;
CREATE TRIGGER judge_known_contact AFTER UPDATE OF written ON contacts
WHEN old.written = 0 AND new.written > 0
BEGIN
    UPDATE messages SET judged = 0 WHERE sender_address = new.address COLLATE NOCASE;
END;
-- The addresses of the user and the use of a folder count for every mail.
CREATE TRIGGER judge_new_account AFTER INSERT ON accounts BEGIN
    UPDATE messages SET judged = 0;
END;
CREATE TRIGGER judge_lost_account AFTER DELETE ON accounts BEGIN
    UPDATE messages SET judged = 0;
END;
CREATE TRIGGER judge_addresses AFTER UPDATE OF address, aliases ON accounts
WHEN old.address IS NOT new.address OR old.aliases IS NOT new.aliases
BEGIN
    UPDATE messages SET judged = 0;
END;
CREATE TRIGGER judge_folder_use AFTER UPDATE OF role ON folders WHEN old.role IS NOT new.role
BEGIN
    UPDATE messages SET judged = 0;
END;
