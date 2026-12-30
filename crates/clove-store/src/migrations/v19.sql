-- 0.7.0, at a glance.

-- The sentence of a mail of an inbox that matters most, written with its verdict, since
-- choosing it anew for every look at the start page takes too long.
ALTER TABLE messages ADD COLUMN sentence TEXT;
