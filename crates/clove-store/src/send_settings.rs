//! The sender side of the accounts: name, signature, aliases and the server for sending.

use clove_core::mail::{AccountId, EmailAddress, SendSettings, SendWay, Server};
use rusqlite::{Row, params};

use crate::{
    MailStore, Result,
    rows::{tls_number, tls_of},
};

fn send_settings(row: &Row) -> rusqlite::Result<SendSettings> {
    let host: String = row.get("smtp_host")?;
    let aliases: String = row.get("aliases")?;
    let server = if host.is_empty() {
        None
    } else {
        Some(Server {
            host,
            port: row.get("smtp_port")?,
            tls: tls_of(row.get("smtp_tls")?),
        })
    };
    Ok(SendSettings {
        sender_name: row.get("sender_name")?,
        signature: row.get("signature")?,
        // One that cannot be read is left out, so that the account stays usable.
        aliases: aliases
            .lines()
            .filter_map(|line| EmailAddress::parse(line).ok())
            .collect(),
        server,
    })
}

impl MailStore {
    /// How an account writes mails.
    ///
    /// # Errors
    ///
    /// If the database fails or there is no such account.
    pub fn send_settings(&self, account: AccountId) -> Result<SendSettings> {
        let found = self.db.query_row(
            "SELECT * FROM accounts WHERE id = ?1",
            [account.0],
            send_settings,
        )?;
        Ok(found)
    }

    /// Saves how an account writes mails.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn set_send_settings(&mut self, account: AccountId, send: &SendSettings) -> Result<()> {
        let server = send.server.as_ref();
        let aliases: Vec<&str> = send.aliases.iter().map(EmailAddress::as_str).collect();
        self.db.execute(
            "UPDATE accounts SET sender_name = ?2, signature = ?3, aliases = ?4,
             smtp_host = ?5, smtp_port = ?6, smtp_tls = ?7 WHERE id = ?1",
            params![
                account.0,
                send.sender_name,
                send.signature,
                aliases.join("\n"),
                server.map_or("", |server| server.host.as_str()),
                server.map_or(0, |server| server.port),
                server.map_or(0, |server| tls_number(server.tls)),
            ],
        )?;
        Ok(())
    }

    /// By which way an account sends.
    ///
    /// # Errors
    ///
    /// If the database fails or there is no such account.
    pub fn send_way(&self, account: AccountId) -> Result<SendWay> {
        let sql = "SELECT send_way FROM accounts WHERE id = ?1";
        let number: u8 = self.db.query_row(sql, [account.0], |row| row.get(0))?;
        Ok(if number == 1 {
            SendWay::Graph
        } else {
            SendWay::Smtp
        })
    }

    /// Saves by which way an account sends.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn set_send_way(&mut self, account: AccountId, way: SendWay) -> Result<()> {
        let sql = "UPDATE accounts SET send_way = ?2 WHERE id = ?1";
        let number = u8::from(way == SendWay::Graph);
        self.db.execute(sql, params![account.0, number])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use clove_core::mail::Tls;

    use super::*;
    use crate::testing::{Scratch, settings};

    #[test]
    fn what_an_account_writes_with_comes_back_as_it_was_saved() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let id = store.add_account(&settings()).unwrap();
        assert_eq!(store.send_settings(id).unwrap(), SendSettings::default());
        let send = SendSettings {
            sender_name: "Jo".to_owned(),
            signature: "Jo\nexample.org".to_owned(),
            aliases: vec![EmailAddress::parse("info@example.org").unwrap()],
            server: Some(Server {
                host: "smtp.example.org".to_owned(),
                port: 587,
                tls: Tls::StartTls,
            }),
        };

        store.set_send_settings(id, &send).unwrap();

        assert_eq!(store.send_settings(id).unwrap(), send);
        assert_eq!(store.sending_server(id).unwrap(), send.server);
    }

    #[test]
    fn the_way_of_sending_stays_until_it_is_changed() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let id = store.add_account(&settings()).unwrap();
        assert_eq!(store.send_way(id).unwrap(), SendWay::Smtp);

        store.set_send_way(id, SendWay::Graph).unwrap();
        store
            .set_send_settings(id, &SendSettings::default())
            .unwrap();

        assert_eq!(store.send_way(id).unwrap(), SendWay::Graph);
    }
}
