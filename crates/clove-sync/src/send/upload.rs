//! The copy of a draft on the server. The new one is uploaded before the old one is removed,
//! so that there is never none, and one that was changed elsewhere is left alone.

use std::time::SystemTime;

use clove_core::{
    compose::{Draft, DraftId, State},
    mail::FolderRole,
};
use clove_store::{Folder, MailStore, ServerDraft};

use super::{Outgoing, OutgoingFile, message::draft_copy, new_message_id, senders::Senders};
use crate::{ConnectError, Session, Surroundings, SyncError, push::Targets};

/// How an upload went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DraftUpload {
    /// The server has the draft as it is here.
    Saved,
    /// The copy uploaded before was changed or removed elsewhere. Whatever is there now was
    /// left as it is, beside this one.
    KeptBoth,
}

/// Removes the copy `old` from the drafts folder. `false` if it is not there any more.
pub(super) async fn remove_copy(
    session: &mut Session,
    old: ServerDraft,
    chosen: Option<Folder>,
) -> Result<bool, ConnectError> {
    let drafts = Targets::default()
        .name(session, chosen, FolderRole::Drafts)
        .await?;
    // With another numbering the number would name another mail.
    let same = session.open(&drafts, true).await?.uidvalidity == old.uidvalidity;
    if !same || !session.all_uids().await?.contains(&old.uid) {
        return Ok(false);
    }
    session.delete(old.uid).await?;
    Ok(true)
}

/// The files of a draft as they go into its mail.
fn attached(store: &MailStore, draft: &Draft) -> Result<Vec<OutgoingFile>, SyncError> {
    let files = draft.files.iter().map(|file| {
        Ok(OutgoingFile {
            name: file.name.clone(),
            media_type: file.media_type.clone(),
            data: store.file_content(file)?,
        })
    });
    files.collect()
}

/// A draft as a mail, with a new id to find it by.
fn written(store: &MailStore, draft: &Draft) -> Result<(String, Vec<u8>), SyncError> {
    let sender_name = store.send_settings(draft.account)?.sender_name;
    let unwritable = |_| SyncError::Unwritable;
    let message_id = new_message_id(&draft.from).map_err(unwritable)?;
    let files = attached(store, draft)?;
    let bytes = draft_copy(&Outgoing {
        draft,
        sender_name: &sender_name,
        files: &files,
        message_id: &message_id,
        date: SystemTime::now(),
    });
    Ok((message_id, bytes.map_err(unwritable)?))
}

/// Uploads a draft and says where it is now.
async fn put(
    session: &mut Session,
    message_id: &str,
    bytes: &[u8],
    chosen: Option<Folder>,
) -> Result<ServerDraft, ConnectError> {
    let drafts = Targets::default()
        .name(session, chosen, FolderRole::Drafts)
        .await?;
    session.upload(&drafts, "(\\Seen \\Draft)", bytes).await?;
    let uidvalidity = session.open(&drafts, false).await?.uidvalidity;
    let found = session.find(message_id).await?.into_iter().max();
    let uid = found.ok_or(ConnectError::Refused)?;
    Ok(ServerDraft { uid, uidvalidity })
}

/// Puts the saved draft `id` into the drafts folder.
pub(super) async fn upload_draft(
    around: &Surroundings,
    senders: &Senders,
    id: DraftId,
) -> Result<DraftUpload, SyncError> {
    let mut store = MailStore::open(around.database())?;
    // One that is on its way out is not a draft any more.
    let leaving = store.outbox_mail(id)?;
    let leaving = leaving.is_some_and(|mail| mail.state != State::Draft);
    let draft = store.draft(id)?.filter(|_| !leaving);
    let draft = draft.ok_or(SyncError::Gone)?;
    if let Some(error) = senders.locked(draft.account) {
        return Err(error.into());
    }
    let (account, proof) = senders.of(draft.account).ok_or(SyncError::NoPassword)?;
    let (message_id, bytes) = written(&store, &draft)?;
    let session = around.session(&account, &proof).await;
    if let Err(error) = &session {
        senders.lock_after(draft.account, *error);
    }
    let mut session = session?;
    let chosen = store.chosen_folder(draft.account, FolderRole::Drafts)?;
    let new = put(&mut session, &message_id, &bytes, chosen.clone()).await?;
    let old = store.server_draft(id)?;
    // Thrown away or moved to another account meanwhile: the new copy is noted for removal.
    if !store.keep_server_draft(id, draft.account, new)? {
        senders.file();
        return Err(SyncError::Gone);
    }
    let mut outcome = DraftUpload::Saved;
    if let Some(old) = old {
        if !remove_copy(&mut session, old, chosen).await? {
            outcome = DraftUpload::KeptBoth;
        }
        store.forget_listed(draft.account, old)?;
    }
    if let Err(error) = session.logout().await {
        tracing::info!(%error, "no goodbye from the server");
    }
    Ok(outcome)
}
