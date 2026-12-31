//! The people suggested as recipients, counted from the mails that are saved.

use clove_core::{
    compose::Contact,
    mail::{AccountId, EmailAddress, Envelope, FolderId, FolderRole, Mailbox},
};
use rusqlite::{Connection, OptionalExtension as _, params};

use crate::{MailStore, Result, rows::role_number};

/// One sighting of an address: written to by the user, or received from.
fn count(
    db: &Connection,
    account: AccountId,
    who: &Mailbox,
    written: bool,
    seen: i64,
) -> Result<()> {
    if EmailAddress::parse(who.address()).is_err() {
        return Ok(());
    }
    db.prepare_cached(
        "INSERT INTO contacts (account, address, name, written, received, last_seen)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT (account, address) DO UPDATE SET
             written = written + ?4, received = received + ?5,
             name = iif(?3 != '' AND (?6 >= last_seen OR name = ''), ?3, name),
             last_seen = max(last_seen, ?6)",
    )?
    .execute(params![
        account.0,
        who.address(),
        who.name(),
        written,
        !written,
        seen
    ])?;
    Ok(())
}

/// Counts a mail that was not saved before: the sender of one that came in, the recipients
/// of one that was sent.
pub(crate) fn note(db: &Connection, folder: FolderId, mail: &Envelope) -> Result<()> {
    let found = db
        .prepare_cached("SELECT account, role FROM folders WHERE id = ?1")?
        .query_row([folder.0], |row| {
            Ok((AccountId(row.get(0)?), row.get::<_, Option<u8>>(1)?))
        })
        .optional()?;
    let Some((account, role)) = found else {
        return Ok(());
    };
    if role == Some(role_number(FolderRole::Inbox)) {
        count(db, account, &mail.from, false, mail.received)?;
    } else if role == Some(role_number(FolderRole::Sent)) {
        for who in mail.to.iter().chain(&mail.cc) {
            count(db, account, who, true, mail.received)?;
        }
    }
    Ok(())
}

impl MailStore {
    /// Everyone known from the mails of all accounts, without the forgotten ones. The user's
    /// own addresses come without a name: what mails from oneself carry is often the name of a
    /// program, such as the test mail of another mail client.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn contacts(&self) -> Result<Vec<Contact>> {
        let mut query = self.db.prepare(
            "SELECT address,
                 iif(address IN (SELECT address FROM accounts), '',
                     coalesce(max(nullif(name, '')), '')),
                 sum(written), sum(received), max(last_seen)
             FROM contacts GROUP BY address HAVING max(hidden) = 0",
        )?;
        let found = query.query_map([], |row| {
            Ok(Contact {
                address: row.get(0)?,
                name: row.get(1)?,
                written: row.get(2)?,
                received: row.get(3)?,
                last_seen: row.get(4)?,
            })
        })?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    /// Whether the user has written to an address, from any of their own.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn written_to(&self, address: &str) -> Result<bool> {
        let found = self
            .db
            .prepare_cached("SELECT 1 FROM contacts WHERE address = ?1 AND written > 0")?
            .exists([address])?;
        Ok(found)
    }

    /// Never suggests an address again. It is only hidden, or the next mail would bring it
    /// back.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn forget_contact(&mut self, address: &str) -> Result<()> {
        self.db.execute(
            "UPDATE contacts SET hidden = 1 WHERE address = ?1",
            [address],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Scratch, envelope, inbox, save};

    #[test]
    fn mails_that_come_in_and_go_out_are_counted_once() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, folder) = inbox(&mut store);
        let sent = store.folder(account, FolderRole::Sent, "Sent").unwrap().id;
        save(&mut store, folder, &envelope(1, "a"));
        save(&mut store, folder, &envelope(1, "a"));
        let mut out = envelope(2, "b");
        out.envelope.to = vec![Mailbox::new("", "MAX@example.org")];
        out.envelope.cc = vec![Mailbox::new("Kim", "kim@example.org")];
        save(&mut store, sent, &out);

        let mut known = store.contacts().unwrap();
        known.sort_by_key(|one| one.address.to_lowercase());

        assert_eq!(known.len(), 2);
        assert_eq!((known[0].name.as_str(), known[0].written), ("Kim", 1));
        assert_eq!((known[1].written, known[1].received), (1, 1));
        assert_eq!((known[1].name.as_str(), known[1].last_seen), ("Max", 2));
        assert!(store.written_to("kim@Example.org").unwrap());
        assert!(!store.written_to("nobody@example.org").unwrap());
    }

    #[test]
    fn an_own_address_takes_no_name_from_a_mail() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (_, folder) = inbox(&mut store);
        let mut test_mail = envelope(1, "a");
        test_mail.envelope.from = Mailbox::new("Microsoft Outlook", "Jo@Example.org");
        save(&mut store, folder, &test_mail);

        let known = store.contacts().unwrap();

        assert_eq!((known[0].name.as_str(), known[0].received), ("", 1));
    }

    #[test]
    fn a_forgotten_one_stays_away_and_an_account_takes_its_own_along() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, folder) = inbox(&mut store);
        save(&mut store, folder, &envelope(1, "a"));

        store.forget_contact("Max@Example.org").unwrap();
        save(&mut store, folder, &envelope(2, "b"));
        assert_eq!(store.contacts().unwrap(), []);

        store.remove_account(account).unwrap();
        assert_eq!(crate::testing::count(&store, "contacts"), 0);
    }
}
