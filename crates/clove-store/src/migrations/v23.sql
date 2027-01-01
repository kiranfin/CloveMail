-- 0.9.0, folders in an order of the user's.

-- NULL, or where the folder stands among those beside it. Without a place it goes by name,
-- behind those with one.
ALTER TABLE folders ADD COLUMN place INTEGER;
