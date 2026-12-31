//! The look through every folder that is not watched: the list of them, then the contents of
//! those that changed. At the end, a trash or a mail in it whose time has come is
//! deleted for good.

use std::{
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};

use clove_core::mail::{Account, AccountId, FolderId, FolderRole, ServerFolder, folder_roles};
use clove_store::{Folder, ListedFolder, MailStore};
use tokio::time;

use crate::{
    ConnectError, Proof, Session, SyncError, SyncState,
    empty::clear_due,
    pass::{RECENT, look},
    push::Turned,
    worker::Surroundings,
};

/// Looks through the folders of an account now and then, until only the user can help.
pub(crate) async fn keep_sweeping(surroundings: Rc<Surroundings>, account: Account, proof: Proof) {
    loop {
        if let Err(error) = once(&surroundings, &account, &proof).await {
            tracing::warn!(account = account.id.0, %error, "the folders were not looked through");
            if matches!(error, SyncError::Connect(why) if why.needs_user()) {
                return;
            }
        }
        time::sleep(surroundings.pace.sweep).await;
    }
}

/// One round on a connection of its own.
async fn once(
    surroundings: &Surroundings,
    account: &Account,
    proof: &Proof,
) -> Result<(), SyncError> {
    let mut store = MailStore::open(surroundings.database())?;
    let mut session = surroundings.session(account, proof).await?;
    take_list(&mut session, &mut store, account.id).await?;
    // The names show before the contents of all of them are there.
    surroundings.report(account.id, SyncState::FoldersChanged);
    visit_all(&mut session, &mut store, account.id, now()).await?;
    // Told of also after a failure: part of it may have happened.
    let emptied = clear_due(&mut session, &mut store, account.id, now()).await;
    surroundings.report(account.id, SyncState::FoldersChanged);
    emptied?;
    if let Err(error) = session.logout().await {
        tracing::info!(%error, "no goodbye from the server");
    }
    Ok(())
}

/// Seconds since 1970.
pub(crate) fn now() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |age| i64::try_from(age.as_secs()).unwrap_or(i64::MAX))
}

/// Takes over the server's list of folders.
pub(crate) async fn take_list(
    session: &mut Session,
    store: &mut MailStore,
    account: AccountId,
) -> Result<(), SyncError> {
    let there = session.folders().await?;
    Ok(store.set_folders(account, &listed(there))?)
}

/// Looks at one folder that was opened, on a connection of its own.
pub(crate) async fn check(
    surroundings: Rc<Surroundings>,
    account: Account,
    proof: Proof,
    folder: FolderId,
) -> Result<(), SyncError> {
    let mut store = MailStore::open(surroundings.database())?;
    // One that is gone meanwhile has nothing to look at.
    let Some(folder) = store.folder_by_id(account.id, folder)? else {
        return Ok(());
    };
    let mut session = surroundings.session(&account, &proof).await?;
    let turned = visit(&mut session, &mut store, &folder, now()).await?;
    surroundings.report(account.id, SyncState::FoldersChanged);
    if let Some(state) = turned.state() {
        surroundings.report(account.id, state);
    }
    if let Err(error) = session.logout().await {
        tracing::info!(%error, "no goodbye from the server");
    }
    Ok(())
}

/// Takes over the list of folders and reads those that changed. The inbox, the sent mails and
/// the drafts are left to the watching, which looks at them far more often.
#[cfg(test)]
pub(crate) async fn sweep(
    session: &mut Session,
    store: &mut MailStore,
    account: AccountId,
    now: i64,
) -> Result<(), SyncError> {
    take_list(session, store, account).await?;
    visit_all(session, store, account, now).await?;
    clear_due(session, store, account, now).await
}

async fn visit_all(
    session: &mut Session,
    store: &mut MailStore,
    account: AccountId,
    now: i64,
) -> Result<(), SyncError> {
    for folder in store.folders(account)? {
        let watched = matches!(
            folder.role,
            Some(FolderRole::Inbox | FolderRole::Sent | FolderRole::Drafts)
        );
        if watched || !folder.selectable {
            continue;
        }
        match visit(session, store, &folder, now).await {
            Ok(_) => {}
            // A folder the server will not open must not stop the others.
            Err(SyncError::Connect(ConnectError::Refused)) => {
                tracing::warn!(account = account.0, "a folder was not looked at");
            }
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

/// The folders of the server that are kept, each with what it is for.
fn listed(there: Vec<ServerFolder>) -> Vec<ListedFolder> {
    let roles = folder_roles(&there);
    let kept = there.into_iter().zip(roles);
    let kept = kept.filter(|(folder, _)| !folder.repeats_others());
    kept.map(|(folder, role)| ListedFolder {
        // The inbox is stored under the one spelling every server takes.
        name: if role == Some(FolderRole::Inbox) {
            "INBOX".to_owned()
        } else {
            folder.name
        },
        role,
        delimiter: folder.delimiter,
        selectable: folder.selectable,
    })
    .collect()
}

/// Reads one folder, if the server says it is not as it was. Returns what of the user's
/// changes the server would not take.
async fn visit(
    session: &mut Session,
    store: &mut MailStore,
    folder: &Folder,
    now: i64,
) -> Result<Turned, SyncError> {
    let status = session.status(&folder.name).await?;
    let waiting = !store.pending_actions(folder.id)?.is_empty();
    if !waiting && store.folder_status(folder.id)? == Some(status) {
        return Ok(Turned::default());
    }
    let found = look(session, store, folder, now - RECENT, &mut |_, _| {}).await?;
    // As it was before the look, so that what changed meanwhile is read the next time.
    store.set_folder_status(folder.id, status)?;
    Ok(found.turned)
}

#[cfg(test)]
mod tests;
