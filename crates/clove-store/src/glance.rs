//! What the database knows that decides whether a mail gets sentences above it.

use clove_core::mail::{FolderRole, MessageKey};
use rusqlite::params;

use crate::{MailStore, Result, rows::role_number};

impl MailStore {
    /// Whether no sentences belong above the mail: its code to sign in has a line of its own,
    /// and the user knows what stands in an own mail.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn without_glance(&self, key: MessageKey) -> Result<bool> {
        let mut query = self.db.prepare_cached(
            "SELECT 1 FROM messages JOIN folders ON folders.id = messages.folder
             WHERE messages.id = ?1
                 AND (messages.code IS NOT NULL OR folders.role IN (?2, ?3))",
        )?;
        let own = [FolderRole::Sent, FolderRole::Drafts].map(role_number);
        Ok(query.exists(params![key.0, own[0], own[1]])?)
    }
}

#[cfg(test)]
#[path = "glance_tests.rs"]
mod tests;
