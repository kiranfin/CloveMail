//! The menus of the title line.

use std::rc::Rc;

use clove_core::{LanguageChoice, Motion, UndoWindow};
use gpui_kit::{AnyElement, App, Context, IntoElement as _, WeakEntity, Window};

use super::{FindInMail, SearchMails, Shell, ShowKeys, ShowSettings, ToggleSidebar};
use crate::{
    components::{MenuItem, MenuLine, MenuTitle, OpenMenu},
    shortcuts::{self, Does},
    strings,
    views::settings::Section,
};

/// Which menu is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Which {
    File,
    View,
}

/// The open menu, if there is one.
#[derive(Default)]
pub(super) struct Opened {
    menu: Option<(Which, OpenMenu)>,
    /// The title that was open when the pointer went down on it; its click closes.
    pub(super) pressed: Option<Which>,
}

impl Opened {
    pub(super) fn which(&self) -> Option<Which> {
        self.menu.as_ref().map(|(which, _)| *which)
    }

    pub(super) fn element(&self, which: Which) -> Option<AnyElement> {
        let menu = self.menu.as_ref().filter(|(open, _)| *open == which);
        menu.map(|(_, menu)| menu.element())
    }
}

/// A handler that calls `act` on the shell, if it still exists.
pub(super) fn on_shell(
    shell: &WeakEntity<Shell>,
    act: impl Fn(&mut Shell, &mut Window, &mut Context<Shell>) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let shell = shell.clone();
    move |window, cx| {
        // The window is closing if the shell is gone; then there is nothing to do.
        let _ = shell.update(cx, |this, cx| act(this, window, cx));
    }
}

impl Shell {
    pub(super) fn menu_titles(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        [
            ("menu-file", strings::MENU_FILE, Which::File),
            ("menu-view", strings::MENU_VIEW, Which::View),
        ]
        .map(|(id, label, which)| self.menu_title(id, label, which, cx))
        .into()
    }

    fn menu_title(
        &self,
        id: &'static str,
        label: strings::Text,
        which: Which,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let shell = cx.entity().downgrade();
        let title = MenuTitle::new(
            id,
            label,
            self.opened.element(which),
            on_shell(&shell, move |this, _, _| {
                this.opened.pressed = this.opened.which().filter(|&open| open == which);
            }),
            on_shell(&shell, move |this, window, cx| {
                this.click_menu(which, window, cx);
            }),
            // With a menu open, the pointer on another title opens that one.
            on_shell(&shell, move |this, window, cx| {
                if this.opened.which().is_some_and(|open| open != which) {
                    this.open_menu(which, window, cx);
                }
            }),
        );
        title.into_any_element()
    }

    pub(super) fn click_menu(&mut self, which: Which, window: &mut Window, cx: &mut Context<Self>) {
        if self.opened.pressed.take() == Some(which) {
            self.opened.menu = None;
            cx.notify();
        } else {
            self.open_menu(which, window, cx);
        }
    }

    fn open_menu(&mut self, which: Which, window: &mut Window, cx: &mut Context<Self>) {
        // With another menu open the keyboard is in that one, which is about to go.
        if self.opened.menu.is_some() {
            self.focus.focus(window, cx);
        }
        let shell = cx.entity().downgrade();
        let lines = match which {
            Which::File => self.file_lines(&shell, cx),
            Which::View => self.view_lines(&shell),
        };
        let menu = OpenMenu::new(
            lines,
            None,
            |this: &mut Self, cx| {
                this.opened.menu = None;
                cx.notify();
            },
            window,
            cx,
        );
        self.opened.menu = Some((which, menu));
        cx.notify();
    }

