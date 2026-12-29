//! Opening the dialog of an address and doing what it asks for.

use clove_core::mail::AccountId;
use gpui_kit::{AppContext as _, Context, Entity, Window};

use super::Shell;
use crate::views::account::{AccountDialog, AccountEvent};

impl Shell {
    /// Opens the dialog for a new address, or for the saved one `id`.
    pub(crate) fn open_address(
        &mut self,
        id: Option<AccountId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.book.broken().is_some() {
            return;
        }
        let accounts = self.book.accounts();
        let editing = accounts.iter().find(|a| Some(a.id) == id).cloned();
        let others = accounts.iter().filter(|a| Some(a.id) != id);
        let others = others.map(|a| a.settings.clone()).collect();
        let servers = self.book.servers();
        let dialog = cx.new(|cx| AccountDialog::new(editing, others, servers, window, cx));
        let listening = cx.subscribe_in(&dialog, window, move |this, dialog, event, window, cx| {
            this.on_account(id, &dialog.clone(), event, window, cx);
        });
        self.dialog = Some((dialog, listening));
        cx.notify();
    }

    fn on_account(
        &mut self,
        id: Option<AccountId>,
        dialog: &Entity<AccountDialog>,
        event: &AccountEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let done = match event {
            AccountEvent::Cancel => Ok(()),
            AccountEvent::Save { settings, password } => {
                self.book.save(id, settings, password.as_ref())
            }
            AccountEvent::Remove => match id {
                Some(id) => self.book.remove(id),
                None => Ok(()),
            },
        };
        match done {
            Ok(()) => {
                self.dialog = None;
                self.focus.focus(window, cx);
            }
            Err(error) => dialog.update(cx, |dialog, cx| dialog.fail(error, cx)),
        }
        cx.notify();
    }
}
