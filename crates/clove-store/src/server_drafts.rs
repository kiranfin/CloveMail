//! Drafts that are in a drafts folder and nowhere else here: written on another device, or
//! changed there.

use std::fmt;

use clove_core::mail::{AccountId, FolderId, FolderRole, Mailbox, MessageKey};
use rusqlite::params;

use crate::{
    Folder, MailStore, Result, ServerDraft,
    rows::{role_number, split},
};

/// A draft of the server.
#[derive(Clone, PartialEq, Eq)]
pub struct ListedDraft {
    /// Which mail.
    pub key: MessageKey,
    /// Of which address.
    pub account: AccountId,
    /// Where the server has it.
    pub copy: ServerDraft,
    /// Who it is for.
    pub to: Vec<Mailbox>,
    /// The subject, empty if there is none.
    pub subject: String,
    /// When the server received it, in seconds since 1970.
    pub changed: i64,
}

impl fmt::Debug for ListedDraft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ListedDraft")
            .field("key", &self.key)
            .field("account", &self.account)
            .finish_non_exhaustive()
    }
}

impl MailStore {
    /// The drafts of all drafts folders that are no copy of a draft written here, the newest
    /// first.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn server_drafts(&self) -> Result<Vec<ListedDraft>> {
        let mut query = self.db.prepare(
            "SELECT messages.id, folders.account, messages.uid, folders.uidvalidity,
                    recipients, subject, received
             FROM messages JOIN folders ON folders.id = messages.folder
             WHERE folders.role = ?1
               AND NOT EXISTS (SELECT 1 FROM drafts WHERE drafts.account = folders.account
                   AND server_uid = messages.uid AND server_uidvalidity = folders.uidvalidity)
               AND NOT EXISTS (SELECT 1 FROM discarded_drafts AS gone
                   WHERE gone.account = folders.account AND gone.uid = messages.uid
                   AND gone.uidvalidity = folders.uidvalidity)
             ORDER BY received DESC, messages.id DESC",
        )?;
        let found = query.query_map([role_number(FolderRole::Drafts)], |row| {
            Ok(ListedDraft {
                key: MessageKey(row.get(0)?),
                account: AccountId(row.get(1)?),
                copy: ServerDraft {
                    uid: row.get(2)?,
                    uidvalidity: row.get(3)?,
                },
                to: split(&row.get::<_, String>(4)?),
                subject: row.get(5)?,
                changed: row.get(6)?,
            })
        })?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    /// Forgets what is listed of a copy that was removed from the server, so that it does
    /// not show as a draft of its own until the folder is looked at again.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn forget_listed(&mut self, account: AccountId, copy: ServerDraft) -> Result<()> {
        self.db.execute(
            "DELETE FROM messages WHERE uid = ?3 AND folder IN
                 (SELECT id FROM folders WHERE account = ?1 AND uidvalidity = ?4 AND role = ?2)",
            params![
                account.0,
                role_number(FolderRole::Drafts),
                copy.uid,
                copy.uidvalidity
            ],
        )?;
        Ok(())
    }

    /// The folder `id` of an account, `None` if it has no such folder.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn folder_by_id(&self, account: AccountId, id: FolderId) -> Result<Option<Folder>> {
        let mut query = self
            .db
            .prepare("SELECT name, uidvalidity FROM folders WHERE account = ?1 AND id = ?2")?;
        let mut found = query.query_map([account.0, id.0], |row| {
            Ok(Folder {
                id,
                name: row.get(0)?,
                uidvalidity: row.get(1)?,
            })
        })?;
        Ok(found.next().transpose()?)
    }
}

#[cfg(test)]
mod tests {
    use clove_core::compose::Draft;

    use super::*;
    use crate::testing::{Scratch, envelope, inbox, save};

    #[test]
    fn a_copy_of_a_local_draft_is_not_listed_again() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, _) = inbox(&mut store);
        let folder = store.folder(account, FolderRole::Drafts, "Drafts").unwrap();
        store.set_uidvalidity(folder.id, 7).unwrap();
        save(&mut store, folder.id, &envelope(1, "Mine"));
        save(&mut store, folder.id, &envelope(2, "Elsewhere"));
        let draft = Draft::new(account, "jo@example.org".to_owned());
        let id = store.save_draft(None, &draft, 1).unwrap().unwrap();
        let mine = ServerDraft {
            uid: 1,
            uidvalidity: 7,
        };
        store.set_server_draft(id, Some(mine)).unwrap();

        let listed = store.server_drafts().unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].subject, "Elsewhere");

        store.forget_listed(account, listed[0].copy).unwrap();
        assert_eq!(store.server_drafts().unwrap(), []);
    }
}
