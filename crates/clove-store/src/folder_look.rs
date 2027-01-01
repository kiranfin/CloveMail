//! How the side panel shows the folders: which are hidden, which are favorites and what is
//! open. All of it is only about looks and stays on this PC.

use clove_core::mail::{AccountId, FolderId};
use rusqlite::params;

use crate::{MailStore, Result};

impl MailStore {
    /// Leaves a folder out of the side panel, or shows it again.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn set_hidden(&mut self, account: AccountId, folder: FolderId, hidden: bool) -> Result<()> {
        self.db.execute(
            "UPDATE folders SET hidden = ?3 WHERE account = ?1 AND id = ?2",
            params![account.0, folder.0, hidden],
        )?;
        Ok(())
    }

    /// Makes a folder a favorite, behind those there are, or none any more.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn set_favorite(
        &mut self,
        account: AccountId,
        folder: FolderId,
        favorite: bool,
    ) -> Result<()> {
        // One that is a favorite already keeps its place.
        self.db.execute(
            "UPDATE folders SET favorite = CASE WHEN ?3 THEN coalesce(favorite,
                 (SELECT coalesce(max(favorite), 0) + 1 FROM folders)) END
             WHERE account = ?1 AND id = ?2",
            params![account.0, folder.0, favorite],
        )?;
        Ok(())
    }

    /// Lists these folders in this order.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn order_folders(&mut self, account: AccountId, folders: &[FolderId]) -> Result<()> {
        let change = self.db.transaction()?;
        for (place, folder) in (1_u32..).zip(folders) {
            change.execute(
                "UPDATE folders SET place = ?3 WHERE account = ?1 AND id = ?2",
                params![account.0, folder.0, place],
            )?;
        }
        change.commit()?;
        Ok(())
    }

    /// What is open in the side panel. An empty path is the address itself.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn opened(&self) -> Result<Vec<(AccountId, String)>> {
        let mut query = self.db.prepare("SELECT account, path FROM opened")?;
        let found = query.query_map([], |row| Ok((AccountId(row.get(0)?), row.get(1)?)))?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    /// Notes that something in the side panel was opened or closed.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn set_opened(&mut self, account: AccountId, path: &str, open: bool) -> Result<()> {
        let sql = if open {
            "INSERT OR IGNORE INTO opened (account, path) VALUES (?1, ?2)"
        } else {
            "DELETE FROM opened WHERE account = ?1 AND path = ?2"
        };
        self.db.execute(sql, params![account.0, path])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
