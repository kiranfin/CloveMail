//! Leaves the folders on the server right after a mail went out: exactly one copy in the
//! sent folder and no draft of it. It also looks there for mails that may have arrived, and
//! uploads drafts. One task does all of it, one after the other, so that nothing is put
//! there twice.

use std::{collections::HashSet, rc::Rc, time::Duration};

use clove_core::{
    compose::{DraftId, Event, State},
    mail::{Account, AccountId, FolderRole, SendWay},
};
use clove_store::{MailStore, OutboxMail, Unsettled};
use tokio::time::{self, Instant};

use super::{
    message::with_blind_copies,
    senders::Senders,
    upload::{remove_copy, upload_draft},
};
use crate::{ConnectError, Proof, Session, Surroundings, SyncError, SyncState, push::Targets};

/// How often the sent folder is looked at while the provider may still file a mail.
const LOOKS: u32 = 5;
/// How much longer a provider is waited for that was seen to file mails itself.
const KNOWN_TO_FILE: u32 = 3;

/// Runs as long as the sync thread does.
pub(crate) async fn file(around: Rc<Surroundings>, senders: Rc<Senders>) {
    // Mails whose copy a server would not take. They are tried again after the next start.
    let mut given_up = HashSet::new();
    loop {
        while let Some((draft, done)) = senders.next_upload() {
            let answer = upload_draft(&around, &senders, draft).await;
            if let Err(error) = &answer {
                tracing::warn!(draft = draft.0, %error, "a draft was not uploaded");
            }
            // Nobody waits any more once the window is closed.
            let _ = done.send(answer);
        }
        if let Err(error) = remove_discarded(&around, &senders).await {
            tracing::warn!(%error, "the discarded drafts cannot be read");
        }
        if let Err(error) = file_due(&around, &senders, &mut given_up).await {
            tracing::warn!(%error, "the outbox cannot be read");
        }
        senders.folder_news(around.pace.poll).await;
    }
}

/// Removes the server copies of drafts that are not wanted any more. What the server cannot
/// be reached for stays noted.
pub(super) async fn remove_discarded(
    around: &Surroundings,
    senders: &Senders,
) -> Result<(), SyncError> {
    for discarded in MailStore::open(around.database())?.discarded_drafts()? {
        if senders.locked(discarded.account).is_some() {
            continue;
        }
        let Some((account, proof)) = senders.of(discarded.account) else {
            continue;
        };
        let chosen = MailStore::open(around.database())?
            .chosen_folder(discarded.account, FolderRole::Drafts)?;
        let removed = async {
            let mut session = around.session(&account, &proof).await?;
            remove_copy(&mut session, discarded.copy, chosen).await?;
            if let Err(error) = session.logout().await {
                tracing::info!(%error, "no goodbye from the server");
            }
            Ok::<_, ConnectError>(())
        };
        match removed.await {
            Ok(()) => {}
            // A server that will not delete it is not asked forever.
            Err(ConnectError::Refused) => {
                tracing::warn!(
                    account = account.id.0,
                    "a discarded draft stays on the server"
                );
            }
            Err(error) => {
                tracing::warn!(account = account.id.0, %error, "a draft was not removed");
                senders.lock_after(account.id, error);
                continue;
            }
        }
        let mut store = MailStore::open(around.database())?;
        store.forget_listed(discarded.account, discarded.copy)?;
        store.forget_discarded(discarded.id)?;
    }
    Ok(())
}

/// Looks at the sent folder for every mail that needs it.
pub(super) async fn file_due(
    around: &Surroundings,
    senders: &Senders,
    given_up: &mut HashSet<DraftId>,
) -> Result<(), SyncError> {
    for mail in MailStore::open(around.database())?.unsettled_mails()? {
        if given_up.contains(&mail.draft) || senders.locked(mail.account).is_some() {
            continue;
        }
        let Some((account, proof)) = senders.of(mail.account) else {
            continue;
        };
        let Err(error) = settle(around, senders, mail, &account, &proof).await else {
            continue;
        };
        tracing::warn!(account = mail.account.0, %error, "the sent folder was not looked at");
        match error {
            SyncError::Connect(ConnectError::Refused) => drop(given_up.insert(mail.draft)),
            // It is tried again in a while, and no lock: making room is all it takes.
            SyncError::Connect(ConnectError::Full) => {
                around.report(mail.account, SyncState::Full);
            }
            SyncError::Connect(error) => senders.lock_after(mail.account, error),
            _ => {}
        }
    }
    Ok(())
}

