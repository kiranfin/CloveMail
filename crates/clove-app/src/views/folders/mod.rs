//! The addresses of the side panel with their folders: which are opened, and the lines that
//! follow from that.

mod draw;
mod lines;

use std::collections::HashSet;

use clove_core::mail::AccountId;
use gpui_kit::{App, FocusHandle, Window, base::VirtualListScrollHandle};

use super::{
    Shell,
    inbox::Place,
    shell::{FolderTask, Page},
};
pub(super) use lines::{Line, RowKey, Target};

/// What is opened in the side panel, and where the keyboard is in it.
pub(super) struct Tree {
    open_addresses: HashSet<AccountId>,
    /// Folders by the address and their path, which stays over a sync.
    open_folders: HashSet<(AccountId, String)>,
    focus: FocusHandle,
    cursor: Option<RowKey>,
    scroll: VirtualListScrollHandle,
}

impl Tree {
    pub(super) fn new(cx: &mut App) -> Self {
        Self {
            open_addresses: HashSet::new(),
            open_folders: HashSet::new(),
            focus: cx.focus_handle().tab_stop(true),
            cursor: None,
            scroll: VirtualListScrollHandle::new(),
        }
    }
}

impl Shell {
    fn toggle(&mut self, key: &RowKey, cx: &mut gpui_kit::Context<Self>) {
        match key {
            RowKey::Address(account) => flip(&mut self.tree.open_addresses, *account),
            RowKey::Folder(account, path) => {
                flip(&mut self.tree.open_folders, (*account, path.clone()));
            }
            RowKey::Note(_) | RowKey::New(_) => {}
        }
        cx.notify();
    }

    /// Does what a line stands for.
    fn activate(&mut self, line: &Line, window: &mut Window, cx: &mut gpui_kit::Context<Self>) {
        self.tree.cursor = Some(line.key.clone());
        match &line.target {
            Target::Address(account) => {
                // The keys go on from the inbox, which is what is marked then.
                self.tree.cursor = None;
                self.tree.open_addresses.insert(*account);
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

    /// Whether the inbox page with `place` is what is on screen.
    fn lists(&self, place: &Place, cx: &gpui_kit::Context<Self>) -> bool {
        !self.composing() && self.page == Page::Inbox && self.inbox.read(cx).place() == place
    }
}

fn flip<T: std::hash::Hash + Eq>(set: &mut HashSet<T>, one: T) {
    if !set.remove(&one) {
        set.insert(one);
    }
}
