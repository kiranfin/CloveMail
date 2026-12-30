-- How an account logs in: 0 with a password, 1 with the Microsoft login.
ALTER TABLE accounts ADD sign_in INTEGER NOT NULL DEFAULT 0;
