//! The addresses the user added.

use clove_core::mail::{Account, AccountId, AccountSettings, EmailAddress, Server, SignIn};
use rusqlite::{Row, params};

use crate::{
    MailStore, Result,
    rows::{color_number, color_of, symbol_number, symbol_of, tls_number, tls_of, unreadable},
};

fn sign_in_number(sign_in: SignIn) -> u8 {
    match sign_in {
        SignIn::Password => 0,
        SignIn::Microsoft => 1,
    }
}

fn sign_in_of(number: u8) -> SignIn {
    match number {
        1 => SignIn::Microsoft,
        _ => SignIn::Password,
    }
}

fn account(row: &Row) -> rusqlite::Result<Account> {
    let address: String = row.get("address")?;
    Ok(Account {
        id: AccountId(row.get("id")?),
        settings: AccountSettings {
            address: EmailAddress::parse(&address).map_err(|_| unreadable(1))?,
            name: row.get("name")?,
            color: color_of(row.get("color")?),
            symbol: symbol_of(row.get("symbol")?),
            server: Server {
                host: row.get("host")?,
                port: row.get("port")?,
                tls: tls_of(row.get("tls")?),
            },
            user: row.get("user")?,
            sign_in: sign_in_of(row.get("sign_in")?),
        },
    })
}

impl MailStore {
    /// Every account, in the order the user put them in.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn accounts(&self) -> Result<Vec<Account>> {
        let mut query = self
            .db
            .prepare("SELECT * FROM accounts ORDER BY place, id")?;
        let found = query.query_map([], account)?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    /// Saves a new account.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn add_account(&mut self, settings: &AccountSettings) -> Result<AccountId> {
        let server = &settings.server;
        self.db.execute(
            "INSERT INTO accounts
                 (address, name, color, host, port, tls, user, symbol, sign_in, place)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9,
                 (SELECT coalesce(max(place), 0) + 1 FROM accounts))",
            params![
                settings.address.as_str(),
                settings.name,
                color_number(settings.color),
                server.host,
                server.port,
                tls_number(server.tls),
                settings.user,
                symbol_number(settings.symbol),
                sign_in_number(settings.sign_in),
            ],
        )?;
        Ok(AccountId(self.db.last_insert_rowid()))
    }

    /// Replaces what the user decided about an account. Its mails stay.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn update_account(&mut self, account: &Account) -> Result<()> {
        let settings = &account.settings;
        let server = &settings.server;
        self.db.execute(
            "UPDATE accounts SET address = ?2, name = ?3, color = ?4, host = ?5, port = ?6,
             tls = ?7, user = ?8, symbol = ?9, sign_in = ?10 WHERE id = ?1",
            params![
                account.id.0,
                settings.address.as_str(),
                settings.name,
                color_number(settings.color),
                server.host,
                server.port,
                tls_number(server.tls),
                settings.user,
                symbol_number(settings.symbol),
                sign_in_number(settings.sign_in),
            ],
        )?;
        Ok(())
    }

    /// Puts the accounts in this order. One that is not named keeps its place.
    ///
    /// # Errors
    ///
    /// If the database fails. Nothing is changed then.
    pub fn order_accounts(&mut self, order: &[AccountId]) -> Result<()> {
        let change = self.db.transaction()?;
        for (place, id) in (1_i64..).zip(order) {
            change.execute(
                "UPDATE accounts SET place = ?2 WHERE id = ?1",
                params![id.0, place],
            )?;
        }
        change.commit()?;
        Ok(())
    }

    /// Removes an account with all its local mails. Nothing on the server changes.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn remove_account(&mut self, id: AccountId) -> Result<()> {
        self.db
            .execute("DELETE FROM accounts WHERE id = ?1", [id.0])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use clove_core::mail::{AddressColor, AddressSymbol, SignIn, Tls};

    use crate::testing::{Scratch, count, envelope, inbox, save, settings};

    #[test]
    fn an_account_comes_back_as_it_was_saved_and_changed() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let id = store.add_account(&settings()).unwrap();
        assert_eq!(store.accounts().unwrap()[0].settings, settings());

        let mut changed = store.accounts().unwrap().remove(0);
        changed.settings.color = AddressColor::Ocker;
        changed.settings.symbol = AddressSymbol::Star;
        changed.settings.server.tls = Tls::StartTls;
        changed.settings.sign_in = SignIn::Microsoft;
        store.update_account(&changed).unwrap();

        assert_eq!(store.accounts().unwrap(), [changed]);
        assert_eq!(store.accounts().unwrap()[0].id, id);
    }

    #[test]
    fn the_order_stays_and_a_new_account_goes_last() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let first = store.add_account(&settings()).unwrap();
        let second = store.add_account(&settings()).unwrap();

        store.order_accounts(&[second, first]).unwrap();
        let third = store.add_account(&settings()).unwrap();
        drop(store);

        let found = scratch.store().accounts().unwrap();
        let found: Vec<_> = found.iter().map(|account| account.id).collect();
        assert_eq!(found, [second, first, third]);
    }

    #[test]
    fn removing_an_account_leaves_nothing_of_its_mails() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, folder) = inbox(&mut store);
        save(&mut store, folder, &envelope(1, "Zebra"));

        store.remove_account(account).unwrap();

        for table in ["folders", "messages", "search"] {
            assert_eq!(count(&store, table), 0, "{table}");
        }
    }
}
