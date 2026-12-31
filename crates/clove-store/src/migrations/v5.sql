-- Recipient suggestions from the mails that are already there. 0.2.0 only had inboxes, so
-- these are the senders.
INSERT OR IGNORE INTO contacts (account, address, name, written, received, last_seen)
SELECT folders.account, sender_address, max(sender_name), 0, count(*), max(received)
FROM messages JOIN folders ON folders.id = messages.folder
WHERE folders.role = 0 AND sender_address LIKE '%_@_%'
GROUP BY folders.account, sender_address COLLATE NOCASE;
-- Sent mails saved while 0.3.0 was built are fetched again, so that they are counted.
DELETE FROM messages WHERE folder IN (SELECT id FROM folders WHERE role = 3);
