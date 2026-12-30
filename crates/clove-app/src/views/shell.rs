//! The main window: title bar, toolbar, side panel and the page beside it.

mod addresses;
mod answer;
mod compose;
mod discard;
mod menus;
mod preferences;
mod tabs;
mod toolbar;

use std::{path::PathBuf, sync::Arc};

use clove_core::{Settings, Store, UiLanguage, compose::Answer, mail::AccountId};
use clove_sync::Events;
use compose::Writing;
use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, Styled as _, Subscription, Window, actions, div, px,
};

use super::{
    account::AccountDialog, drafts::drafts_page, inbox::Inbox, reader::forget_originals,
    side_panel, start_page,
};
use crate::{
    accounts::AccountBook,
    components::{OpenMenu, SmoothScroll, title_bar, toast},
    services::Services,
    strings, theme,
};

actions!(
    clove,
    [
        /// Folds the side panel to its icons, or unfolds it.
        ToggleSidebar,
        /// Opens the dialog for a new address.
        AddAddress,
        /// Writes a new mail.
        NewMail,
        /// Replies to the sender of the picked mail.
        Reply,
        /// Replies to everyone of the picked mail.
        ReplyAll,
        /// Forwards the picked mail.
        Forward,
        /// Closes the draft on screen.
        CloseTab,
        /// Never offers the marked recipient suggestion again.
        ForgetSuggestion
    ]
);

use menus::Opened;

/// What stands beside the side panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Start,
    Inbox,
    Drafts,
}

/// The main window.
pub struct Shell {
    store: Store,
    book: AccountBook,
    page: Page,
    inbox: Entity<Inbox>,
    /// The menu of an address, while it is open.
    address_menu: Option<OpenMenu>,
    /// The dialog of an address, while it is open.
    dialog: Option<(Entity<AccountDialog>, Subscription)>,
    settings: Settings,
    /// What Windows speaks, for the choice that follows it.
    system: UiLanguage,
    /// Where the keyboard is while it is nowhere in particular, so that shortcuts work.
    focus: FocusHandle,
    opened: Opened,
    /// Something went wrong that the user has to know.
    trouble: Option<strings::Text>,
    database: PathBuf,
    writing: Writing,
    _quitting: Subscription,
}

impl Shell {
    /// The window on the data folder of `store` with the mails and servers of `services`, on
    /// a Windows that speaks `system`.
    pub fn new(
        store: Store,
        services: Services,
        system: UiLanguage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        // What had the keyboard may be gone, such as a closed menu; shortcuts must go on.
        cx.on_focus_lost(window, |this, window, cx| this.focus.focus(window, cx))
            .detach();
        let (settings, trouble) = preferences::read(&store);
        let news = services.servers.events();
        let database = services.database.clone();
        forget_originals(&database);
        let servers = Arc::clone(&services.servers);
        let inbox = cx.new(|cx| Inbox::new(database, servers, cx));
        // "Exit" in the menu closes no window first.
        let quitting = cx.on_app_quit(|this, cx| {
            this.save_drafts(cx);
            async {}
        });
        // The side panel shows the numbers of the inbox.
        cx.observe(&inbox, |_, _, cx| cx.notify()).detach();
        let mut book = AccountBook::open(&services.database, services.servers);
        book.watch_all();
        let mut this = Self {
            store,
            book,
            page: Page::Start,
            inbox,
            address_menu: None,
            dialog: None,
            settings,
            system,
            focus,
            opened: Opened::default(),
            trouble,
            database: services.database,
            writing: Writing::default(),
            _quitting: quitting,
        };
        this.follow_settings(cx);
        this.inform_inbox(cx);
        this.reload_drafts(cx);
        Self::listen(news, cx);
        preferences::remember_window_on_close(window, cx);
        this
    }

