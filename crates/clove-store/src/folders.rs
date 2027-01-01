//! The folders of an account, as the server lists them.

use std::collections::HashSet;

use clove_core::mail::{AccountId, FolderId, FolderRole};
use rusqlite::{Connection, OptionalExtension as _, Row, params};

use crate::{
    MailStore, Result,
    folder_uses::keep_chosen,
    rows::{role_number, role_of},
};

/// A folder as the store knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folder {
    /// Which one.
    pub id: FolderId,
    /// What it is for, `None` for one of the user's own.
    pub role: Option<FolderRole>,
    /// The name as the server writes it.
    pub name: String,
    /// What separates the levels of the name.
    pub delimiter: Option<String>,
    /// Whether it can hold mails.
    pub selectable: bool,
    /// The server's mark of its numbering; zero before the first sync.
    pub uidvalidity: u32,
    /// Left out of the side panel, on this PC only.
    pub hidden: bool,
    /// Where it stands among the favorites, `None` if it is none.
    pub favorite: Option<u32>,
    /// Where the user put it among those beside it, `None` to go by name.
    pub place: Option<u32>,
}

/// A folder as a look at the server's list found it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedFolder {
    /// The name as the server writes it.
    pub name: String,
    /// What it is for.
    pub role: Option<FolderRole>,
    /// What separates the levels of the name.
    pub delimiter: Option<String>,
    /// Whether it can hold mails.
    pub selectable: bool,
}

pub(crate) const SELECT: &str = "SELECT id, role, name, delimiter, selectable, uidvalidity, hidden, favorite, place FROM folders";

pub(crate) fn folder(row: &Row) -> rusqlite::Result<Folder> {
    let role: Option<u8> = row.get(1)?;
    Ok(Folder {
        id: FolderId(row.get(0)?),
        role: role.and_then(role_of),
        name: row.get(2)?,
        delimiter: row.get(3)?,
        selectable: row.get(4)?,
        uidvalidity: row.get(5)?,
        hidden: row.get(6)?,
        favorite: row.get(7)?,
        place: row.get(8)?,
    })
}

/// Saves one listed folder. Whoever had its use before has to have lost it.
fn put(db: &Connection, account: AccountId, listed: &ListedFolder) -> Result<()> {
    db.prepare_cached(
        "INSERT INTO folders (account, role, name, delimiter, selectable)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT (account, name) DO UPDATE SET
             role = excluded.role, delimiter = excluded.delimiter,
             selectable = excluded.selectable",
    )?
    .execute(params![
        account.0,
        listed.role.map(role_number),
        listed.name,
        listed.delimiter,
        listed.selectable,
    ])?;
    Ok(())
}

