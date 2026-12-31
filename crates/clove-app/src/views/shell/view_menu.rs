//! The menu "View" of the title line.

use std::rc::Rc;

use clove_core::{LanguageChoice, UndoWindow};
use gpui_kit::{Action, App, WeakEntity};

use super::{
    FindInMail, MailBigger, MailNormal, MailSmaller, SearchMails, Shell, ShowKeys, ToggleSidebar,
    menus::on_shell,
};
use crate::{
    components::{MenuItem, MenuLine},
    shortcuts::{self, Does},
    strings,
};

/// An entry that asks the window for `action` and names its key.
fn asking(label: strings::Text, action: impl Action, does: Does) -> MenuItem {
    let item = MenuItem::new(label, move |window, cx| {
        window.dispatch_action(action.boxed_clone(), cx);
    });
    item.shortcut(Some(shortcuts::hint(does)))
}

/// The three sizes of the text of mails.
fn size_lines() -> MenuLine {
    let lines = vec![
        asking(strings::KEY_MAIL_BIGGER, MailBigger, Does::MailBigger),
        asking(strings::KEY_MAIL_SMALLER, MailSmaller, Does::MailSmaller),
        asking(strings::KEY_MAIL_NORMAL, MailNormal, Does::MailNormal),
    ];
    let lines: Vec<_> = lines.into_iter().map(MenuLine::Item).collect();
    MenuLine::Submenu(strings::TEXT_SIZE.into(), Rc::from(lines))
}

impl Shell {
    pub(super) fn view_lines(&self, shell: &WeakEntity<Shell>, cx: &App) -> Vec<MenuLine> {
        let sidebar = asking(strings::SIDEBAR_NARROW, ToggleSidebar, Does::ToggleSidebar)
            .checked(self.settings.sidebar_narrow);
        let motion = on_shell(shell, |this, _, cx| this.toggle_motion(cx));
        let motion = MenuItem::new(strings::REDUCE_MOTION, motion).checked(cx.reduce_motion());
        let keys = asking(strings::KEYS_TITLE, ShowKeys, Does::Overview);
        vec![
            MenuLine::Item(asking(strings::SEARCH, SearchMails, Does::Search)),
            MenuLine::Item(asking(strings::FIND_IN_MAIL, FindInMail, Does::Find)),
            MenuLine::Separator,
            MenuLine::Item(sidebar),
            MenuLine::Item(motion),
            size_lines(),
            self.undo_menu(shell),
            MenuLine::Separator,
            self.language_menu(shell),
            MenuLine::Separator,
            MenuLine::Item(keys),
        ]
    }

    fn language_menu(&self, shell: &WeakEntity<Shell>) -> MenuLine {
        let lines = [
            (strings::LANGUAGE_SYSTEM.get(), LanguageChoice::System),
            (strings::LANGUAGE_GERMAN, LanguageChoice::German),
            (strings::LANGUAGE_ENGLISH, LanguageChoice::English),
        ]
        .map(|(label, language)| {
            let pick = on_shell(shell, move |this, _, cx| this.set_language(language, cx));
            let item = MenuItem::new(label, pick).checked(self.settings.language == language);
            MenuLine::Item(item)
        });
        MenuLine::Submenu(strings::LANGUAGE.into(), Rc::from(lines))
    }

    fn undo_menu(&self, shell: &WeakEntity<Shell>) -> MenuLine {
        let lines = UndoWindow::ALL.map(|undo| {
            let label = match undo {
                UndoWindow::Off => strings::UNDO_OFF,
                UndoWindow::Five => strings::UNDO_FIVE,
                UndoWindow::Ten => strings::UNDO_TEN,
                UndoWindow::Thirty => strings::UNDO_THIRTY,
            };
            let pick = on_shell(shell, move |this, _, cx| this.set_undo(undo, cx));
            let item = MenuItem::new(label.get(), pick).checked(self.settings.undo == undo);
            MenuLine::Item(item)
        });
        MenuLine::Submenu(strings::UNDO_MENU.into(), Rc::from(lines))
    }
}
