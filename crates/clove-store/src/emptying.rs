//! When the trash of an address is emptied by itself. Every doubt switches it off, since what
//! it deletes is gone for good.

use clove_core::mail::{AccountId, EmptyEvery, EveryUnit, FolderId, FolderRole};
use rusqlite::{OptionalExtension as _, params};

use crate::{MailStore, Result, rows::role_number};

/// What is set for one address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Emptying {
    /// How often.
    pub every: EmptyEvery,
    /// Whether it happens at all.
    pub enabled: bool,
    /// When it was last emptied or switched on, in seconds since 1970.
    pub since: i64,
    /// It switched itself off because another folder became the trash.
    pub stopped: bool,
}

const fn unit_number(unit: EveryUnit) -> u8 {
    match unit {
        EveryUnit::Days => 0,
        EveryUnit::Weeks => 1,
    }
}

impl MailStore {
    /// The folder that is the trash of an address now.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn trash(&self, account: AccountId) -> Result<Option<FolderId>> {
        let found = self.db.query_row(
            "SELECT id FROM folders WHERE account = ?1 AND role = ?2 AND selectable",
            params![account.0, role_number(FolderRole::Trash)],
            |row| row.get(0).map(FolderId),
        );
        Ok(found.optional()?)
    }

    /// Switches it off where the folder it was switched on for is not the trash any more.
    fn settle_emptying(&self, account: AccountId) -> Result<()> {
        self.db.execute(
            "UPDATE trash_emptying SET enabled = 0, stopped = 1
             WHERE account = ?1 AND enabled AND folder IS NOT ?2",
            params![account.0, self.trash(account)?.map(|folder| folder.0)],
        )?;
        Ok(())
    }

    /// What is set for an address: off and every 30 days until the user says otherwise.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn emptying(&self, account: AccountId) -> Result<Emptying> {
        self.settle_emptying(account)?;
        let found = self.db.query_row(
            "SELECT count, unit, enabled, since, stopped FROM trash_emptying WHERE account = ?1",
            [account.0],
            |row| {
                let unit = if row.get::<_, u8>(1)? == 0 {
                    EveryUnit::Days
                } else {
                    EveryUnit::Weeks
                };
                Ok(Emptying {
                    every: EmptyEvery::new(row.get(0)?, unit).unwrap_or_default(),
                    enabled: row.get(2)?,
                    since: row.get(3)?,
                    stopped: row.get::<_, u8>(4)? > 0,
                })
            },
        );
        Ok(found.optional()?.unwrap_or_default())
    }

    /// Saves what the user chose at `now`. The clock starts anew, so that no change deletes
    /// anything at that moment. Without a trash it stays off.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn set_emptying(
        &mut self,
        account: AccountId,
        every: EmptyEvery,
        enabled: bool,
        now: i64,
    ) -> Result<()> {
        let folder = self.trash(account)?;
        self.db.execute(
            "INSERT OR REPLACE INTO trash_emptying (account, count, unit, enabled, since, folder)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                account.0,
                every.count(),
                unit_number(every.unit()),
                enabled && folder.is_some(),
                now,
                folder.map(|folder| folder.0),
            ],
        )?;
        Ok(())
    }

    /// The trash to empty at `now`, if its time has come.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn due_trash(&self, account: AccountId, now: i64) -> Result<Option<FolderId>> {
        let set = self.emptying(account)?;
        if !set.enabled || set.every.next(set.since) > now {
            return Ok(None);
        }
        self.trash(account)
    }

    /// Notes that the whole trash was emptied at `now`.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn note_emptied(&mut self, account: AccountId, now: i64) -> Result<()> {
        self.db.execute(
            "UPDATE trash_emptying SET since = ?2 WHERE account = ?1",
            params![account.0, now],
        )?;
        Ok(())
    }

    /// Whether it switched itself off and the user has not been told, which counts as done
    /// with this call.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn tell_emptying_stopped(&mut self, account: AccountId) -> Result<bool> {
        self.settle_emptying(account)?;
        let told = self.db.execute(
            "UPDATE trash_emptying SET stopped = 2 WHERE account = ?1 AND stopped = 1",
            [account.0],
        )?;
        Ok(told > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ListedFolder,
        testing::{Scratch, inbox},
    };

    const DAY: i64 = 24 * 60 * 60;

    fn listed(name: &str, role: Option<FolderRole>) -> ListedFolder {
        ListedFolder {
            name: name.to_owned(),
            role,
            delimiter: None,
            selectable: true,
        }
    }

    fn with_trash(store: &mut MailStore) -> AccountId {
        let (account, _) = inbox(store);
        let there = [
            listed("Trash", Some(FolderRole::Trash)),
            listed("Weg", None),
        ];
        store.set_folders(account, &there).unwrap();
        account
    }

    #[test]
    fn it_is_off_at_first_and_due_one_interval_after_being_switched_on() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let account = with_trash(&mut store);
        assert_eq!(store.emptying(account).unwrap(), Emptying::default());
        assert_eq!(store.due_trash(account, i64::MAX).unwrap(), None);
        let every = EmptyEvery::new(2, EveryUnit::Days).unwrap();

        store.set_emptying(account, every, true, 1000).unwrap();

        let trash = store.trash(account).unwrap();
        assert_eq!(store.due_trash(account, 1000).unwrap(), None);
        assert_eq!(store.due_trash(account, 999 + 2 * DAY).unwrap(), None);
        assert_eq!(store.due_trash(account, 1000 + 2 * DAY).unwrap(), trash);
        store.note_emptied(account, 1000 + 2 * DAY).unwrap();
        assert_eq!(store.due_trash(account, 1000 + 3 * DAY).unwrap(), None);
    }

    #[test]
    fn another_trash_switches_it_off_and_says_so_once() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let account = with_trash(&mut store);
        let every = EmptyEvery::default();
        store.set_emptying(account, every, true, 0).unwrap();
        assert!(!store.tell_emptying_stopped(account).unwrap());
        let other = store.folders(account).unwrap()[2].id;

        let trash = Some(FolderRole::Trash);
        store.choose_role(account, other, trash).unwrap();

        assert_eq!(store.due_trash(account, i64::MAX).unwrap(), None);
        assert!(store.tell_emptying_stopped(account).unwrap());
        assert!(!store.tell_emptying_stopped(account).unwrap());
        let set = store.emptying(account).unwrap();
        assert!(set.stopped && !set.enabled);
        store.set_emptying(account, every, true, 0).unwrap();
        assert!(!store.emptying(account).unwrap().stopped);
    }

    #[test]
    fn without_a_trash_it_cannot_be_switched_on() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (account, _) = inbox(&mut store);

        store
            .set_emptying(account, EmptyEvery::default(), true, 0)
            .unwrap();

        assert!(!store.emptying(account).unwrap().enabled);
    }
}