impl MailStore {
    /// The folder of an account with this role, made or renamed as needed.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn folder(&mut self, account: AccountId, role: FolderRole, name: &str) -> Result<Folder> {
        let number = role_number(role);
        let change = self.db.transaction()?;
        // A renamed folder keeps its entry, unless the new name has one already.
        change.execute(
            "UPDATE folders SET name = ?3 WHERE account = ?1 AND role = ?2 AND NOT EXISTS
                 (SELECT 1 FROM folders WHERE account = ?1 AND name = ?3)",
            params![account.0, number, name],
        )?;
        change.execute(
            "UPDATE folders SET role = NULL WHERE account = ?1 AND role = ?2 AND name != ?3",
            params![account.0, number, name],
        )?;
        change.execute(
            "INSERT INTO folders (account, role, name) VALUES (?1, ?2, ?3)
             ON CONFLICT (account, name) DO UPDATE SET role = excluded.role",
            params![account.0, number, name],
        )?;
        let sql = format!("{SELECT} WHERE account = ?1 AND name = ?2");
        let found = change.query_row(&sql, params![account.0, name], folder)?;
        change.commit()?;
        Ok(found)
    }

    /// Takes over the server's list of folders. One that is not on it any more goes with its
    /// mails. An empty list is not believed, since every server has at least the inbox.
    ///
    /// # Errors
    ///
    /// If the database fails. Nothing is changed then.
    pub fn set_folders(&mut self, account: AccountId, listed: &[ListedFolder]) -> Result<()> {
        if listed.is_empty() {
            return Ok(());
        }
        let change = self.db.transaction()?;
        let inbox = role_number(FolderRole::Inbox);
        // Uses can move between folders, so all are taken back first.
        change.execute(
            "UPDATE folders SET role = NULL WHERE account = ?1 AND role != ?2",
            params![account.0, inbox],
        )?;
        for folder in listed {
            put(&change, account, folder)?;
        }
        keep_chosen(&change, account)?;
        let kept: HashSet<&str> = listed.iter().map(|folder| folder.name.as_str()).collect();
        let sql = format!("{SELECT} WHERE account = ?1");
        let known = change
            .prepare(&sql)?
            .query_map([account.0], folder)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        for gone in known {
            if gone.role != Some(FolderRole::Inbox) && !kept.contains(gone.name.as_str()) {
                change.execute("DELETE FROM folders WHERE id = ?1", [gone.id.0])?;
            }
        }
        change.commit()?;
        Ok(())
    }

    /// Every folder of an account, by name.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn folders(&self, account: AccountId) -> Result<Vec<Folder>> {
        let sql = format!("{SELECT} WHERE account = ?1 ORDER BY name");
        let mut query = self.db.prepare(&sql)?;
        let found = query.query_map([account.0], folder)?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    /// One folder of an account, if it is still there.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn folder_by_id(&self, account: AccountId, id: FolderId) -> Result<Option<Folder>> {
        let sql = format!("{SELECT} WHERE account = ?1 AND id = ?2");
        let found = self.db.query_row(&sql, [account.0, id.0], folder);
        Ok(found.optional()?)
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
            "UPDATE folders SET uidvalidity = ?2, modseq = 0, total = NULL, rules_after = NULL
             WHERE id = ?1 AND uidvalidity != ?2",
            params![folder.0, uidvalidity],
        )?;
        if changed > 0 {
            // Those on their way here have no number that could be wrong.
            change.execute(
                "DELETE FROM messages WHERE folder = ?1 AND uid > 0",
                [folder.0],
            )?;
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

        assert_eq!(store.inbox(i64::MAX).unwrap().len(), 0);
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

    fn listed(name: &str, role: Option<FolderRole>) -> ListedFolder {
        ListedFolder {
            name: name.to_owned(),
            role,
            delimiter: Some("/".to_owned()),
            selectable: true,
        }
    }

    #[test]
    fn the_list_of_the_server_makes_moves_and_removes_folders() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, inbox_id) = inbox(&mut store);
        let first = [
            listed("INBOX", Some(FolderRole::Inbox)),
            listed("A", Some(FolderRole::Trash)),
            listed("B", None),
        ];
        store.set_folders(account, &first).unwrap();
        let b = store.folders(account).unwrap()[1].id;
        save(&mut store, b, &envelope(1, "Zebra"));

        let then = [
            listed("INBOX", Some(FolderRole::Inbox)),
            listed("B", Some(FolderRole::Trash)),
        ];
        store.set_folders(account, &then).unwrap();
        store.set_folders(account, &[]).unwrap();

        let found = store.folders(account).unwrap();
        let found: Vec<_> = found.iter().map(|f| (f.id, f.role)).collect();
        let trash = Some(FolderRole::Trash);
        assert_eq!(found, [(b, trash), (inbox_id, Some(FolderRole::Inbox))]);
        assert_eq!(store.uids(b).unwrap(), [1], "its mails stay with it");
    }

    #[test]
    fn a_chosen_use_wins_over_the_list_of_the_server() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, _) = inbox(&mut store);
        let there = [
            listed("INBOX", Some(FolderRole::Inbox)),
            listed("Trash", Some(FolderRole::Trash)),
            listed("Weg", None),
        ];
        store.set_folders(account, &there).unwrap();
        let weg = store.folders(account).unwrap()[2].id;
        let trash = Some(FolderRole::Trash);

        store.choose_role(account, weg, trash).unwrap();
        store.set_folders(account, &there).unwrap();

        let found = store.chosen_folder(account, FolderRole::Trash).unwrap();
        assert_eq!(found.map(|f| (f.id, f.role)), Some((weg, trash)));
        store.choose_role(account, weg, None).unwrap();
        store.set_folders(account, &there).unwrap();
        let weg = store.folder_by_id(account, weg).unwrap().unwrap();
        assert_eq!(weg.role, None);
    }

    #[test]
    fn a_renamed_folder_takes_the_ones_below_along() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, _) = inbox(&mut store);
        let there = [listed("A", None), listed("A/B", None), listed("AB", None)];
        store.set_folders(account, &there).unwrap();
        let a = store.folders(account).unwrap()[0].id;

        store.rename_folder(account, a, "Ü").unwrap();

        let names: Vec<_> = store.folders(account).unwrap();
        let names: Vec<_> = names.into_iter().map(|f| f.name).collect();
        assert_eq!(names, ["AB", "INBOX", "Ü", "Ü/B"]);
    }

    #[test]
    fn a_use_moves_to_a_folder_that_is_known_already() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, _) = inbox(&mut store);
        store
            .set_folders(account, &[listed("Gesendet", None)])
            .unwrap();
        let old = store.folder(account, FolderRole::Sent, "Sent").unwrap();

        let new = store.folder(account, FolderRole::Sent, "Gesendet").unwrap();

        assert_ne!(new.id, old.id);
        let old = store.folder_by_id(account, old.id).unwrap().unwrap();
        assert_eq!(old.role, None);
    }
}
