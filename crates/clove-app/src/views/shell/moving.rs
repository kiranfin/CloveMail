//! Moving picked mails from the window: the search for a folder, what is dropped on the side
//! panel, and the word that offers to take a move back.

use clove_core::mail::{Action, FolderId, MessageKey};
use gpui_kit::{AnyElement, AppContext as _, Context, IntoElement as _, Window};

use super::{MoveMails, Page, Shell};
use crate::{
    components::{ActionButton, ButtonKind, toast},
    strings,
    views::move_picker::{MovePicker, Picked},
};

impl Shell {
    /// Opens the search for a folder for the picked mails.
    pub(super) fn move_picked(
        &mut self,
        _: &MoveMails,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.page != Page::Inbox || self.composing() {
            return;
        }
        let keys = self.inbox.read(cx).picked_keys();
        self.ask_folder(keys, window, cx);
    }

    /// The same for these mails, which have to be of one address.
    pub(super) fn ask_folder(
        &mut self,
        keys: Vec<MessageKey>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let inbox = self.inbox.read(cx);
        let Some(account) = inbox.account_of(&keys) else {
            return;
        };
        let Some(address) = self.book.accounts().iter().find(|a| a.id == account) else {
            return;
        };
        let address = address.settings.name.clone();
        let folders = inbox.folders(account).to_vec();
        let from = keys.first().and_then(|&key| inbox.folder_of(key));
        // Without a folder on screen they are in the inbox.
        let from = from.or_else(|| {
            let inbox = folders.iter().find(|f| f.name == "INBOX");
            inbox.map(|folder| folder.id)
        });
        let picker = cx.new(|cx| MovePicker::new(keys, &folders, &address, from, window, cx));
        let done = cx.subscribe_in(&picker, window, |this, picker, event, window, cx| {
            let &Picked(folder) = event;
            let keys = picker.read(cx).keys.clone();
            this.picker = None;
            this.inbox
                .update(cx, |inbox, cx| inbox.take_keys(window, cx));
            if let Some(folder) = folder {
                this.move_to(&keys, folder, cx);
            }
            cx.notify();
        });
        self.picker = Some((picker, done));
        cx.notify();
    }

    pub(crate) fn move_to(
        &mut self,
        keys: &[MessageKey],
        folder: FolderId,
        cx: &mut Context<Self>,
    ) {
        self.inbox.update(cx, |inbox, cx| {
            inbox.act_on(keys, Action::MoveTo(folder), cx);
        });
    }

    /// What was just moved, with the way back.
    pub(super) fn moved_toast(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let text = self.inbox.read(cx).moved()?;
        let undo = ActionButton::new("undo-move", strings::UNDO, ButtonKind::Secondary)
            .small()
            .on_click(cx.listener(|this: &mut Self, _, window, cx| {
                this.inbox.update(cx, |inbox, cx| {
                    inbox.take_back_move(cx);
                    inbox.take_keys(window, cx);
                });
            }));
        Some(toast("moved", text, Some(undo.into_any_element()), cx))
    }

    /// The word about a mail that just left the start page, with the way back.
    pub(super) fn start_toast(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (text, aside) = self.start.read(cx).offered(cx)?;
        let undo = ActionButton::new("undo-done", strings::UNDO, ButtonKind::Secondary)
            .small()
            .on_click(cx.listener(|this: &mut Self, _, window, cx| {
                this.start.update(cx, |start, cx| {
                    start.take_back(cx);
                    start.take_keys(window, cx);
                });
            }));
        let id = if aside { "snoozed" } else { "ticked" };
        Some(toast(id, text, Some(undo.into_any_element()), cx))
    }
}
