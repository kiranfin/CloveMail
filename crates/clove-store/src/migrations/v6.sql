-- The most bytes the server for sending takes in one mail, zero while it has not said.
ALTER TABLE accounts ADD smtp_limit INTEGER NOT NULL DEFAULT 0;
