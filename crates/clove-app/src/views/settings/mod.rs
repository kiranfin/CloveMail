//! The settings: a modal with the sections at the left, the picked one beside them. The window
//! keeps the settings and does what the page asks for.

mod about;
mod draw;
mod general;
mod notifications;
mod senders;
mod spam;
mod trash;
mod updates;

use std::path::PathBuf;

use clove_core::{
    LanguageChoice, Settings, UndoWindow,
    importance::Choice,
    mail::{Account, AccountId},
    notify::Notifications,
};
use gpui_kit::{
    App, AppContext as _, Context, Entity, EventEmitter, FocusHandle, Focusable, Subscription,
    Window,
};
use spam::{SpamChanged, SpamSettings};
use trash::{EmptyNow, TrashSettings};

use crate::{
    accounts::{AccountBook, Broken},
    components::OpenMenu,
    updates::Updates,
};

/// One part of the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Section {
    Addresses,
    Reading,
    Writing,
    Rules,
    Trash,
    Notifications,
    Start,
    Language,
    Updates,
    About,
}

/// What the page asks the window for.
pub(crate) enum SettingsAsk {
    AddAddress,
    EditAddress(AccountId),
    Rules(AccountId),
    Undo(UndoWindow),
    Language(LanguageChoice),
    Motion,
    Glance,
    /// Whether pictures from the web load without a click, the other way round.
    Pictures,
    Notify(Notifications),
    /// Marks or mails may look different now.
    SpamChanged,
    /// Empty the trash of an address, after asking.
    EmptyTrash(AccountId),
    /// Whether to look for a newer version at the start, the other way round.
    CheckAtStart,
    /// Look for a newer version now.
    CheckNow,
    /// Open the dialog about the version that was found.
    ShowUpdate,
    Close,
}

/// The page, as long as it was opened once.
pub(crate) struct SettingsPage {
    database: PathBuf,
    settings: Settings,
    accounts: Vec<Account>,
    broken: Option<Broken>,
    section: Section,
    /// What was said about senders; `None` if it cannot be read.
    senders: Option<Vec<(String, Choice)>>,
    /// The last change of a sender was not saved.
    not_saved: bool,
    spam: Entity<SpamSettings>,
    _spam_changes: Subscription,
    trash: Entity<TrashSettings>,
    _empty_asks: Subscription,
    updates: Entity<Updates>,
    /// The menu of hours of the quiet time, while it is open.
    menu: Option<OpenMenu>,
    /// Where the keyboard starts, so that Tab goes through the page.
    focus: FocusHandle,
}

impl EventEmitter<SettingsAsk> for SettingsPage {}

impl SettingsPage {
    pub(crate) fn new(
        database: PathBuf,
        settings: Settings,
        book: &AccountBook,
        updates: Entity<Updates>,
        cx: &mut Context<Self>,
    ) -> Self {
        let accounts = book.accounts().to_vec();
        let spam = cx.new(|_| SpamSettings::new(database.clone(), accounts.clone()));
        let changes = cx.subscribe(&spam, |_, _, _: &SpamChanged, cx| {
            cx.emit(SettingsAsk::SpamChanged);
        });
        let trash = cx.new(|_| TrashSettings::new(database.clone(), accounts.clone()));
        let asks = cx.subscribe(&trash, |_, _, &EmptyNow(account), cx| {
            cx.emit(SettingsAsk::EmptyTrash(account));
        });
        cx.observe(&updates, |_, _, cx| cx.notify()).detach();
        Self {
            database,
            settings,
            accounts,
            broken: book.broken(),
            section: Section::Addresses,
            senders: None,
            not_saved: false,
            spam,
            _spam_changes: changes,
            trash,
            _empty_asks: asks,
            updates,
            menu: None,
            focus: cx.focus_handle(),
        }
    }

    /// Takes over the settings and addresses as they are now.
    pub(crate) fn follow(
        &mut self,
        settings: &Settings,
        book: &AccountBook,
        cx: &mut Context<Self>,
    ) {
        self.settings = settings.clone();
        // This is asked for on every news of the sync, the database only when it has to be.
        if self.accounts != book.accounts() {
            self.accounts = book.accounts().to_vec();
            let accounts = self.accounts.clone();
            self.spam.update(cx, |spam, cx| spam.follow(accounts, cx));
        }
        self.broken = book.broken();
        // A sync may have found the trash, or another one.
        if self.section == Section::Trash {
            let accounts = self.accounts.clone();
            self.trash
                .update(cx, |trash, cx| trash.follow(accounts, cx));
        }
        cx.notify();
    }

    /// Shows a section with what the database says now.
    pub(crate) fn show(&mut self, section: Section, cx: &mut Context<Self>) {
        self.section = section;
        self.not_saved = false;
        self.menu = None;
        match section {
            Section::Rules => self.spam.update(cx, SpamSettings::look_again),
            Section::Start => self.read_senders(),
            Section::Trash => {
                let accounts = self.accounts.clone();
                self.trash.update(cx, |trash, cx| {
                    trash.follow(accounts, cx);
                    trash.show(cx);
                });
            }
            Section::Addresses
            | Section::Reading
            | Section::Writing
            | Section::Notifications
            | Section::Language
            | Section::Updates
            | Section::About => {}
        }
        cx.notify();
    }

    /// Puts the keyboard at the start of the page.
    pub(crate) fn take_keys(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
    }

    pub(crate) fn section(&self) -> Section {
        self.section
    }
}

impl Focusable for SettingsPage {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
