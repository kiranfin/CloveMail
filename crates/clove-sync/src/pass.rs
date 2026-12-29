//! One look at the inbox of an account, which leaves the local one like the server's.

use std::collections::BTreeSet;

use clove_core::mail::{AccountId, FolderId, FolderRole};
use clove_store::{MailStore, NewMessage};

use crate::{Session, SyncError, read};

/// Headers asked for at once. Each batch shows as soon as it is there.
const BATCH: usize = 200;
/// Contents are loaded right away for mails of the last 90 days.
const RECENT: i64 = 90 * 24 * 60 * 60;

/// How far a long step is: mails done and in all.
pub(crate) type Progress<'a> = &'a mut (dyn FnMut(usize, usize) + 'a);

/// Takes over new mails, flags and deletions, then loads the contents still missing. `now` is
/// in seconds since 1970. Returns how many mails the inbox has.
pub(crate) async fn pass(
    session: &mut Session,
    store: &mut MailStore,
    account: AccountId,
    now: i64,
    progress: Progress<'_>,
) -> Result<usize, SyncError> {
    let folder = store.folder(account, FolderRole::Inbox, "INBOX")?.id;
    let mark = session.examine_inbox().await?;
    store.set_uidvalidity(folder, mark)?;

    let there: BTreeSet<u32> = session.all_uids().await?.into_iter().collect();
    let here: BTreeSet<u32> = store.uids(folder)?.into_iter().collect();
    let gone: Vec<u32> = here.difference(&there).copied().collect();
    store.remove_messages(folder, &gone)?;
    if here.intersection(&there).next().is_some() {
        take_flags(session, store, folder).await?;
    }
    let unknown = there.iter().rev().filter(|uid| !here.contains(uid));
    let new: Vec<u32> = unknown.copied().collect();
    take_headers(session, store, folder, &new, progress).await?;
    take_contents(session, store, folder, now - RECENT, progress).await?;
    Ok(there.len())
}

async fn take_flags(
    session: &mut Session,
    store: &mut MailStore,
    folder: FolderId,
) -> Result<(), SyncError> {
    let mails = session.all_flags().await?;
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
