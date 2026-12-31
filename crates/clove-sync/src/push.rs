//! Takes what the user did to the server, the oldest first. What cannot be sent stays for
//! the next time; what the server refuses is dropped, and the look that follows shows the
//! mail as the server has it.

use std::collections::{BTreeSet, HashMap};

use clove_core::mail::{Action, FolderId, FolderRole, folder_for, new_folder_name};
use clove_store::{Folder, MailStore, PendingAction};

use crate::{ConnectError, Session, SyncError, SyncState};

/// The names of the folders that have a use, looked up once.
#[derive(Default)]
pub(crate) struct Targets(HashMap<FolderRole, String>);

impl Targets {
    /// The folder for `role` as the server has it: the one the user chose, else the one the
    /// server marks or names so, else one that is made now.
    pub(crate) async fn name(
        &mut self,
        session: &mut Session,
        chosen: Option<Folder>,
        role: FolderRole,
    ) -> Result<String, ConnectError> {
        if let Some(chosen) = chosen {
            return Ok(chosen.name);
        }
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

/// What the server would not take of the user's changes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Turned {
    /// How many it refused.
    pub(crate) refused: usize,
    /// Whether one of them had no room in the mailbox.
    pub(crate) full: bool,
}

impl Turned {
    pub(crate) fn add(&mut self, more: Self) {
        self.refused += more.refused;
        self.full |= more.full;
    }

    /// What is to be said about it, if anything. A full mailbox says why.
    pub(crate) fn state(self) -> Option<SyncState> {
        match self {
            Self { full: true, .. } => Some(SyncState::Full),
            Self { refused: 0, .. } => None,
            Self { refused, .. } => Some(SyncState::Refused(refused)),
        }
    }
}

/// What a push leaves to do.
#[derive(Default)]
struct Rest {
    turned: Turned,
    /// Folders where the user meanwhile did something with a mail that just arrived.
    follow: BTreeSet<i64>,
}

struct Push<'a> {
    session: &'a mut Session,
    store: &'a mut MailStore,
    targets: Targets,
    rest: Rest,
}

impl Push<'_> {
    /// Moves a mail, and returns its new number if that can be learned.
    async fn move_mail(
        &mut self,
        folder: &Folder,
        pending: &PendingAction,
    ) -> Result<Option<u32>, SyncError> {
        let account = self.store.folder_account(folder.id)?;
        let target = match (account, pending.target) {
            (Some(account), Some(target)) => self.store.folder_by_id(account, target)?,
            _ => None,
        };
        let name = match (&target, pending.action.role()) {
            (Some(target), _) => target.name.clone(),
            (None, Some(role)) => {
                let chosen = match account {
                    Some(account) => self.store.chosen_folder(account, role)?,
                    None => None,
                };
                self.targets.name(self.session, chosen, role).await?
            }
            // The folder it was to go to is gone.
            (None, None) => return Err(ConnectError::Refused.into()),
        };
        // Read before the mail is gone from here.
        let message_id = match pending.message {
            Some(key) => self.store.message(key)?.and_then(|m| m.envelope.message_id),
            None => None,
        };
        let new = self.session.move_mail(pending.uid, &name).await?;
        match (new, message_id, target) {
            (None, Some(id), Some(_)) => self.search(folder, &name, &id).await,
            (new, _, _) => Ok(new),
        }
    }

    /// Looks a moved mail up where it went, on a server that does not name the number.
    async fn search(
        &mut self,
        from: &Folder,
        name: &str,
        message_id: &str,
    ) -> Result<Option<u32>, SyncError> {
        self.session.open(name, false).await?;
        let found = self.session.find(message_id).await;
        self.session.open(&from.name, true).await?;
        // One that cannot be searched for is found by the next look.
        match found {
            Ok(uids) => Ok(uids.into_iter().max()),
            Err(ConnectError::Refused) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    /// Sends one action of the open folder.
    async fn send(&mut self, folder: &Folder, pending: PendingAction) -> Result<(), SyncError> {
        let sent = match pending.action {
            Action::SetSeen(seen) => self
                .session
                .set_seen(pending.uid, seen)
                .await
                .map(|()| None)
                .map_err(SyncError::from),
            Action::Star => self
                .session
                .star(pending.uid)
                .await
                .map(|()| None)
                .map_err(SyncError::from),
            _ => self.move_mail(folder, &pending).await,
        };
        match sent {
            Ok(uid) if pending.action.moves() => {
                let follow = self.store.finish_move(folder.id, &pending, uid)?;
                self.rest.follow.extend(follow.map(|f| f.0));
            }
            Ok(_) => self.store.finish_action(pending.id)?,
            Err(SyncError::Connect(why @ (ConnectError::Refused | ConnectError::Full))) => {
                self.rest.turned.add(Turned {
                    refused: 1,
                    full: why == ConnectError::Full,
                });
                if pending.action.moves() {
                    self.store.refuse_move(&pending)?;
                } else {
                    self.store.finish_action(pending.id)?;
                }
            }
            Err(error) => return Err(error),
        }
        Ok(())
    }

    async fn folder(&mut self, folder: &Folder) -> Result<(), SyncError> {
        for pending in self.store.pending_actions(folder.id)? {
            self.send(folder, pending).await?;
        }
        Ok(())
    }
}

/// Sends what waits for `folder`, which has to be open for writing and is open again after.
/// Returns what the server would not take.
pub(crate) async fn push(
    session: &mut Session,
    store: &mut MailStore,
    folder: &Folder,
) -> Result<Turned, SyncError> {
    let mut push = Push {
        session,
        store,
        targets: Targets::default(),
        rest: Rest::default(),
    };
    push.folder(folder).await?;
    // A move taken back while it was under way waits where the mail now is. Once is enough:
    // what is done after that waits for the next look there.
    let account = push.store.folder_account(folder.id)?;
    let follow = std::mem::take(&mut push.rest.follow);
    for id in &follow {
        let Some(account) = account else { break };
        let Some(other) = push.store.folder_by_id(account, FolderId(*id))? else {
            continue;
        };
        push.session.open(&other.name, true).await?;
        push.folder(&other).await?;
    }
    if !follow.is_empty() {
        push.session.open(&folder.name, true).await?;
    }
    Ok(push.rest.turned)
}

#[cfg(test)]
mod tests;