/// Looks for one mail in the sent folder and does what follows from that.
async fn settle(
    around: &Surroundings,
    senders: &Senders,
    mail: Unsettled,
    account: &Account,
    proof: &Proof,
) -> Result<(), SyncError> {
    let mut store = MailStore::open(around.database())?;
    let id = mail.draft;
    let Some(out) = store.outbox_mail(id)? else {
        return Ok(());
    };
    // Graph files what it sends itself, so no copy is waited for or uploaded.
    let by_graph = store.send_way(account.id)? == SendWay::Graph;
    let mut session = around.session(account, proof).await?;
    if by_graph && mail.state == State::Sent {
        remove_draft(&mut session, &mut store, account.id, id).await?;
        return finish(session, &mut store, id).await;
    }
    let chosen = store.chosen_folder(account.id, FolderRole::Sent)?;
    let sent = Targets::default()
        .name(&mut session, chosen, FolderRole::Sent)
        .await?;
    let longer = match store.files_sent(account.id)? {
        Some(true) => KNOWN_TO_FILE,
        _ => 1,
    };
    let patience = around.pace.filed * longer;
    let found = appears(&mut session, &sent, &out.message_id, patience).await?;
    if mail.state == State::Unknown && found {
        store.move_mail(id, Event::FoundSent, jiff::Timestamp::now().as_second())?;
        // Now it counts as sent and is filed like one.
        senders.file();
        return Ok(());
    }
    if mail.state == State::Sent {
        store.set_files_sent(account.id, found)?;
        if !found {
            upload_copy(&mut session, &store, &sent, id, &out).await?;
        }
        remove_draft(&mut session, &mut store, account.id, id).await?;
    }
    finish(session, &mut store, id).await
}

/// Nothing is left to do about this mail.
async fn finish(session: Session, store: &mut MailStore, id: DraftId) -> Result<(), SyncError> {
    store.settle(id)?;
    if let Err(error) = session.logout().await {
        tracing::info!(%error, "no goodbye from the server");
    }
    Ok(())
}

/// The copy the provider did not file, with its blind copies.
async fn upload_copy(
    session: &mut Session,
    store: &MailStore,
    sent: &str,
    id: DraftId,
    out: &OutboxMail,
) -> Result<(), SyncError> {
    let Some(draft) = store.draft(id)? else {
        return Ok(());
    };
    let copy = with_blind_copies(&draft, &out.bytes).map_err(|_| SyncError::Unwritable)?;
    Ok(session.upload(sent, "(\\Seen)", &copy).await?)
}

async fn remove_draft(
    session: &mut Session,
    store: &mut MailStore,
    account: AccountId,
    id: DraftId,
) -> Result<(), SyncError> {
    if let Some(old) = store.server_draft(id)? {
        let chosen = store.chosen_folder(account, FolderRole::Drafts)?;
        remove_copy(session, old, chosen).await?;
        store.forget_listed(account, old)?;
        store.set_server_draft(id, None)?;
    }
    Ok(())
}

/// Whether the mail shows up in `folder` within `patience`.
async fn appears(
    session: &mut Session,
    folder: &str,
    message_id: &str,
    patience: Duration,
) -> Result<bool, ConnectError> {
    let end = Instant::now() + patience;
    loop {
        // Opened anew each time, or some servers keep showing what was there before.
        session.open(folder, false).await?;
        if !session.find(message_id).await?.is_empty() {
            return Ok(true);
        }
        if Instant::now() >= end {
            return Ok(false);
        }
        time::sleep(patience / LOOKS).await;
    }
}

#[cfg(test)]
mod tests;
