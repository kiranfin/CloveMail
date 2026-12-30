//! Asking a server for the mails with some words, for what this PC does not have: the texts
//! of older mails. What the server finds is matched with the mails that are known here.

use std::{
    fmt::Write as _,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use clove_core::{
    mail::{Account, MessageKey},
    search::{Field, SearchQuery, Term, folder_matches},
};
use clove_store::{Folder, MailStore};

use crate::{ConnectError, Proof, Session, SyncError, change::quoted, worker::Surroundings};

/// The words as the command takes them, cut before each one that is not plain ASCII: such a
/// word is sent on its own once the server agrees.
fn command(terms: &[Term]) -> Result<Vec<String>, ConnectError> {
    let ascii = terms.iter().all(|term| term.text.is_ascii());
    let charset = if ascii { "" } else { " CHARSET UTF-8" };
    let mut parts = vec![format!("UID SEARCH{charset} UNDELETED")];
    let mut add = |key: &str, text: &str| -> Result<(), ConnectError> {
        let last = parts.len() - 1;
        parts[last].push(' ');
        parts[last].push_str(key);
        parts[last].push(' ');
        if text.is_ascii() {
            parts[last].push_str(&quoted(text)?);
        } else if text.contains(['\r', '\n', '\0']) {
            return Err(ConnectError::Refused);
        } else {
            let _ = write!(parts[last], "{{{}}}", text.len());
            parts.push(text.to_owned());
        }
        Ok(())
    };
    for term in terms {
        match term.field {
            Field::Anywhere => add("TEXT", &term.text)?,
            Field::Sender => add("FROM", &term.text)?,
            Field::Subject => add("SUBJECT", &term.text)?,
            // Either of the two lines of recipients.
            Field::Recipients => {
                add("OR TO", &term.text)?;
                add("CC", &term.text)?;
            }
        }
    }
    Ok(parts)
}

/// The mails of one folder the server finds.
async fn in_folder(
    session: &mut Session,
    store: &MailStore,
    folder: &Folder,
    parts: &[String],
) -> Result<Vec<MessageKey>, SyncError> {
    // With another numbering the numbers would name other mails.
    if session.open(&folder.name, false).await?.uidvalidity != folder.uidvalidity {
        return Ok(Vec::new());
    }
    let uids = session.found(parts).await?;
    Ok(store.keys_of(folder.id, &uids)?)
}

/// Searches every folder of an account that the query does not leave out.
pub(crate) async fn run(
    surroundings: Rc<Surroundings>,
    account: Account,
    proof: Proof,
    (query, stop): (SearchQuery, Arc<AtomicBool>),
) -> Result<Vec<MessageKey>, SyncError> {
    let mut found = Vec::new();
    if query.terms.is_empty() {
        return Ok(found);
    }
    let parts = command(&query.terms)?;
    let store = MailStore::open(surroundings.database())?;
    let wanted = |folder: &Folder| {
        let named = query.folder.as_deref().is_none_or(|typed| {
            folder_matches(
                typed,
                &folder.name,
                folder.delimiter.as_deref(),
                folder.role,
            )
        });
        folder.selectable && named
    };
    let folders: Vec<Folder> = store.folders(account.id)?;
    let mut session = surroundings.session(&account, &proof).await?;
    for folder in folders.iter().filter(|folder| wanted(folder)) {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        match in_folder(&mut session, &store, folder, &parts).await {
            Ok(keys) => found.extend(keys),
            // A folder the server will not search must not stop the others.
            Err(SyncError::Connect(ConnectError::Refused)) => {
                tracing::warn!(account = account.id.0, "a folder was not searched");
            }
            Err(error) => return Err(error),
        }
    }
    if let Err(error) = session.logout().await {
        tracing::info!(%error, "no goodbye from the server");
    }
    Ok(found)
}

#[cfg(test)]
mod tests;
