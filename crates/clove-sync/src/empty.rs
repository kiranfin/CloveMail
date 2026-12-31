//! Emptying a trash on the server: the one place where mails are deleted for good on purpose,
//! all of them or those whose deadline from a rule has passed. Only a folder that is the
//! trash is ever touched, and only what it holds when asked.

use clove_core::mail::{AccountId, FolderId, FolderRole};
use clove_store::{Folder, MailStore};

use crate::{ConnectError, Session, SyncError, push::push, sweep::now};

/// Mails deleted with one command. What is done stays done if the connection is lost.
const BATCH: usize = if cfg!(test) { 2 } else { 500 };

/// Deletes every mail of the trash, after sending what the user did there.
pub(crate) async fn empty(
    session: &mut Session,
    store: &mut MailStore,
    account: AccountId,
    folder: &Folder,
) -> Result<(), SyncError> {
    open_trash(session, store, folder).await?;
    let there = session.all_uids().await?;
    for batch in there.chunks(BATCH) {
        let batch = still_here(store, folder.id, batch)?;
        if batch.is_empty() {
            continue;
        }
        session.delete_for_good(&batch).await?;
        store.remove_messages(folder.id, &batch)?;
    }
    session.expunge_marked().await?;
    Ok(store.note_emptied(account, now())?)
}

/// Opens a trash that something is to be deleted from, after sending what waits for it: a
/// mail that was just taken out has to leave first. If the server keeps it, nothing is
/// deleted.
async fn open_trash(
    session: &mut Session,
    store: &mut MailStore,
    folder: &Folder,
) -> Result<(), SyncError> {
    if folder.role != Some(FolderRole::Trash) {
        return Err(ConnectError::Refused.into());
    }
    let opened = session.open(&folder.name, true).await?;
    store.set_uidvalidity(folder.id, opened.uidvalidity)?;
    if push(session, store, folder).await?.refused > 0 {
        return Err(ConnectError::Refused.into());
    }
    Ok(())
}

/// Those of `batch` that the user has not taken out while the others were deleted.
fn still_here(store: &MailStore, folder: FolderId, batch: &[u32]) -> Result<Vec<u32>, SyncError> {
    let waiting = store.pending_actions(folder)?;
    let leaving = |uid| waiting.iter().any(|a| a.uid == uid && a.action.moves());
    Ok(batch.iter().copied().filter(|&uid| !leaving(uid)).collect())
}

/// Deletes the mails of the trash whose deadline has passed. A server that cannot expunge
/// single mails only gets them marked.
async fn delete_expired(
    session: &mut Session,
    store: &mut MailStore,
    account: AccountId,
    now: i64,
) -> Result<(), SyncError> {
    store.settle_deadlines(account, now)?;
    if store.expired(account, now)?.is_empty() {
        return Ok(());
    }
    let Some(id) = store.trash(account)? else {
        return Ok(());
    };
    let Some(folder) = store.folder_by_id(account, id)? else {
        return Ok(());
    };
    open_trash(session, store, &folder).await?;
    // Asked again: sending what waited may have changed what is there.
    for batch in store.expired(account, now)?.chunks(BATCH) {
        let batch = still_here(store, folder.id, batch)?;
        if batch.is_empty() {
            continue;
        }
        session.delete_for_good(&batch).await?;
        store.remove_expired(folder.id, &batch)?;
    }
    Ok(())
}

/// Deletes what is due by now: first a whole trash, then single mails.
pub(crate) async fn clear_due(
    session: &mut Session,
    store: &mut MailStore,
    account: AccountId,
    now: i64,
) -> Result<(), SyncError> {
    empty_due(session, store, account, now).await?;
    delete_expired(session, store, account, now).await
}

/// Empties the trash of an address whose time has come.
async fn empty_due(
    session: &mut Session,
    store: &mut MailStore,
    account: AccountId,
    now: i64,
) -> Result<(), SyncError> {
    let Some(id) = store.due_trash(account, now)? else {
        return Ok(());
    };
    match store.folder_by_id(account, id)? {
        Some(folder) => empty(session, store, account, &folder).await,
        None => Ok(()),
    }
}

#[cfg(test)]
mod deadline_tests;
#[cfg(test)]
mod tests;
