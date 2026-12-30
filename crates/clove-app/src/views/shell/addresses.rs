//! Opening the dialog of an address and doing what it asks for.

use clove_core::mail::AccountId;
use gpui_kit::{AppContext as _, Context, Entity, Pixels, Point, Window};

use super::Shell;
use crate::{
    components::{MenuItem, MenuLine, OpenMenu},
    strings,
    views::account::{AccountDialog, AccountEvent},
};

impl Shell {
    /// Opens the menu of the address `id` at `position`.
    pub(crate) fn open_address_menu(
        &mut self,
        id: AccountId,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let shell = cx.entity().downgrade();
        let edit = MenuItem::new(strings::ADDRESS_SETTINGS, move |window, cx| {
            // The window is closing if the shell is gone; then there is nothing to do.
            let _ = shell.update(cx, |this, cx| this.open_address(Some(id), window, cx));
        });
        let shell = cx.entity().downgrade();
        let rules = MenuItem::new(strings::RULES, move |window, cx| {
            // The window is closing if the shell is gone.
            let _ = shell.update(cx, |this, cx| this.show_rules(id, window, cx));
        });
        // The keyboard goes back to the window first, so that the menu returns it there.
        self.focus.focus(window, cx);
        let menu = OpenMenu::new(
            vec![MenuLine::Item(edit), MenuLine::Item(rules)],
            Some(position),
            |this: &mut Self, cx| {
                this.address_menu = None;
                cx.notify();
            },
            window,
            cx,
        );
        self.address_menu = Some(menu);
        cx.notify();
    }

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
        let editing = editing.map(|account| {
            let send = self.book.sending(account.id);
            (account, send)
        });
        let others = accounts.iter().filter(|a| Some(a.id) != id);
        let others = others.map(|a| a.settings.clone()).collect();
        let servers = self.book.servers();
        let by_graph = id.is_some_and(|id| self.book.sends_by_graph(id));
        let dialog = cx.new(|cx| {
            let dialog = AccountDialog::new(editing, others, servers, window, cx);
            dialog.sending_by_graph(by_graph)
        });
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
            AccountEvent::Save {
                settings,
                send,
                secret,
            } => self.book.save(id, settings, send, secret.clone()),
            &AccountEvent::Remove { forget } => match id {
                Some(id) => self.book.remove(id, forget),
                None => Ok(()),
            },
        };
        match done {
            Ok(()) => {
                self.dialog = None;
                self.inform_inbox(cx);
                self.focus.focus(window, cx);
                self.follow_accounts(window, cx);
            }
            Err(error) => dialog.update(cx, |dialog, cx| dialog.fail(error, cx)),
        }
        cx.notify();
    }
}
