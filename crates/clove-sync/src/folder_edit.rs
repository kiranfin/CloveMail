//! Making, renaming, removing and emptying folders, at once on the server. Removing one never
//! deletes mails: they go to the trash first. Only the trash can be emptied.

use std::rc::Rc;

use clove_core::mail::{Account, FolderId, FolderRole};
use clove_store::{Folder, MailStore};

use crate::{
    ConnectError, Proof, Session, SyncError, SyncState, empty::empty, push::Targets, sweep,
    worker::Surroundings,
};

/// What is done with a folder. Names are written as the server takes them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderEdit {
    /// Make one of this name.
    Create(String),
    /// Give one another name.
    Rename(FolderId, String),
    /// Remove one, its mails going to the trash.
    Delete(FolderId),
    /// Delete every mail of the trash for good.
    Empty(FolderId),
}

/// Moves every mail of `folder` to the trash, then removes the folder.
async fn delete(
    session: &mut Session,
    store: &mut MailStore,
    account: &Account,
    folder: &Folder,
) -> Result<(), SyncError> {
    session.open(&folder.name, true).await?;
    let mails = session.all_uids().await?;
    if !mails.is_empty() {
        let chosen = store.chosen_folder(account.id, FolderRole::Trash)?;
        let trash = Targets::default()
            .name(session, chosen, FolderRole::Trash)
            .await?;
        for uid in mails {
            session.move_mail(uid, &trash).await?;
        }
        // Only an empty folder goes.
        if !session.all_uids().await?.is_empty() {
            return Err(ConnectError::Refused.into());
        }
    }
    // A server may not remove the folder that is open.
    session.open("INBOX", false).await?;
    Ok(session.delete_folder(&folder.name).await?)
}

async fn apply(
    session: &mut Session,
    store: &mut MailStore,
    account: &Account,
    edit: FolderEdit,
) -> Result<(), SyncError> {
    let known = |store: &MailStore, id| store.folder_by_id(account.id, id);
    match edit {
        FolderEdit::Create(name) => session.create(&name).await?,
        FolderEdit::Rename(id, name) => {
            let folder = known(store, id)?.ok_or(SyncError::Gone)?;
            session.rename(&folder.name, &name).await?;
            store.rename_folder(account.id, id, &name)?;
        }
        FolderEdit::Delete(id) => {
            let folder = known(store, id)?.ok_or(SyncError::Gone)?;
            // One with a use is never removed, whatever was asked.
            if folder.role.is_some() {
                return Err(ConnectError::Refused.into());
            }
            delete(session, store, account, &folder).await?;
        }
        FolderEdit::Empty(id) => {
            let folder = known(store, id)?.ok_or(SyncError::Gone)?;
            empty(session, store, account.id, &folder).await?;
        }
    }
    Ok(())
}

/// Does `edit` on a connection of its own and takes over the folders as they are then.
pub(crate) async fn run(
    surroundings: Rc<Surroundings>,
    account: Account,
    proof: Proof,
    edit: FolderEdit,
) -> Result<(), SyncError> {
    let mut store = MailStore::open(surroundings.database())?;
    let mut session = surroundings.session(&account, &proof).await?;
    let done = apply(&mut session, &mut store, &account, edit).await;
    // Also after a failure: part of it may have happened.
    sweep::take_list(&mut session, &mut store, account.id).await?;
    surroundings.report(account.id, SyncState::FoldersChanged);
    if let Err(error) = session.logout().await {
        tracing::info!(%error, "no goodbye from the server");
    }
    done
}

#[cfg(test)]
mod tests;
