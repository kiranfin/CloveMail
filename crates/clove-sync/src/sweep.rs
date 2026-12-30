//! The look through every folder that is not watched: the list of them, then the contents of
//! those that changed.

use std::{
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};

use clove_core::mail::{Account, AccountId, FolderRole, ServerFolder, folder_roles};
use clove_store::{Folder, ListedFolder, MailStore};
use tokio::time;

use crate::{
    ConnectError, Proof, Session, SyncError,
    pass::{RECENT, look},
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
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = since.map_or(0, |age| i64::try_from(age.as_secs()).unwrap_or(i64::MAX));
    sweep(&mut session, &mut store, account.id, now).await?;
    if let Err(error) = session.logout().await {
        tracing::info!(%error, "no goodbye from the server");
    }
    Ok(())
}

/// Takes over the list of folders and reads those that changed. The inbox, the sent mails and
/// the drafts are left to the watching, which looks at them far more often.
pub(crate) async fn sweep(
    session: &mut Session,
    store: &mut MailStore,
    account: AccountId,
    now: i64,
) -> Result<(), SyncError> {
    let there = session.folders().await?;
    store.set_folders(account, &listed(there))?;
    for folder in store.folders(account)? {
        let watched = matches!(
            folder.role,
            Some(FolderRole::Inbox | FolderRole::Sent | FolderRole::Drafts)
        );
        if watched || !folder.selectable {
            continue;
        }
        match visit(session, store, &folder, now).await {
            Ok(()) => {}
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

/// Reads one folder, if the server says it is not as it was.
async fn visit(
    session: &mut Session,
    store: &mut MailStore,
    folder: &Folder,
    now: i64,
) -> Result<(), SyncError> {
    let status = session.status(&folder.name).await?;
    let waiting = !store.pending_actions(folder.id)?.is_empty();
    if !waiting && store.folder_status(folder.id)? == Some(status) {
        return Ok(());
    }
    look(session, store, folder, now - RECENT, &mut |_, _| {}).await?;
    // As it was before the look, so that what changed meanwhile is read the next time.
    Ok(store.set_folder_status(folder.id, status)?)
}

#[cfg(test)]
mod tests;
