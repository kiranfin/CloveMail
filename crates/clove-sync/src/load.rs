//! The content of one mail, fetched when it is opened.

use std::rc::Rc;

use clove_core::mail::{Account, FolderRole, MessageKey};
use clove_store::MailStore;
use secrecy::SecretString;
use tokio::{sync::oneshot, task::spawn_local};

use crate::{
    ConnectError, SyncError, read,
    worker::{Surroundings, Watched},
};

/// Saves the content of the mail `key` of `account`, unless it is there already. A mail that
/// is gone, here or on the server, stays without content.
pub(crate) async fn load(
    surroundings: &Surroundings,
    account: &Account,
    password: &SecretString,
    key: MessageKey,
) -> Result<(), SyncError> {
    let mut store = MailStore::open(surroundings.database())?;
    let Some(mail) = store.message(key)? else {
        return Ok(());
    };
    let folder = store.folder(account.id, FolderRole::Inbox, "INBOX")?;
    if mail.folder != folder.id || store.body(key)?.is_some() {
        return Ok(());
    }
    let mut session = surroundings.session(account, password).await?;
    // With another numbering the number would name another mail.
    if session.examine_inbox().await? == folder.uidvalidity
        && let Some(raw) = session.whole(mail.uid).await?
    {
        let content = read::content(&raw);
        store.save_body(key, &content.body, &content.attachments, &content.preview)?;
    }
    if let Err(error) = session.logout().await {
        tracing::info!(%error, "no goodbye from the server");
    }
    Ok(())
}

/// Loads one mail beside the watching, on a connection of its own.
pub(crate) fn fetch_one(
    surroundings: &Rc<Surroundings>,
    watched: Option<&Watched>,
    key: MessageKey,
    done: oneshot::Sender<Result<(), SyncError>>,
) {
    let refused = match watched {
        None => SyncError::NoPassword,
        // Only a rejected login ends the watching, and it must not be tried again.
        Some(watched) if watched.task.is_finished() => ConnectError::Rejected.into(),
        Some(watched) => {
            let surroundings = Rc::clone(surroundings);
            let (account, password) = (watched.account.clone(), watched.password.clone());
            spawn_local(async move {
                let loaded = load(&surroundings, &account, &password, key).await;
                if let Err(error) = loaded {
                    tracing::warn!(account = account.id.0, %error, "a mail was not loaded");
                }
                // Nobody waits any more once the window is closed.
                let _ = done.send(loaded);
            });
            return;
        }
    };
    let _ = done.send(Err(refused));
}
