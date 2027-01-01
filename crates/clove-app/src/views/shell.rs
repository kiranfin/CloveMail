//! The main window: title bar, toolbar, side panel and the page beside it.

mod actions;
mod addresses;
mod answer;
mod areas;
mod compose;
mod contrast;
mod design;
mod dialogs;
mod discard;
mod drafts;
mod expired;
mod folder_look;
mod folder_order;
mod folder_tasks;
mod forward;
mod keys;
mod later;
mod leaving;
mod menus;
mod modals;
mod moving;
mod notifying;
mod outgoing;
mod panel;
mod preferences;
mod quit;
mod rules;
mod searching;
mod send;
mod server_draft;
mod settings;
mod start;
mod tabs;
mod toolbar;
mod updating;
mod view_menu;

use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

pub use actions::*;
use areas::Area;
use clove_core::{Settings, Store, TextSize, UiLanguage, compose::Answer, mail::AccountId};
use clove_store::MailStore;
use clove_sync::{Events, SyncState};
use compose::Writing;
use gpui_kit::{
    AnyElement, AppContext as _, Context, Div, ElementId, Entity, FocusHandle,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _, Subscription,
    Window, div, px,
};

use super::{
    account::AccountDialog,
    day_dialog::DayDialog,
    design::DesignPage,
    drafts::Drafts,
    folder_dialog::FolderDialog,
    folders::Tree,
    inbox::{EmptyWanted, Inbox, MoveAsked, Place, RuleWanted},
    keys_overview::KeysOverview,
    later::Later,
    move_picker::MovePicker,
    outbox::outbox_page,
    reader::forget_opened,
    start_page::StartPage,
};
use crate::{
    accounts::AccountBook,
    components::{
        Appear, OpenMenu, SmoothScroll, TOASTS_LOW, TOASTS_OVER_COMPOSER, title_bar, toast, toasts,
    },
    notifications::Notifier,
    services::Services,
    strings, theme,
};

pub(super) use addresses::Step;
pub(super) use folder_tasks::FolderTask;
use menus::Opened;

/// What stands beside the side panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Start,
    Inbox,
    Later,
    Drafts,
    Outbox,
    Design,
}

/// What was open in the side panel at the last run.
fn opened_before(database: &Path) -> Vec<(AccountId, String)> {
    let opened = MailStore::open(database).and_then(|store| store.opened());
    opened
        .inspect_err(|error| tracing::warn!(%error, "what was open cannot be read"))
        .unwrap_or_default()
}

