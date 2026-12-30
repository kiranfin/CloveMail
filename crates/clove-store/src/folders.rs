//! The folders of an account that are used.

use clove_core::mail::{AccountId, FolderId, FolderRole};
use rusqlite::params;

use crate::{MailStore, Result, rows::role_number};

/// A folder as the store knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folder {
    /// Which one.
    pub id: FolderId,
    /// The name on the server.
    pub name: String,
    /// The server's mark of its numbering; zero before the first sync.
    pub uidvalidity: u32,
}

impl MailStore {
    /// The folder of an account with this role, made or renamed as needed.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn folder(&mut self, account: AccountId, role: FolderRole, name: &str) -> Result<Folder> {
        let folder = self.db.query_row(
            "INSERT INTO folders (account, role, name) VALUES (?1, ?2, ?3)
             ON CONFLICT (account, role) DO UPDATE SET name = excluded.name
             RETURNING id, name, uidvalidity",
            params![account.0, role_number(role), name],
            |row| {
                Ok(Folder {
                    id: FolderId(row.get(0)?),
                    name: row.get(1)?,
                    uidvalidity: row.get(2)?,
                })
            },
        )?;
        Ok(folder)
    }

    /// Forgets every folder of an account with its mails, for when the account now points
    /// at another mailbox.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn forget_mails(&mut self, account: AccountId) -> Result<()> {
        let change = self.db.transaction()?;
        change.execute("DELETE FROM folders WHERE account = ?1", [account.0])?;
        // Drafts stay, but what they know of the old mailbox must not reach the new one.
        change.execute(
            "UPDATE drafts SET server_uid = NULL, server_uidvalidity = NULL
             WHERE account = ?1",
            [account.0],
        )?;
        change.execute(
            "DELETE FROM discarded_drafts WHERE account = ?1",
            [account.0],
        )?;
        change.commit()?;
        Ok(())
    }

    /// Takes over the server's numbering. If it changed, the old numbers mean nothing any
    /// more: the mails of the folder and what was waiting for them are forgotten.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn set_uidvalidity(&mut self, folder: FolderId, uidvalidity: u32) -> Result<()> {
        let change = self.db.transaction()?;
        let changed = change.execute(
            "UPDATE folders SET uidvalidity = ?2 WHERE id = ?1 AND uidvalidity != ?2",
            params![folder.0, uidvalidity],
        )?;
        if changed > 0 {
            change.execute("DELETE FROM messages WHERE folder = ?1", [folder.0])?;
            change.execute("DELETE FROM pending_actions WHERE folder = ?1", [folder.0])?;
        }
        change.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Scratch, envelope, inbox, save};

    #[test]
    fn a_folder_is_made_once_and_follows_a_new_name() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, inbox) = inbox(&mut store);

        let again = store
            .folder(account, FolderRole::Inbox, "Posteingang")
            .unwrap();

        assert_eq!((again.id, again.name.as_str()), (inbox, "Posteingang"));
    }

    #[test]
    fn forgetting_the_mails_of_an_account_leaves_the_account() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, folder) = inbox(&mut store);
        save(&mut store, folder, &envelope(1, "Zebra"));

        store.forget_mails(account).unwrap();

        assert_eq!(store.inbox().unwrap().len(), 0);
        assert_eq!(store.accounts().unwrap().len(), 1);
    }

    #[test]
    fn a_new_numbering_forgets_the_old_mails_and_the_same_one_keeps_them() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (_, folder) = inbox(&mut store);
        store.set_uidvalidity(folder, 7).unwrap();
        save(&mut store, folder, &envelope(1, "Zebra"));

        store.set_uidvalidity(folder, 7).unwrap();
        assert_eq!(store.uids(folder).unwrap(), [1]);

        store.set_uidvalidity(folder, 8).unwrap();
        assert_eq!(store.uids(folder).unwrap().len(), 0);
    }
}
