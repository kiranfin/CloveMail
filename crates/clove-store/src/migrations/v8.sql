-- How an account sends: 0 through its SMTP server, 1 through Microsoft Graph.
ALTER TABLE accounts ADD send_way INTEGER NOT NULL DEFAULT 0;
