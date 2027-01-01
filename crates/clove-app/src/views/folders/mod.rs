//! The addresses of the side panel with their folders: which are opened, and the lines that
//! follow from that.

mod draw;
mod favorites;
mod keys;
mod lines;

use std::collections::HashSet;

use clove_core::mail::AccountId;
use clove_store::MailStore;
use gpui_kit::{App, Context, FocusHandle, Window, base::VirtualListScrollHandle};

use super::{
    Shell,
    inbox::Place,
    shell::{FolderTask, Page},
};
pub(super) use lines::{Line, RowKey, Target, tree_folder};

use crate::components::{NORMAL, arrived};

/// What is opened in the side panel, and where the keyboard is in it.
pub(super) struct Tree {
    open_addresses: HashSet<AccountId>,
    /// Folders by the address and their path, which stays over a sync.
    open_folders: HashSet<(AccountId, String)>,
    focus: FocusHandle,
    cursor: Option<RowKey>,
    scroll: VirtualListScrollHandle,
    /// The line that was opened or closed last, while what is below it moves.
    moving: Option<Moving>,
    moves: u64,
}

/// What unfolds below a line, or folds away into it.
struct Moving {
    key: RowKey,
    /// Of its own for each movement, so that every one starts at its beginning.
    number: u64,
    closing: bool,
}

impl Tree {
    /// The panel as it was left: `opened` is what was open then.
    pub(super) fn new(opened: Vec<(AccountId, String)>, cx: &mut App) -> Self {
        let (addresses, folders): (Vec<_>, Vec<_>) =
            opened.into_iter().partition(|(_, path)| path.is_empty());
        Self {
            open_addresses: addresses.into_iter().map(|(account, _)| account).collect(),
            open_folders: folders.into_iter().collect(),
            focus: cx.focus_handle().tab_stop(true),
            cursor: None,
            scroll: VirtualListScrollHandle::new(),
            moving: None,
            moves: 0,
        }
    }
}

impl Tree {
    pub(super) fn has_keys(&self, window: &Window) -> bool {
        self.focus.is_focused(window)
    }

    /// Puts the keyboard on the addresses and folders.
    pub(super) fn take_keys(&self, window: &mut Window, cx: &mut App) {
        self.focus.focus(window, cx);
    }

    /// Starts the movement below `key` and returns its number.
    fn start_moving(&mut self, key: RowKey, closing: bool) -> u64 {
        self.moves += 1;
        let number = self.moves;
        self.moving = Some(Moving {
            key,
            number,
            closing,
        });
        number
    }

    /// Whether `key` is closed but what was below it is still on its way out.
    fn folding(&self, key: &RowKey) -> bool {
        let moving = self.moving.as_ref();
        moving.is_some_and(|moving| moving.closing && moving.key == *key)
    }
}

impl Shell {
    /// How much of its height each line has: less than all while it unfolds or folds away.
    fn shares(&self, lines: &[Line], window: &mut Window, cx: &mut Context<Self>) -> Vec<f32> {
        let mut shares = vec![1.; lines.len()];
        let Some(moving) = &self.tree.moving else {
            return shares;
        };
        let Some(at) = lines.iter().position(|line| line.key == moving.key) else {
            return shares;
        };
        let id = ("folder-move", moving.number);
        let progress = arrived(id, NORMAL, window, cx);
        let share = if moving.closing {
            1. - progress
        } else {
            progress
        };
        let depth = lines[at].depth;
        let below = lines[at + 1..].iter().take_while(|line| line.depth > depth);
        let below = at + 1..at + 1 + below.count();
        shares[below].fill(share);
        shares
    }

    fn toggle(&mut self, key: &RowKey, cx: &mut Context<Self>) {
        let opened = match key {
            RowKey::Address(account) => {
                let open = flip(&mut self.tree.open_addresses, *account);
                self.remember_open(*account, "", open);
                open
            }
            RowKey::Folder(account, path) => {
                let open = flip(&mut self.tree.open_folders, (*account, path.clone()));
                self.remember_open(*account, path, open);
                open
            }
            RowKey::Favorite(_) | RowKey::Note(_) | RowKey::New(_) => false,
        };
        if opened {
            self.tree.start_moving(key.clone(), false);
        } else if !cx.reduce_motion() {
            self.fold_away(key.clone(), cx);
        }
        cx.notify();
    }

    /// Keeps what was below `key` listed until it has folded away.
    fn fold_away(&mut self, key: RowKey, cx: &mut Context<Self>) {
        let number = self.tree.start_moving(key, true);
        cx.spawn(async move |shell, cx| {
            cx.background_executor().timer(NORMAL).await;
            // The window is closing if the shell is gone.
            let _ = shell.update(cx, |this, cx| {
                // Another movement may have started meanwhile.
                let moving = this.tree.moving.as_ref();
                if moving.is_some_and(|moving| moving.number == number) {
                    this.tree.moving = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Does what a line stands for.
    fn activate(&mut self, line: &Line, window: &mut Window, cx: &mut Context<Self>) {
        // The favorites are no part of the list the arrow keys move through.
        let favorite = matches!(line.key, RowKey::Favorite(_));
        if !favorite {
            self.tree.cursor = Some(line.key.clone());
        }
        match &line.target {
            Target::Address(account) if favorite => {
                self.show_mails(Place::Address(*account), cx);
            }
            Target::Address(account) => {
                // The keys go on from the inbox, which is what is marked then.
                self.tree.cursor = None;
                // A click on the opened address itself closes it again. The inbox line
                // below it leads to the same place and leaves it open.
                let closes = matches!(line.key, RowKey::Address(_)) && line.open == Some(true);
                if closes {
                    self.toggle(&line.key, cx);
                } else if self.tree.open_addresses.insert(*account) {
                    self.tree.start_moving(line.key.clone(), false);
                    self.remember_open(*account, "", true);
                }
                self.show_mails(Place::Address(*account), cx);
            }
            Target::Folder(folder) => self.show_mails(Place::Folder(folder.clone()), cx),
            Target::Drafts(account) => self.show_drafts(Some(*account), cx),
            Target::Toggle => self.toggle(&line.key, cx),
            Target::NewFolder(account) => {
                self.folder_task(FolderTask::New, *account, None, window, cx);
            }
            Target::Nothing => {}
        }
        cx.notify();
    }

    /// Keeps what is open for the next start. The panel works on if that fails.
    fn remember_open(&self, account: AccountId, path: &str, open: bool) {
        let kept = MailStore::open(&self.database)
            .and_then(|mut store| store.set_opened(account, path, open));
        if let Err(error) = kept {
            tracing::warn!(%error, "what is open in the side panel is not kept");
        }
    }

    /// Whether the inbox page with `place` is what is on screen.
    fn lists(&self, place: &Place, cx: &Context<Self>) -> bool {
        !self.composing() && self.page == Page::Inbox && self.inbox.read(cx).place() == place
    }
}

/// Takes `one` out, or puts it in. Says whether it is in now.
fn flip<T: std::hash::Hash + Eq>(set: &mut HashSet<T>, one: T) -> bool {
    !set.remove(&one) && set.insert(one)
}
