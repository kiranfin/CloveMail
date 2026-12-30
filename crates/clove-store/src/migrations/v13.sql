-- 0.5.0, spam filter in the app.

-- Whether mails that are surely spam are moved to the spam folder as they arrive.
ALTER TABLE accounts ADD COLUMN move_spam INTEGER NOT NULL DEFAULT 0;
