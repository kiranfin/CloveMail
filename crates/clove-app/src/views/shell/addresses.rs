//! Opening the dialog of an address and doing what it asks for.

use clove_core::mail::AccountId;
use gpui_kit::{AppContext as _, Context, Entity, Pixels, Point, WeakEntity, Window};

use super::{Shell, menus::on_shell};
use crate::{
    components::{MenuItem, MenuLine, OpenMenu},
    shortcuts::{self, Does},
    strings,
    views::account::{AccountDialog, AccountEvent},
};

/// Which way an address moves in the order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    Up,
    Down,
}

/// "Up" and "down" in a menu, each on as `free` says. `act` moves what the menu is of.
pub(super) fn step_lines(
    shell: &WeakEntity<Shell>,
    free: [bool; 2],
    act: impl Fn(&mut Shell, Step, &mut Window, &mut Context<Shell>) + Clone + 'static,
) -> [MenuLine; 2] {
    let line = |label, does, step, free| {
        let act = act.clone();
        let run = on_shell(shell, move |this, window, cx| act(this, step, window, cx));
        let item = MenuItem::new(label, run)
            .enabled(free)
            .shortcut(Some(shortcuts::hint(does)));
        MenuLine::Item(item)
    };
    let [up, down] = free;
    [
        line(strings::MOVE_UP, Does::MoveUp, Step::Up, up),
        line(strings::MOVE_DOWN, Does::MoveDown, Step::Down, down),
    ]
}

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
        let shell = cx.entity().downgrade();
        let manage = on_shell(&shell, move |this, window, cx| {
            this.manage_folders(id, window, cx);
        });
        let folders = MenuItem::new(strings::MANAGE_FOLDERS, manage);
        let mut lines = vec![
            MenuLine::Item(edit),
            MenuLine::Item(rules),
            MenuLine::Item(folders),
        ];
        lines.push(MenuLine::Separator);
        lines.extend(self.order_lines(id, cx));
        self.keep_tree_keys(window, cx);
        let menu = OpenMenu::new(
            lines,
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

    /// "Up" and "down" for the address `id`, off at the ends.
    fn order_lines(&self, id: AccountId, cx: &Context<Self>) -> [MenuLine; 2] {
        let free = [Step::Up, Step::Down].map(|step| self.neighbor(id, step).is_some());
        let shell = cx.entity().downgrade();
        step_lines(&shell, free, move |this, step, window, cx| {
            this.step_address(id, step, window, cx);
        })
    }

    /// The address above or below `id`.
    fn neighbor(&self, id: AccountId, step: Step) -> Option<AccountId> {
        let accounts = self.book.accounts();
        let at = accounts.iter().position(|account| account.id == id)?;
        let to = match step {
            Step::Up => at.checked_sub(1)?,
            Step::Down => at + 1,
        };
        accounts.get(to).map(|account| account.id)
    }

    /// Moves the address `id` one place.
    pub(crate) fn step_address(
        &mut self,
        id: AccountId,
        step: Step,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(other) = self.neighbor(id, step) {
            self.move_address(id, other, window, cx);
        }
    }

    /// Puts the address `from` where `to` stands.
    pub(crate) fn move_address(
        &mut self,
        from: AccountId,
        to: AccountId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.book.move_account(from, to).is_err() {
            self.tell(strings::DATABASE_FAILED, cx);
            return;
        }
        self.inform_inbox(cx);
        self.follow_accounts(window, cx);
        cx.notify();
    }

    /// The dialog of the address `id` on the tab of its folders.
    fn manage_folders(&mut self, id: AccountId, window: &mut Window, cx: &mut Context<Self>) {
        self.open_address(Some(id), window, cx);
        if let Some((dialog, _)) = &self.dialog {
            dialog.update(cx, AccountDialog::show_folders);
        }
    }

    /// Hands the dialog of a saved address its folders as they are now.
    pub(super) fn inform_folders(&self, cx: &mut Context<Self>) {
        let Some((dialog, _)) = &self.dialog else {
            return;
        };
        let Some(id) = dialog.read(cx).edited() else {
            return;
        };
        let folders = self.inbox.read(cx).folders(id).to_vec();
        let note = self.folders_note(id);
        dialog.update(cx, |dialog, cx| dialog.set_folders(folders, note, cx));
    }

    /// Before a menu of the side panel: the keyboard stays on the addresses if it is there,
    /// else it goes to the window, so that the menu returns it to one of the two.
    pub(super) fn keep_tree_keys(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.tree.has_keys(window) {
            self.focus.focus(window, cx);
        }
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
        let rules = id.and_then(|id| self.rules_page(id, cx));
        let dialog = cx.new(|cx| {
            let dialog = AccountDialog::new(editing, others, servers, window, cx);
            let dialog = dialog.sending_by_graph(by_graph);
            match rules {
                Some(page) => dialog.with_rules(page, cx),
                None => dialog,
            }
        });
        let listening = cx.subscribe_in(&dialog, window, move |this, dialog, event, window, cx| {
            this.on_account(id, &dialog.clone(), event, window, cx);
        });
        self.dialog = Some((dialog, listening));
        self.inform_folders(cx);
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
            &AccountEvent::Folder(task, folder) => {
                if let Some(id) = id {
                    self.folder_task(task, id, folder, window, cx);
                }
                return;
            }
            AccountEvent::Rules(asked) => {
                if let Some(id) = id {
                    self.rule_asked(id, asked, window, cx);
                }
                return;
            }
            &AccountEvent::Order(from, to) => {
                if let Some(id) = id {
                    self.order_folder(id, from, to, cx);
                }
                return;
            }
            AccountEvent::Cancel => Ok(()),
            AccountEvent::Save {
                settings,
                send,
                secret,
                looks,
            } => {
                let saved = self.book.save(id, settings, send, secret.clone());
                if let (Ok(()), Some(id)) = (&saved, id) {
                    self.save_looks(id, looks, cx);
                }
                saved
            }
            &AccountEvent::Remove { forget } => match id {
                Some(id) => self.book.remove(id, forget),
                None => Ok(()),
            },
        };
        match done {
            Ok(()) => {
                self.dialog = None;
                self.inform_inbox(cx);
                self.follow_accounts(window, cx);
                self.give_back(window, cx);
            }
            Err(error) => dialog.update(cx, |dialog, cx| dialog.fail(error, cx)),
        }
        cx.notify();
    }
}
