//! What is fetched when the user asks for it, on a connection of its own: the content of a
//! mail that was not loaded with the others, and the files of a mail.

use std::rc::Rc;

use clove_core::mail::{Account, FolderRole, MessageKey};
use clove_store::MailStore;
use secrecy::SecretString;
use tokio::{sync::oneshot, task::spawn_local};

use crate::{
    ConnectError, SyncError, read,
    worker::{Surroundings, Watched},
};

/// The whole mail `key` as the server has it. `None` if it is gone, here or there.
async fn fetch(
    surroundings: &Surroundings,
    account: &Account,
    password: &SecretString,
    key: MessageKey,
) -> Result<Option<Vec<u8>>, SyncError> {
    let mut store = MailStore::open(surroundings.database())?;
    let Some(mail) = store.message(key)? else {
        return Ok(None);
    };
    let folder = store.folder(account.id, FolderRole::Inbox, "INBOX")?;
    if mail.folder != folder.id {
        return Ok(None);
    }
    let mut session = surroundings.session(account, password).await?;
    // With another numbering the number would name another mail.
    let raw = if session.open("INBOX", false).await? == folder.uidvalidity {
        session.whole(mail.uid).await?
    } else {
        None
    };
    if let Err(error) = session.logout().await {
        tracing::info!(%error, "no goodbye from the server");
    }
    Ok(raw)
}

/// Saves the content of the mail `key`, unless it is there already with all an answer needs. A mail that is gone stays
/// without content.
pub(crate) async fn content(
    surroundings: Rc<Surroundings>,
    account: Account,
    password: SecretString,
    key: MessageKey,
) -> Result<(), SyncError> {
    let mut store = MailStore::open(surroundings.database())?;
    if store.body(key)?.is_some_and(|body| body.headers.is_some()) {
        return Ok(());
    }
    if let Some(raw) = fetch(&surroundings, &account, &password, key).await? {
        let content = read::content(&raw);
        store.save_body(key, &content.body, &content.attachments, &content.preview)?;
    }
    Ok(())
}

/// The file in `part` of the mail `key`.
pub(crate) async fn file(
    surroundings: Rc<Surroundings>,
    account: Account,
    password: SecretString,
    (key, part): (MessageKey, u32),
) -> Result<Vec<u8>, SyncError> {
    let raw = fetch(&surroundings, &account, &password, key).await?;
    raw.and_then(|raw| read::file(&raw, part))
        .ok_or(SyncError::Gone)
}

/// Runs `job` for a watched account beside the watching and sends its answer.
pub(crate) fn beside<T, F>(
    watched: Option<&Watched>,
    done: oneshot::Sender<Result<T, SyncError>>,
    job: impl FnOnce(Account, SecretString) -> F,
) where
    T: 'static,
    F: Future<Output = Result<T, SyncError>> + 'static,
{
    let refused = match watched {
        None => SyncError::NoPassword,
        // Only a rejected login ends the watching, and it must not be tried again.
        Some(watched) if watched.task.is_finished() => ConnectError::Rejected.into(),
        Some(watched) => {
            let id = watched.account.id;
            let job = job(watched.account.clone(), watched.password.clone());
            spawn_local(async move {
                let answer = job.await;
                if let Err(error) = &answer {
                    tracing::warn!(account = id.0, %error, "a mail was not loaded");
                }
                // Nobody waits any more once the window is closed.
                let _ = done.send(answer);
            });
            return;
        }
    };
    let _ = done.send(Err(refused));
}