    fn file_lines(&self, shell: &WeakEntity<Shell>, cx: &App) -> Vec<MenuLine> {
        let quit = on_shell(shell, Shell::quit_from_menu);
        let quit = MenuLine::Item(MenuItem::new(strings::QUIT, quit));
        let settings = MenuItem::new(strings::SETTINGS_MENU, |window, cx| {
            window.dispatch_action(Box::new(ShowSettings), cx);
        })
        .shortcut(Some(shortcuts::hint(Does::Settings)));
        let settings = MenuLine::Item(settings);
        if self.book.broken().is_some() {
            return vec![settings, quit];
        }
        let add = on_shell(shell, |this, window, cx| {
            this.open_address(None, window, cx);
        });
        let add = MenuLine::Item(MenuItem::new(strings::ADD_ADDRESS, add));
        let mut lines = vec![add];
        if !self.book.accounts().is_empty() {
            lines.push(self.edit_lines(shell));
            lines.push(self.rule_menu(shell));
            let spam = on_shell(shell, |this, window, cx| {
                this.open_settings(Some(Section::Rules), window, cx);
            });
            lines.push(MenuLine::Item(MenuItem::new(
                strings::SPAM_FILTER_MENU,
                spam,
            )));
        }
        if self.can_forward(cx) {
            let forward = on_shell(shell, Shell::forward_as_file);
            let item = MenuItem::new(strings::FORWARD_AS_FILE, forward);
            lines.extend([MenuLine::Separator, MenuLine::Item(item)]);
        }
        lines.extend([MenuLine::Separator, settings, quit]);
        lines
    }

    /// The settings of each address, for those who do not use the right button.
    fn edit_lines(&self, shell: &WeakEntity<Shell>) -> MenuLine {
        let lines: Vec<_> = self
            .book
            .accounts()
            .iter()
            .map(|account| {
                let id = account.id;
                let edit = on_shell(shell, move |this, window, cx| {
                    this.open_address(Some(id), window, cx);
                });
                MenuLine::Item(MenuItem::new(account.settings.name.clone(), edit))
            })
            .collect();
        MenuLine::Submenu(strings::ADDRESS_SETTINGS_MENU.into(), Rc::from(lines))
    }

    /// The rules of each address.
    fn rule_menu(&self, shell: &WeakEntity<Shell>) -> MenuLine {
        let lines: Vec<_> = self
            .book
            .accounts()
            .iter()
            .map(|account| {
                let id = account.id;
                let show = on_shell(shell, move |this, window, cx| {
                    this.show_rules(id, window, cx);
                });
                MenuLine::Item(MenuItem::new(account.settings.name.clone(), show))
            })
            .collect();
        MenuLine::Submenu(strings::RULES.into(), Rc::from(lines))
    }

    fn view_lines(&self, shell: &WeakEntity<Shell>) -> Vec<MenuLine> {
        let sidebar = MenuItem::new(strings::SIDEBAR_NARROW, |window, cx| {
            window.dispatch_action(Box::new(ToggleSidebar), cx);
        })
        .shortcut(Some(shortcuts::hint(Does::ToggleSidebar)))
        .checked(self.settings.sidebar_narrow);
        let motion = MenuItem::new(
            strings::REDUCE_MOTION,
            on_shell(shell, |this, _, cx| this.toggle_motion(cx)),
        )
        .checked(self.settings.motion == Motion::Reduced);
        let languages = [
            (strings::LANGUAGE_SYSTEM.get(), LanguageChoice::System),
            (strings::LANGUAGE_GERMAN, LanguageChoice::German),
            (strings::LANGUAGE_ENGLISH, LanguageChoice::English),
        ]
        .map(|(label, language)| {
            let pick = on_shell(shell, move |this, _, cx| this.set_language(language, cx));
            let item = MenuItem::new(label, pick).checked(self.settings.language == language);
            MenuLine::Item(item)
        });
        let undo = UndoWindow::ALL.map(|undo| {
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
        let search = MenuItem::new(strings::SEARCH, |window, cx| {
            window.dispatch_action(Box::new(SearchMails), cx);
        })
        .shortcut(Some(shortcuts::hint(Does::Search)));
        let find = MenuItem::new(strings::FIND_IN_MAIL, |window, cx| {
            window.dispatch_action(Box::new(FindInMail), cx);
        })
        .shortcut(Some(shortcuts::hint(Does::Find)));
        let keys = MenuItem::new(strings::KEYS_TITLE, |window, cx| {
            window.dispatch_action(Box::new(ShowKeys), cx);
        })
        .shortcut(Some(shortcuts::hint(Does::Overview)));
        vec![
            MenuLine::Item(search),
            MenuLine::Item(find),
            MenuLine::Separator,
            MenuLine::Item(sidebar),
            MenuLine::Item(motion),
            MenuLine::Submenu(strings::UNDO_MENU.into(), Rc::from(undo)),
            MenuLine::Separator,
            MenuLine::Submenu(strings::LANGUAGE.into(), Rc::from(languages)),
            MenuLine::Separator,
            MenuLine::Item(keys),
        ]
    }
}
