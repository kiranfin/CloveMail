//! What the tasks for outgoing mails share: the accounts they may use, how to wake them and
//! the drafts that wait for their upload.

use std::{
    cell::RefCell,
    collections::{HashMap, HashSet, VecDeque},
    time::Duration,
};

use clove_core::{
    compose::DraftId,
    mail::{Account, AccountId},
};
use secrecy::SecretString;
use tokio::{
    sync::{Notify, oneshot},
    time,
};

use super::DraftUpload;
use crate::SyncError;

/// Where the answer about an upload goes.
pub(super) type Answer = oneshot::Sender<Result<DraftUpload, SyncError>>;

/// What the tasks know about the accounts, and how to wake them.
#[derive(Default)]
pub(crate) struct Senders {
    accounts: RefCell<HashMap<AccountId, (Account, SecretString)>>,
    /// Accounts whose login for the folders was rejected. Trying again could lock them.
    locked: RefCell<HashSet<AccountId>>,
    uploads: RefCell<VecDeque<(DraftId, Answer)>>,
    outbox: Notify,
    folders: Notify,
}

impl Senders {
    /// Mails of this account can be sent from now on.
    pub(crate) fn know(&self, account: Account, password: SecretString) {
        let id = account.id;
        self.accounts.borrow_mut().insert(id, (account, password));
        self.locked.borrow_mut().remove(&id);
        self.wake();
        self.file();
    }

    pub(crate) fn forget(&self, account: AccountId) {
        self.accounts.borrow_mut().remove(&account);
    }

    /// Something was put into the outbox.
    pub(crate) fn wake(&self) {
        self.outbox.notify_one();
    }

    /// A sent or drafts folder may have to be looked at.
    pub(crate) fn file(&self) {
        self.folders.notify_one();
    }

    pub(crate) fn upload(&self, draft: DraftId, done: Answer) {
        self.uploads.borrow_mut().push_back((draft, done));
        self.file();
    }

    pub(super) fn next_upload(&self) -> Option<(DraftId, Answer)> {
        self.uploads.borrow_mut().pop_front()
    }

    pub(super) fn of(&self, account: AccountId) -> Option<(Account, SecretString)> {
        self.accounts.borrow().get(&account).cloned()
    }

    pub(super) fn lock(&self, account: AccountId) {
        self.locked.borrow_mut().insert(account);
    }

    pub(super) fn is_locked(&self, account: AccountId) -> bool {
        self.locked.borrow().contains(&account)
    }

    /// Sleeps until the outbox is worth another look, at most this long.
    pub(super) async fn outbox_news(&self, at_most: Option<Duration>) {
        match at_most {
            // Woken or not, the outbox is looked at again.
            Some(wait) => drop(time::timeout(wait, self.outbox.notified()).await),
            None => self.outbox.notified().await,
        }
    }

    /// Sleeps until there is something to do in a folder, at most this long.
    pub(super) async fn folder_news(&self, at_most: Duration) {
        // Running out of time is how what failed is tried again.
        let _ = time::timeout(at_most, self.folders.notified()).await;
    }
}