    /// Takes in the news of the sync as long as the window lives.
    fn listen(news: Option<Events>, cx: &mut Context<Self>) {
        let Some(mut news) = news else {
            return;
        };
        cx.spawn(async move |shell, cx| {
            while let Some(event) = news.recv().await {
                let noted = shell.update(cx, |shell, cx| {
                    shell.book.note(event);
                    shell.inform_inbox(cx);
                    cx.notify();
                });
                if noted.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// Hands the inbox what it shows of the addresses.
    fn inform_inbox(&self, cx: &mut Context<Self>) {
        let book = &self.book;
        self.inbox.update(cx, |inbox, cx| inbox.follow(book, cx));
    }

    pub(super) fn show_start(&mut self, cx: &mut Context<Self>) {
        self.page = Page::Start;
        self.writing.leave();
        cx.notify();
    }

    pub(super) fn show_drafts(&mut self, cx: &mut Context<Self>) {
        self.page = Page::Drafts;
        self.writing.leave();
        self.reload_drafts(cx);
    }

    /// Shows the inbox of all addresses, or of one.
    pub(super) fn show_inbox(&mut self, only: Option<AccountId>, cx: &mut Context<Self>) {
        self.page = Page::Inbox;
        self.writing.leave();
        self.inbox.update(cx, |inbox, cx| inbox.show(only, cx));
        cx.notify();
    }

    fn side_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let inbox = self.inbox.read(cx);
        let accounts = self.book.accounts().to_vec();
        let only = inbox.only();
        let unread = accounts.iter().map(|a| inbox.unread(a.id)).collect();
        let shown = side_panel::Shown {
            narrow: self.settings.sidebar_narrow,
            accounts: &accounts,
            known: self.book.broken().is_none(),
            page: self.page,
            only,
            unread,
            drafts: self.writing.drafts.as_ref().map_or(0, Vec::len),
            composing: self.writing.composer().is_some(),
        };
        side_panel::side_panel(&shown, cx)
    }

    fn page(&self, cx: &mut Context<Self>) -> AnyElement {
        if let Some(composer) = self.writing.composer() {
            return composer.clone().into_any_element();
        }
        match self.page {
            Page::Start => start_page::start_page(self.settings.appearance.scene, &self.book, cx),
            Page::Inbox => self.inbox.clone().into_any_element(),
            Page::Drafts => {
                let drafts = self.writing.drafts.as_deref();
                drafts_page(drafts, self.book.accounts(), cx)
            }
        }
    }

    /// The added addresses.
    #[must_use]
    pub fn book(&self) -> &AccountBook {
        &self.book
    }

    /// The settings as they are now.
    #[must_use]
    pub fn settings(&self) -> &Settings {
        &self.settings
    }
}

impl Render for Shell {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tabs = self.tabs(cx);
        let bar = title_bar(self.menu_titles(cx), tabs, cx);
        let question = self.discard_question(cx);
        let tools = self.toolbar(cx);
        let body = div()
            .flex_1()
            .min_h_0()
            .flex()
            .gap(px(8.))
            .px(px(8.))
            .pb(px(8.))
            .child(self.side_panel(cx))
            .child(self.page(cx));
        let c = &theme::current(cx).colors;
        let typeface = theme::current(cx).appearance.typeface;
        let notice = self.trouble.map(|text| toast("trouble", text, None, cx));
        let note = self
            .writing
            .note
            .map(|text| toast("draft-note", text, None, cx));
        let content = div()
            .id("shell")
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::toggle_sidebar))
            .on_action(cx.listener(|this, _: &AddAddress, window, cx| {
                this.open_address(None, window, cx);
            }))
            .on_action(cx.listener(|this, _: &NewMail, window, cx| {
                this.new_mail(window, cx);
            }))
            .on_action(cx.listener(|this, _: &Reply, window, cx| {
                this.answer_picked(Answer::Reply, window, cx);
            }))
            .on_action(cx.listener(|this, _: &ReplyAll, window, cx| {
                this.answer_picked(Answer::ReplyAll, window, cx);
            }))
            .on_action(cx.listener(|this, _: &Forward, window, cx| {
                this.answer_picked(Answer::Forward, window, cx);
            }))
            .on_action(cx.listener(|this, _: &CloseTab, window, cx| {
                this.close_front(window, cx);
            }))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(c.bg)
            .text_color(c.text)
            .text_size(px(13.))
            .line_height(px(19.))
            .font_family(typeface.interface_family())
            .child(bar)
            .child(tools)
            .child(body)
            .children(notice)
            .children(note)
            .children(question)
            .children(self.address_menu.as_ref().map(OpenMenu::element))
            .children(self.dialog.as_ref().map(|(dialog, _)| dialog.clone()));
        SmoothScroll::new(content)
    }
}
