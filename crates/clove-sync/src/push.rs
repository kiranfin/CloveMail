//! Takes what the user did to the server, the oldest first. What cannot be sent stays for
//! the next time; what the server refuses is dropped, and the look that follows shows the
//! mail as the server has it.

use std::collections::HashMap;

use clove_core::mail::{Action, FolderId, FolderRole, folder_for, new_folder_name};
use clove_store::{MailStore, PendingAction};

use crate::{ConnectError, Session, SyncError};

/// The names of the folders that mails move to, looked up once.
#[derive(Default)]
pub(crate) struct Targets(HashMap<FolderRole, String>);

impl Targets {
    /// The folder for `role`, made if the account has none.
    pub(crate) async fn name(
        &mut self,
        session: &mut Session,
        role: FolderRole,
    ) -> Result<String, ConnectError> {
        if let Some(known) = self.0.get(&role) {
            return Ok(known.clone());
        }
        let folders = session.folders().await?;
        let name = if let Some(found) = folder_for(role, &folders) {
            found.to_owned()
        } else {
            let new = new_folder_name(role, &folders);
            session.create(&new).await?;
            new
        };
        self.0.insert(role, name.clone());
        Ok(name)
    }
}

async fn send(
    session: &mut Session,
    targets: &mut Targets,
    pending: PendingAction,
) -> Result<(), ConnectError> {
    match pending.action {
        Action::SetSeen(seen) => session.set_seen(pending.uid, seen).await,
        Action::Archive => {
            let folder = targets.name(session, FolderRole::Archive).await?;
            session.move_mail(pending.uid, &folder).await
        }
        Action::Trash => {
            let folder = targets.name(session, FolderRole::Trash).await?;
            session.move_mail(pending.uid, &folder).await
        }
    }
}

/// Sends what waits for the inbox, which has to be open for writing. Returns how many the
/// server refused.
pub(crate) async fn push(
    session: &mut Session,
    store: &mut MailStore,
    folder: FolderId,
) -> Result<usize, SyncError> {
    let mut targets = Targets::default();
    let mut refused = 0;
    for pending in store.pending_actions(folder)? {
        match send(session, &mut targets, pending).await {
            Ok(()) => {}
            Err(ConnectError::Refused) => refused += 1,
            Err(error) => return Err(error.into()),
        }
        store.finish_action(pending.id)?;
    }
    Ok(refused)
}
