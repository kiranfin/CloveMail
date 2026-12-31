//! One look at the folders of an account, which leaves the local ones like the server's.

use std::collections::BTreeSet;

use clove_core::mail::{AccountId, FolderId, FolderRole, folder_for};
use clove_store::{Folder, MailStore, NewMessage};

use crate::{
    ConnectError, Session, SyncError,
    arrival::arrive,
    push::{Turned, push},
    read,
};

/// Headers asked for at once. Each batch shows as soon as it is there.
const BATCH: usize = 200;
/// Contents are loaded right away for mails of the last 90 days.
pub(crate) const RECENT: i64 = 90 * 24 * 60 * 60;

/// How far a long step is: mails done and in all.
pub(crate) type Progress<'a> = &'a mut (dyn FnMut(usize, usize) + 'a);

/// What a look found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Look {
    /// How many mails the folder has.
    pub(crate) mails: usize,
    /// The changes of the user the server would not take.
    pub(crate) turned: Turned,
}

/// Looks at the inbox. `now` is in seconds since 1970.
pub(crate) async fn pass(
    session: &mut Session,
    store: &mut MailStore,
    account: AccountId,
    now: i64,
    progress: Progress<'_>,
) -> Result<Look, SyncError> {
    let inbox = store.folder(account, FolderRole::Inbox, "INBOX")?;
    let found = look(session, store, &inbox, now - RECENT, progress).await?;
    let arrived = arrive(session, store, account, &inbox, now).await?;
    let mut turned = found.turned;
    turned.add(arrived.turned);
    Ok(Look {
        mails: found.mails - arrived.moved,
        turned,
    })
}

/// Looks at the sent mails and the drafts, where the server has folders for them. Returns
/// what of the user's changes it would not take there.
pub(crate) async fn others(
    session: &mut Session,
    store: &mut MailStore,
    account: AccountId,
    now: i64,
) -> Result<Turned, SyncError> {
    let there = session.folders().await?;
    let mut turned = Turned::default();
    // Drafts are few, and every one of them may be opened.
    for (role, since) in [
        (FolderRole::Sent, now - RECENT),
        (FolderRole::Drafts, i64::MIN),
    ] {
        let folder = match store.chosen_folder(account, role)? {
            Some(chosen) => chosen,
            None => match folder_for(role, &there) {
                Some(name) => store.folder(account, role, name)?,
                None => continue,
            },
        };
        match look(session, store, &folder, since, &mut |_, _| {}).await {
            Ok(found) => turned.add(found.turned),
            // A folder the server will not open must not stop the inbox.
            Err(SyncError::Connect(ConnectError::Refused)) => {
                tracing::warn!(account = account.0, ?role, "a folder was not looked at");
            }
            Err(error) => return Err(error),
        }
    }
    Ok(turned)
}

/// Sends what the user did, takes over new mails, flags and deletions, then loads the
/// contents still missing of mails received since `since`.
pub(crate) async fn look(
    session: &mut Session,
    store: &mut MailStore,
    folder: &Folder,
    since: i64,
    progress: Progress<'_>,
) -> Result<Look, SyncError> {
    let changing = !store.pending_actions(folder.id)?.is_empty();
    let opened = session.open(&folder.name, changing).await?;
    store.set_uidvalidity(folder.id, opened.uidvalidity)?;
    let turned = push(session, store, folder).await?;
    let folder = folder.id;

    // Both before the server is asked, so that a move that lands meanwhile is not taken
    // for a mail that is gone.
    let moved_here = store.unnumbered(folder)?;
    let here: BTreeSet<u32> = store.uids(folder)?.into_iter().collect();
    let there: BTreeSet<u32> = session.all_uids().await?.into_iter().collect();
    let gone: Vec<u32> = here.difference(&there).copied().collect();
    store.remove_messages(folder, &gone)?;
    if here.intersection(&there).next().is_some() {
        // A change the server did not take is only seen by asking for every mail again.
        let since = if changing { 0 } else { store.modseq(folder)? };
        take_flags(session, store, folder, since, opened.modseq).await?;
    }
    let unknown = there.iter().rev().filter(|uid| !here.contains(uid));
    let new: Vec<u32> = unknown.copied().collect();
    take_headers(session, store, folder, &new, progress).await?;
    store.drop_unnumbered(&moved_here)?;
    store.set_modseq(folder, opened.modseq)?;
    take_contents(session, store, folder, since, progress).await?;
    Ok(Look {
        mails: there.len(),
        turned,
    })
}

/// Takes over the flags: those that changed after `since` up to `now`, or all of them where
/// one of the two is not known.
async fn take_flags(
    session: &mut Session,
    store: &mut MailStore,
    folder: FolderId,
    since: u64,
    now: u64,
) -> Result<(), SyncError> {
    let mails = if since == 0 || now == 0 {
        session.all_flags().await?
    } else if since == now {
        return Ok(());
    } else {
        session.changed_flags(since).await?
    };
    let flags: Vec<_> = mails.iter().map(|mail| (mail.uid, mail.flags)).collect();
    Ok(store.set_flags(folder, &flags)?)
}

/// Saves the new mails, the newest first.
async fn take_headers(
    session: &mut Session,
    store: &mut MailStore,
    folder: FolderId,
    new: &[u32],
    progress: Progress<'_>,
) -> Result<(), SyncError> {
    let mut done = 0;
    for batch in new.chunks(BATCH) {
        progress(done, new.len());
        let mails = session.headers(batch).await?;
        let mails: Vec<_> = mails
            .into_iter()
            .map(|mail| NewMessage {
                uid: mail.uid,
                envelope: read::envelope(&mail.data, mail.received, mail.size),
                flags: mail.flags,
                preview: String::new(),
            })
            .collect();
        store.save_messages(folder, &mails)?;
        done += batch.len();
    }
    Ok(())
}

async fn take_contents(
    session: &mut Session,
    store: &mut MailStore,
    folder: FolderId,
    since: i64,
    progress: Progress<'_>,
) -> Result<(), SyncError> {
    let missing = store.without_body(folder, since)?;
    for (done, &(key, uid)) in missing.iter().enumerate() {
        progress(done, missing.len());
        // One that is gone meanwhile is forgotten by the next look.
        let Some(raw) = session.whole(uid).await? else {
            continue;
        };
        let content = read::content(&raw);
        store.save_body(key, &content.body, &content.attachments, &content.preview)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
