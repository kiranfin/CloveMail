//! The settings: a modal with the sections at the left, the picked one beside them. The window
//! keeps the settings and does what the page asks for.

mod draw;
mod general;
mod notifications;
mod senders;
mod spam;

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

use crate::{
    accounts::{AccountBook, Broken},
    components::OpenMenu,
};

/// One part of the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Section {
    Addresses,
    Reading,
    Writing,
    Rules,
    Notifications,
    Start,
    Language,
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
    Notify(Notifications),
    /// Marks or mails may look different now.
    SpamChanged,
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
        cx: &mut Context<Self>,
    ) -> Self {
        let accounts = book.accounts().to_vec();
        let spam = cx.new(|_| SpamSettings::new(database.clone(), accounts.clone()));
        let changes = cx.subscribe(&spam, |_, _, _: &SpamChanged, cx| {
            cx.emit(SettingsAsk::SpamChanged);
        });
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
            Section::Addresses
            | Section::Reading
            | Section::Writing
            | Section::Notifications
            | Section::Language => {}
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
