//! What was just moved can be put back, as long as the word about it stands.

use std::{collections::HashSet, time::Duration};

use clove_core::mail::{AccountId, Action, FolderId, MessageKey};
use clove_store::MailStore;
use gpui_kit::{Context, SharedString};

use super::{Inbox, folder_title};
use crate::strings;

/// How long the word about a move stands.
const OFFERED: Duration = Duration::from_secs(8);

/// What moved the mails.
#[derive(Clone, Copy)]
pub(super) enum Said {
    /// An action on them.
    Action(Action),
    /// The user's word on whether they are spam.
    Spam(bool),
}

/// The last move.
pub(super) struct Undo {
    said: Said,
    count: usize,
    back: Vec<(MessageKey, AccountId, FolderId)>,
}

impl Inbox {
    /// Offers to take back a move of `count` mails, where that is possible.
    pub(super) fn offer_undo(
        &mut self,
        said: Said,
        count: usize,
        back: Vec<(MessageKey, AccountId, FolderId)>,
        cx: &mut Context<Self>,
    ) {
        if matches!(said, Said::Action(action) if !action.moves()) || back.is_empty() {
            return;
        }
        self.undo = Some(Undo { said, count, back });
        self.offers += 1;
        let offer = self.offers;
        cx.spawn(async move |inbox, cx| {
            cx.background_executor().timer(OFFERED).await;
            // The window is closing if the inbox is gone.
            let _ = inbox.update(cx, |this, cx| {
                if this.offers == offer {
                    this.undo = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// What the word about the last move says, while it can be taken back.
    pub(crate) fn moved(&self) -> Option<SharedString> {
        let undo = self.undo.as_ref()?;
        let what = match undo.count {
            1 => strings::ONE_MOVED.get().to_owned(),
            count => format!("{count} {}", strings::MAILS),
        };
        let action = match undo.said {
            Said::Action(action) => action,
            Said::Spam(spam) => return Some(spam_words(spam, undo.count)),
        };
        let said = match action {
            Action::Archive => format!("{what} {}", strings::WERE_ARCHIVED),
            Action::Trash | Action::TrashFor(_) => format!("{what} {}", strings::WERE_TRASHED),
            Action::MoveTo(folder) => {
                let account = undo.back.first().map(|(_, account, _)| *account)?;
                let folders = self.folders(account).iter();
                let name = folders
                    .filter(|one| one.id == folder)
                    .map(folder_title)
                    .next()?;
                let said = format!("{what} {} {name} {}", strings::MOVED_TO, strings::MOVED_END);
                said.trim_end().to_owned()
            }
            Action::SetSeen(_) | Action::Star | Action::SetImportant(_) => return None,
        };
        Some(said.into())
    }

    /// Puts the mails of the last move back where they were.
    pub(crate) fn take_back_move(&mut self, cx: &mut Context<Self>) {
        let Some(undo) = self.undo.take() else {
            return;
        };
        let mut accounts = HashSet::new();
        let mut sources = HashSet::new();
        let written = MailStore::open(&self.database).and_then(|mut store| {
            for &(key, account, from) in &undo.back {
                // Where it went is looked at, in case it has arrived there already.
                if let Some(mail) = store.message(key)? {
                    sources.insert((account, mail.folder));
                }
                if matches!(undo.said, Said::Spam(_)) {
                    store.unsay_spam(key)?;
                }
                store.apply(key, Action::MoveTo(from))?;
                accounts.insert(account);
            }
            Ok(())
        });
        if let Err(error) = &written {
            tracing::warn!(%error, "a move was not taken back");
        }
        self.not_saved = written.is_err();
        self.send(&accounts);
        for (account, folder) in sources {
            drop(self.servers.check_folder(account, folder));
        }
        self.changes += 1;
        self.restart(cx);
        cx.notify();
    }
}

/// The word about mails that were said to be spam, or not, and moved for it.
fn spam_words(spam: bool, count: usize) -> SharedString {
    let (one, many) = if spam {
        (strings::ONE_SAID_SPAM, strings::WERE_SAID_SPAM)
    } else {
        (strings::ONE_SAID_GOOD, strings::WERE_SAID_GOOD)
    };
    match count {
        1 => one.into(),
        count => format!("{count} {} {many}", strings::MAILS).into(),
    }
}
