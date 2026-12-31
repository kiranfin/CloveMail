//! What the database knows that decides whether a mail gets sentences above it, and the
//! sentence it keeps for the line of the start page.

use clove_core::{
    glance::{Situation, glance, strongest},
    mail::{FolderRole, Message, MessageKey},
    mail_html,
};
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

    /// The sentence to store with the verdict on a mail, for its line on the start page. Only
    /// a mail of an inbox can get there, and it stays silent wherever the reader is silent
    /// above the mail; `code` says that one to sign in was just found in it.
    pub(crate) fn sentence_of(&self, mail: &Message, code: bool) -> Result<Option<String>> {
        if code || !self.lies_in(mail, FolderRole::Inbox)? || self.counts_as_spam(mail)? {
            return Ok(None);
        }
        let Some((text, html)) = self.written(mail.key)? else {
            return Ok(None);
        };
        let document = mail_html::document(text.as_deref(), html.as_deref());
        let found = glance(&document, Situation::of(&mail.envelope));
        Ok(strongest(found).map(|sentence| sentence.text))
    }
}

#[cfg(test)]
#[path = "glance_tests.rs"]
mod tests;