/// The main window.
pub struct Shell {
    store: Store,
    pub(super) book: AccountBook,
    pub(super) page: Page,
    pub(super) inbox: Entity<Inbox>,
    pub(super) start: Entity<StartPage>,
    pub(super) later: Entity<Later>,
    drafts: Entity<Drafts>,
    /// The address whose drafts are shown, `None` for all.
    pub(super) drafts_of: Option<AccountId>,
    pub(super) tree: Tree,
    /// The menu of an address, while it is open.
    address_menu: Option<OpenMenu>,
    /// The dialog of an address, while it is open.
    dialog: Option<(Entity<AccountDialog>, Subscription)>,
    /// The dialog of a folder, while it is open.
    folder_dialog: Option<(Entity<FolderDialog>, Subscription)>,
    rules: rules::Rules,
    /// The page that changes the look, once it was opened.
    design: Option<(Entity<DesignPage>, Subscription)>,
    options: settings::Options,
    /// The search for a newer version and its dialog.
    updating: updating::Updating,
    /// The calendar, while it is open.
    day_dialog: Option<(Entity<DayDialog>, Subscription)>,
    /// The page of all keys, while it is open.
    overview: Option<(Entity<KeysOverview>, Subscription)>,
    /// What F6 goes through.
    areas: areas::Areas,
    /// The search for a folder, while it is open.
    picker: Option<(Entity<MovePicker>, Subscription)>,
    settings: Settings,
    /// The dialogs that just closed, while they fade.
    leaving: leaving::Leaving,
    /// Tells Windows of new mails.
    notifier: Entity<Notifier>,
    /// What Windows speaks, for the choice that follows it.
    system: UiLanguage,
    /// Where the keyboard is while it is nowhere in particular, so that shortcuts work.
    focus: FocusHandle,
    opened: Opened,
    /// Something went wrong that the user has to know.
    trouble: Option<strings::Text>,
    arrived: notifying::Arrived,
    asked: contrast::Asked,
    pub(super) database: PathBuf,
    writing: Writing,
    outbox: outgoing::Outbox,
    /// The question before a mail goes out, while it is asked.
    sending: Option<send::SendAnyway>,
    /// A quit that waits for an answer or for the server.
    quit: Option<(quit::Quit, FocusHandle)>,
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
        let focus = Self::take_focus(window, cx);
        let asked = contrast::Asked::follow(services.ask_windows, window, cx);
        let (settings, trouble) = preferences::read(&store);
        let news = services.servers.events();
        let database = services.database.clone();
        Self::clear_leftovers(&database);
        let recovered = services.servers.held_back() > 0;
        let servers = Arc::clone(&services.servers);
        let (start, later) = Self::make_start_and_later(database.clone(), window, cx);
        let drafts = Self::make_drafts(database.clone(), &servers, window, cx);
        let inbox = cx.new(|cx| Inbox::new(database.clone(), servers, cx));
        Self::hear_inbox(&inbox, window, cx);
        let notifier = Self::make_notifier(database, &services.servers, window, cx);
        let mut book = AccountBook::open(&services.database, services.servers);
        book.watch_all();
        let updating = Self::make_updating(services.updates, &services.database, window, cx);
        let tree = Tree::new(opened_before(&services.database), cx);
        let mut this = Self {
            store,
            book,
            page: Page::Start,
            inbox,
            start,
            later,
            drafts,
            drafts_of: None,
            tree,
            address_menu: None,
            dialog: None,
            folder_dialog: None,
            day_dialog: None,
            overview: None,
            areas: areas::Areas::new(cx),
            picker: None,
            rules: rules::Rules::default(),
            design: None,
            options: settings::Options::default(),
            updating,
            settings,
            leaving: leaving::Leaving::default(),
            notifier,
            system,
            focus,
            opened: Opened::default(),
            trouble,
            arrived: notifying::Arrived::default(),
            asked,
            database: services.database,
            writing: Writing::default(),
            outbox: outgoing::Outbox::new(recovered, cx),
            sending: None,
            quit: None,
            _quitting: Self::save_on_quit(cx),
        };
        this.begin(news, window, cx);
        this
    }

    /// What the window does once all of it is there.
    fn begin(&mut self, news: Option<Events>, window: &mut Window, cx: &mut Context<Self>) {
        self.follow_settings(cx);
        self.inform_inbox(cx);
        self.reload_drafts(cx);
        self.look_at_outbox(window, cx);
        Self::listen(news, cx);
        preferences::remember_window_on_close(window, cx);
        self.focus_start(window, cx);
        self.check_database(cx);
        self.check_at_start(cx);
    }

    /// The keyboard for the window as a whole. What had it may be gone later, such as a
    /// closed menu; shortcuts must go on.
    fn take_focus(window: &mut Window, cx: &mut Context<Self>) -> FocusHandle {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        cx.on_focus_lost(window, Self::give_back).detach();
        focus
    }

    /// Looks through the whole database beside everything else: damage deep inside it does not
    /// show when it is opened.
    fn check_database(&self, cx: &mut Context<Self>) {
        let database = self.database.clone();
        let check = cx.background_spawn(async move { clove_store::is_damaged(&database) });
        cx.spawn(async move |shell, cx| {
            if !check.await {
                return;
            }
            tracing::warn!("the database is damaged");
            // The window is closing if the shell is gone.
            let _ = shell.update(cx, |this, cx| {
                this.book.note_damaged();
                this.inform_inbox(cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn rebuild_database(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match clove_store::ask_rebuild(&self.database) {
            Ok(()) => self.quit_from_menu(window, cx),
            Err(error) => {
                tracing::warn!(%error, "the rebuild cannot be noted");
                self.tell(strings::ACTION_FAILED, cx);
            }
        }
    }

    /// Removes what an earlier run left on the disk.
    fn clear_leftovers(database: &Path) {
        forget_opened(database);
        // No draft is open yet, so every file without a saved draft is left over.
        if let Err(error) = MailStore::open(database).and_then(|store| store.sweep_files()) {
            tracing::warn!(%error, "old files of drafts stay");
        }
    }

    /// Follows the list and opens what it asks the window for.
    fn hear_inbox(inbox: &Entity<Inbox>, window: &mut Window, cx: &mut Context<Self>) {
        // The side panel shows the numbers of the inbox, and an open dialog its folders.
        cx.observe(inbox, |this, _, cx| {
            this.inform_folders(cx);
            cx.notify();
        })
        .detach();
        cx.subscribe_in(inbox, window, |this, _, asked: &RuleWanted, window, cx| {
            this.rule_from_mail(asked.0, window, cx);
        })
        .detach();
        cx.subscribe_in(inbox, window, |this, _, asked: &EmptyWanted, window, cx| {
            this.empty_trash(asked.0, window, cx);
        })
        .detach();
        cx.subscribe_in(inbox, window, |this, _, asked: &MoveAsked, window, cx| {
            this.ask_folder(asked.0.clone(), window, cx);
        })
        .detach();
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
                    shell.look_for_news(event.state, cx);
                    if event.state == SyncState::FoldersChanged {
                        shell.say_emptying_stopped(event.account, cx);
                    }
                    // The drafts folder may hold something new, or something less.
                    if matches!(event.state, SyncState::UpToDate { .. }) {
                        shell.reload_drafts(cx);
                        // The rules may have run.
                        shell.reload_rules(cx);
                    }
                    cx.notify();
                });
                if noted.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// Hands the start page and the inbox what they show of the addresses.
    fn inform_inbox(&self, cx: &mut Context<Self>) {
        let book = &self.book;
        self.start.update(cx, |start, cx| start.follow(book, cx));
        self.later.update(cx, |later, cx| later.follow(book, cx));
        self.inbox.update(cx, |inbox, cx| inbox.follow(book, cx));
        self.drafts
            .update(cx, |drafts, cx| drafts.follow(book.accounts(), cx));
        self.inform_settings(cx);
    }

    /// Shows the drafts of all addresses, or of one.
    pub(super) fn show_drafts(&mut self, only: Option<AccountId>, cx: &mut Context<Self>) {
        self.go_to(Page::Drafts);
        self.drafts_of = only;
        self.drafts.update(cx, |drafts, cx| drafts.show(only, cx));
        cx.notify();
    }

    /// Shows the inbox of all addresses, or of one.
    pub(super) fn show_inbox(&mut self, only: Option<AccountId>, cx: &mut Context<Self>) {
        self.show_mails(only.map_or(Place::All, Place::Address), cx);
    }

    /// Shows the list of the mails at `place`.
    pub(super) fn show_mails(&mut self, place: Place, cx: &mut Context<Self>) {
        self.go_to(Page::Inbox);
        self.inbox.update(cx, |inbox, cx| inbox.show(place, cx));
        cx.notify();
    }

    /// The page, below what has to be said on every page.
    fn beside_panel(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(8.))
            .children(self.expired_notices(cx))
            .children(self.contrast_offer(cx))
            .child(self.page(cx))
    }

    /// The page on screen, which fades in when it takes the place of another.
    fn page(&self, cx: &mut Context<Self>) -> Appear {
        let (id, from) = match self.writing.composer() {
            Some(composer) => (ElementId::from(("composer-in", composer.entity_id())), 60.),
            None => (
                ElementId::NamedInteger("page-in".into(), self.page as u64),
                20.,
            ),
        };
        let frame = div().flex_1().min_w_0().min_h_0().flex().flex_col();
        Appear::new(id, frame.child(self.shown_page(cx))).rising(from)
    }

    fn shown_page(&self, cx: &mut Context<Self>) -> AnyElement {
        if let Some(composer) = self.writing.composer() {
            return composer.clone().into_any_element();
        }
        match self.page {
            Page::Start => self.start.clone().into_any_element(),
            Page::Inbox => self.inbox.clone().into_any_element(),
            Page::Later => self.later.clone().into_any_element(),
            Page::Drafts => self.drafts.clone().into_any_element(),
            Page::Design => match &self.design {
                Some((page, _)) => page.clone().into_any_element(),
                None => div().into_any_element(),
            },
            Page::Outbox => {
                let known = self.outbox.mails.is_some();
                let mails = known.then(|| self.outbox.pending().collect());
                let now = self.outbox.clock.now(cx);
                outbox_page(mails, self.book.accounts(), now, cx)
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

impl Shell {
    /// The side panel and the page beside it, each an area of its own for F6.
    fn body(&self, panel: impl IntoElement, beside: AnyElement) -> Div {
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .gap(px(8.))
            .px(px(8.))
            .pb(px(8.))
            .child(self.areas.hold(Area::Panel, panel.into_any_element()))
            .child(self.areas.hold(Area::Page, beside))
    }

    /// The element the whole window is in, which hears what keys and menus ask for.
    fn actions(cx: &mut Context<Self>) -> Div {
        Self::key_actions(div(), cx)
            .on_action(cx.listener(Self::toggle_sidebar))
            .on_action(cx.listener(|this: &mut Self, _: &MailBigger, _, cx| {
                this.set_mail_text(TextSize::bigger, cx);
            }))
            .on_action(cx.listener(|this: &mut Self, _: &MailSmaller, _, cx| {
                this.set_mail_text(TextSize::smaller, cx);
            }))
            .on_action(cx.listener(|this: &mut Self, _: &MailNormal, _, cx| {
                this.set_mail_text(|_| TextSize::default(), cx);
            }))
            .on_action(cx.listener(Self::move_picked))
            .on_action(cx.listener(Self::show_rules_of_shown))
            .on_action(cx.listener(Self::show_settings_by_key))
            .on_action(cx.listener(|this, _: &SearchMails, window, cx| {
                this.open_search(window, cx);
            }))
            .on_action(cx.listener(|this, _: &FindInMail, window, cx| {
                this.find_in_mail(window, cx);
            }))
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
            .on_action(cx.listener(|this, _: &RebuildDatabase, window, cx| {
                this.rebuild_database(window, cx);
            }))
            .on_action(cx.listener(|this, _: &SendMail, window, cx| {
                this.send_front(window, cx);
            }))
            .on_action(cx.listener(|this, _: &CloseTab, window, cx| {
                this.close_front(window, cx);
            }))
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.follow_updates(window, cx);
        let dialogs = self.dialogs(window, cx);
        let tabs = self.tabs(cx);
        let bar = title_bar(self.menu_titles(cx), tabs, cx);
        let questions = [
            self.discard_question(cx),
            self.take_over_question(cx),
            self.send_question(cx),
            self.quit_question(cx),
        ];
        let (moved, leaving) = (self.moved_toast(cx), self.outbox_toast(cx));
        let left = self.start_toast(cx);
        let tools = self.toolbar(cx);
        let panel = self.side_panel(window, cx);
        let beside = self.beside_panel(cx).into_any_element();
        let body = self.body(panel, beside);
        let title = self.areas.hold(Area::Title, bar);
        let tools = self.areas.hold(Area::Tools, tools);
        let root = Self::actions(cx);
        let c = &theme::current(cx).colors;
        let typeface = theme::current(cx).appearance.typeface;
        let notice = self.trouble.map(|text| toast("trouble", text, None));
        let note = self
            .writing
            .note
            .map(|text| toast("draft-note", text, None));
        // The persistent ones would otherwise cover the buttons below the text of a mail.
        let above = match self.writing.composer() {
            Some(_) => TOASTS_OVER_COMPOSER,
            None => TOASTS_LOW,
        };
        let toasts = toasts(
            [notice, note, moved, left, leaving].into_iter().flatten(),
            above,
        );
        let content = root
            .id("shell")
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(c.bg)
            .text_color(c.text)
            .text_size(px(13.))
            .line_height(px(19.))
            .font_family(typeface.interface_family())
            .child(title)
            .child(tools)
            .child(body)
            .children(self.address_menu.as_ref().map(OpenMenu::element))
            .children(dialogs)
            .children(questions.into_iter().flatten())
            .child(toasts)
            .children(self.arrived.element());
        SmoothScroll::new(content)
    }
}
