//! What the app does with the spam filter: the user's word on a mail, moving what is surely
//! spam, and learning from mails that are there already.

use clove_core::{
    mail::{AccountId, Action, FolderId, FolderRole, MessageKey},
    spam::{Tally, Verdict},
};
use rusqlite::{OptionalExtension as _, params};

use crate::{Applied, MailStore, Result, rows::role_number};

/// Mails nothing was learned from yet, out of spam folders or answered ones elsewhere.
const UNLEARNED: &str = "
SELECT messages.id, folders.role IS ?1 FROM messages
JOIN folders ON folders.id = messages.folder
WHERE (folders.role IS ?1 OR (messages.answered AND folders.role IS NOT ?2))
  AND NOT EXISTS (SELECT 1 FROM spam_learned AS done
      WHERE done.account = folders.account
        AND (done.message = messages.id
            OR (done.message_id = messages.message_id AND done.received = messages.received)))";

impl MailStore {
    /// The user says a mail is spam, or is not. It is learned, the mark follows, and the mail
    /// goes to the spam folder or from there back to the inbox, where there is such a folder.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn say_spam(&mut self, key: MessageKey, spam: bool) -> Result<Applied> {
        self.learn(key, spam)?;
        self.db.execute(
            "UPDATE messages SET spam_score = ?2 WHERE id = ?1",
            params![key.0, f64::from(u8::from(spam))],
        )?;
        let role = if spam {
            FolderRole::Spam
        } else {
            FolderRole::Inbox
        };
        // Only a mail in the spam folder has somewhere to come back from.
        if !spam && self.role_of_mail(key)? != Some(role_number(FolderRole::Spam)) {
            return Ok(Applied::Unchanged);
        }
        match self.folder_beside(key, role)? {
            Some(folder) => self.apply(key, Action::MoveTo(folder)),
            None => Ok(Applied::Unchanged),
        }
    }

    /// Takes the user's word on a mail back, so that the filter thinks what it thought before.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn unsay_spam(&mut self, key: MessageKey) -> Result<()> {
        self.unlearn(key)?;
        self.judge(key)?;
        Ok(())
    }

    /// Moves a mail that just arrived, if it is surely spam and its address wants that.
    /// Returns whether it left.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn file_spam(&mut self, key: MessageKey) -> Result<bool> {
        let sure = self.spam_score(key)?.map(Verdict::of) == Some(Verdict::Move);
        let Some(mail) = self.message(key)?.filter(|_| sure) else {
            return Ok(false);
        };
        if !self.moves_spam(mail.account)? {
            return Ok(false);
        }
        let Some(folder) = self.folder_beside(key, FolderRole::Spam)? else {
            return Ok(false);
        };
        let applied = self.apply(key, Action::MoveTo(folder))?;
        Ok(matches!(applied, Applied::Moved { .. }))
    }

    /// Whether an address has sure spam moved as it arrives.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn moves_spam(&self, account: AccountId) -> Result<bool> {
        let found = self.db.query_row(
            "SELECT move_spam FROM accounts WHERE id = ?1",
            [account.0],
            |row| row.get(0),
        );
        Ok(found.optional()?.unwrap_or_default())
    }

    /// Switches that on or off.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn set_moves_spam(&mut self, account: AccountId, moves: bool) -> Result<()> {
        self.db.execute(
            "UPDATE accounts SET move_spam = ?2 WHERE id = ?1",
            params![account.0, moves],
        )?;
        Ok(())
    }

    /// Learns once from what is there: every mail of a spam folder is spam, every answered
    /// one elsewhere is not. What the user said before stays. Returns how many were learned.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn learn_existing(&mut self) -> Result<Tally> {
        let found: Vec<(MessageKey, bool)> = {
            let mut query = self.db.prepare(UNLEARNED)?;
            let roles = [FolderRole::Spam, FolderRole::Trash].map(role_number);
            let found = query.query_map(roles, |row| Ok((MessageKey(row.get(0)?), row.get(1)?)))?;
            found.collect::<rusqlite::Result<_>>()?
        };
        let before = self.learned()?;
        for (key, spam) in found {
            self.learn(key, spam)?;
        }
        let after = self.learned()?;
        Ok(Tally {
            spam: after.spam.saturating_sub(before.spam),
            good: after.good.saturating_sub(before.good),
        })
    }

    fn role_of_mail(&self, key: MessageKey) -> Result<Option<u8>> {
        let found = self.db.query_row(
            "SELECT role FROM folders
             WHERE id = (SELECT folder FROM messages WHERE id = ?1)",
            [key.0],
            |row| row.get(0),
        );
        Ok(found.optional()?.flatten())
    }

    /// The folder with this use in the address of a mail.
    fn folder_beside(&self, key: MessageKey, role: FolderRole) -> Result<Option<FolderId>> {
        let found = self.db.query_row(
            "SELECT id FROM folders WHERE selectable AND role = ?2 AND account =
                 (SELECT account FROM folders
                  WHERE id = (SELECT folder FROM messages WHERE id = ?1))",
            params![key.0, role_number(role)],
            |row| row.get(0).map(FolderId),
        );
        Ok(found.optional()?)
    }
}

#[cfg(test)]
#[path = "spam_use_tests.rs"]
mod tests;
