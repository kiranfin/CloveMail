-- 0.5.0, moving mails and choosing what a folder is for.

-- Where a moved mail goes, and which local mail it is, so that it keeps its entry.
ALTER TABLE pending_actions ADD COLUMN target INTEGER REFERENCES folders ON DELETE CASCADE;
ALTER TABLE pending_actions ADD COLUMN message INTEGER;
-- The use the user gave a folder, which wins over what the server says.
ALTER TABLE folders ADD COLUMN chosen INTEGER;
