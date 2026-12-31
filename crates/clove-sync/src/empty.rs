//! Emptying a trash on the server: the one place where mails are deleted for good on purpose.
//! Only a folder that is the trash is ever emptied, and only of what it holds when asked.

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
    if folder.role != Some(FolderRole::Trash) {
        return Err(ConnectError::Refused.into());
    }
    let opened = session.open(&folder.name, true).await?;
    store.set_uidvalidity(folder.id, opened.uidvalidity)?;
    // A mail that was just taken out has to leave first. If the server keeps it, nothing is
    // deleted.
    if push(session, store, folder).await? > 0 {
        return Err(ConnectError::Refused.into());
    }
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

/// Those of `batch` that the user has not taken out while the others were deleted.
fn still_here(store: &MailStore, folder: FolderId, batch: &[u32]) -> Result<Vec<u32>, SyncError> {
    let waiting = store.pending_actions(folder)?;
    let leaving = |uid| waiting.iter().any(|a| a.uid == uid && a.action.moves());
    Ok(batch.iter().copied().filter(|&uid| !leaving(uid)).collect())
}

/// Empties the trash of an address whose time has come.
pub(crate) async fn empty_due(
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
mod tests;
