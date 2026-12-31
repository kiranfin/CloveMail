//! What the user decides about folders: which one has which use, and their new names.

use clove_core::mail::{AccountId, FolderId, FolderRole};
use rusqlite::{Connection, OptionalExtension as _, params};

use crate::{
    Folder, MailStore, Result,
    folders::{SELECT, folder},
    rows::role_number,
};

/// Gives the uses the user chose back to their folders, over what the server said.
pub(crate) fn keep_chosen(db: &Connection, account: AccountId) -> Result<()> {
    db.execute(
        "UPDATE folders SET role = NULL WHERE account = ?1 AND chosen IS NULL AND role IN
             (SELECT chosen FROM folders WHERE account = ?1 AND chosen IS NOT NULL)",
        [account.0],
    )?;
    db.execute(
        "UPDATE folders SET role = NULL WHERE account = ?1 AND chosen IS NOT NULL",
        [account.0],
    )?;
    db.execute(
        "UPDATE folders SET role = chosen WHERE account = ?1 AND chosen IS NOT NULL",
        [account.0],
    )?;
    Ok(())
}

impl MailStore {
    /// Makes a folder the one for `role` whatever the server says, or with `None` leaves it
    /// to the server again. The inbox cannot be changed.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn choose_role(
        &mut self,
        account: AccountId,
        folder: FolderId,
        role: Option<FolderRole>,
    ) -> Result<()> {
        let number = role.filter(|&r| r != FolderRole::Inbox).map(role_number);
        let change = self.db.transaction()?;
        let inbox = role_number(FolderRole::Inbox);
        change.execute(
            "UPDATE folders SET chosen = NULL WHERE account = ?1 AND chosen = ?2",
            params![account.0, number],
        )?;
        change.execute(
            "UPDATE folders SET role = NULL WHERE account = ?1 AND role = ?2",
            params![account.0, number],
        )?;
        change.execute(
            "UPDATE folders SET chosen = ?3, role = ?3
             WHERE account = ?1 AND id = ?2 AND role IS NOT ?4",
            params![account.0, folder.0, number, inbox],
        )?;
        change.commit()?;
        Ok(())
    }

    /// The folder the user chose for `role`, if they did.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn chosen_folder(&self, account: AccountId, role: FolderRole) -> Result<Option<Folder>> {
        let sql = format!("{SELECT} WHERE account = ?1 AND chosen = ?2");
        let found = self
            .db
            .query_row(&sql, params![account.0, role_number(role)], folder);
        Ok(found.optional()?)
    }

    /// Which account a folder belongs to.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn folder_account(&self, folder: FolderId) -> Result<Option<AccountId>> {
        let found = self.db.query_row(
            "SELECT account FROM folders WHERE id = ?1",
            [folder.0],
            |row| row.get(0).map(AccountId),
        );
        Ok(found.optional()?)
    }

    /// Takes over a new name of a folder and of those below it, so that their mails stay.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn rename_folder(&mut self, account: AccountId, folder: FolderId, new: &str) -> Result<()> {
        let Some(old) = self.folder_by_id(account, folder)? else {
            return Ok(());
        };
        let below = old.delimiter.map(|by| format!("{}{by}", old.name));
        self.db.execute(
            "UPDATE folders SET name = ?3 || substr(name, length(?2) + 1)
             WHERE account = ?1
               AND (name = ?2 OR (?4 IS NOT NULL AND substr(name, 1, length(?4)) = ?4))",
            params![account.0, old.name, new, below],
        )?;
        Ok(())
    }
}
