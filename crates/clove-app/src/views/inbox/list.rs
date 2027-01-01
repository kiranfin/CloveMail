//! The list of mails beside the place where the picked one is read.

use std::{cell::OnceCell, ops::Range};

use clove_core::mail::{Account, FolderRole, Mailbox};
use clove_store::ListedMail;
use gpui_kit::{
    AnyElement, ClickEvent, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, SharedString, Styled as _, Window, base::TestSupportExt as _, div, px, uniform_list,
};
use jiff::ZonedDateTime;

use super::{
    DraggedMails, EmptyWanted, Inbox, Load, Place, date::date_label, drag::dragged_alone,
    folder_glyph, folder_label,
};
use crate::{
    components::{
        ActionButton, ButtonKind, Cascade, LoadingRow, MailLines, MailRow, OpenMenu, PanelHeading,
        Scrolled, address_color, panel, said, state_screen, surface, symbol_glyph,
    },
    strings, theme,
    views::start_page::{kind_glyph, kind_name},
};

/// Width of the list.
const LIST: f32 = 360.;

/// The chosen language's text, or `words` if there are some.
fn or(words: &str, none: strings::Text) -> SharedString {
    if words.is_empty() {
        none.into()
    } else {
        words.to_owned().into()
    }
}

impl Inbox {
    fn row(
        &self,
        mail: &ListedMail,
        account: &Account,
        now: &ZonedDateTime,
        (dragged, words): (DraggedMails, SharedString),
        cursor: bool,
        cx: &mut Context<Self>,
    ) -> MailRow {
        let settings = &account.settings;
        let key = mail.key;
        let sent = self.place.folder().and_then(|f| f.role) == Some(FolderRole::Sent);
        let (sender, person) = if sent {
            let to: Vec<_> = mail.to.iter().map(Mailbox::shown_as).collect();
            let first = to.first().copied().unwrap_or_default();
            let all = format!("{}{}", strings::TO_PREFIX, to.join(", "));
            (all.into(), first)
        } else {
            let from = mail.from.shown_as();
            (or(from, strings::NO_SENDER), from)
        };
        // Where every mail is of one address, its color says nothing.
        let several = self.place.account().is_none() && self.accounts.len() > 1;
        let lines = MailLines {
            sender,
            person: person.to_owned().into(),
            subject: or(&mail.subject, strings::NO_SUBJECT),
            date: date_label(mail.received, now).into(),
            address: settings.name.clone().into(),
            mark: several.then(|| {
                let color = address_color(settings.color, cx);
                (color, symbol_glyph(settings.symbol))
            }),
            folder: self.found_in(key),
        };
        let pick = cx.listener(
            move |this: &mut Self, event: &ClickEvent, window: &mut Window, cx| {
                this.focus.focus(window, cx);
                this.click_row(key, event, cx);
            },
        );
        let number = u64::try_from(key.0).unwrap_or_default();
        let inbox = cx.entity().downgrade();
        let ticked = self.selection.picking;
        let ticked = ticked.then(|| self.selection.contains(key));
        let row = MailRow::new(("mail", number), lines, pick)
            .tickable(ticked)
            .on_menu(move |position, window, cx| {
                // The window is closing if the inbox is gone; then there is nothing to do.
                let _ = inbox.update(cx, |this, cx| this.open_menu(key, position, window, cx));
            })
            .unread(!mail.seen, strings::UNREAD)
            .starred(mail.flagged, strings::STARRED)
            .spam(mail.spam, strings::MARKED_SPAM)
            .selected(self.selection.contains(key), false)
            .ringed(cursor && self.selection.place() == Some(key))
            .carried(dragged, words);
        self.found_row(row, key)
    }

    /// The rows that are on screen.
    fn rows(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let shown = self.rows_shown();
        // The row after the last mail row is the loading one.
        let at_end = self.has_more() && range.end > shown;
        if at_end {
            self.load_more(window, cx);
        }
        let Load::Ready(mails) = &self.load else {
            return Vec::new();
        };
        let mails = mails.clone();
        let now = ZonedDateTime::now();
        let cursor = self.focus.is_focused(window);
        let end = range.end.min(shown);
        let places = self.listed.get(range.start..end).unwrap_or_default();
        let parts = Cascade::of("inbox-rows-in", self.shows, window, cx);
        // Gathered for the first picked row, if one is on screen.
        let picked = OnceCell::new();
        let mut rows = Vec::with_capacity(places.len());
        for mail in places.iter().map(|&i| &mails[i]) {
            let account = self.accounts.iter().find(|a| a.id == mail.account);
            if let Some(account) = account {
                let drag = if self.selection.contains(mail.key) {
                    picked.get_or_init(|| self.dragged_picked()).clone()
                } else {
                    dragged_alone(mail)
                };
                let row = self.row(mail, account, &now, drag, cursor, cx);
                rows.push(parts.part(rows.len(), row).into_any_element());
            }
        }
        if at_end {
            rows.push(LoadingRow::new(strings::LOADING_MORE).into_any_element());
        }
        rows
    }

    pub(super) fn mails(&self, cx: &mut Context<Self>) -> AnyElement {
        let count = self.rows_shown() + usize::from(self.has_more());
        let list = uniform_list("mail-rows", count, cx.processor(Self::rows));
        let list = Scrolled::rows("mail-scroll", list, &self.scroll).size_full();
        div()
            .id("mail-list")
            .test_support()
            .size_full()
            .flex()
            .flex_col()
            .children(self.trouble(cx))
            .children(self.trash_tools(cx))
            .children(self.all_box(cx))
            .child(list.flex_1().min_h_0())
            .into_any_element()
    }

    /// Above the mails of a trash, the button that empties it.
    fn trash_tools(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let folder = self.place.folder()?;
        if folder.role != Some(FolderRole::Trash) {
            return None;
        }
        let account = folder.account;
        let ask = cx.listener(move |_, _, _, cx| cx.emit(EmptyWanted(account)));
        let kind = ButtonKind::SecondaryDanger;
        let button = ActionButton::new("trash-empty", strings::EMPTY_TRASH, kind)
            .small()
            .on_click(ask);
        let row = div().flex_shrink_0().flex().px(px(8.)).pb(px(8.));
        Some(row.child(button).into_any_element())
    }

    fn heading(&self, cx: &mut Context<Self>) -> PanelHeading {
        let muted = theme::current(cx).colors.muted;
        let only = self.place.account();
        let only = self.accounts.iter().find(|a| Some(a.id) == only);
        let place = only.map_or_else(
            || strings::ALL_ADDRESSES.into(),
            |account| SharedString::from(account.settings.name.clone()),
        );
        let place = said(place).min_w_0().truncate().text_color(muted);
        if let Some(search) = &self.search {
            let place = said(strings::IN_ALL_ADDRESSES.get());
            return PanelHeading {
                icon: "search",
                title: Self::result_texts(search).0,
                active: true,
                tools: self.tools(
                    place
                        .min_w_0()
                        .truncate()
                        .text_color(muted)
                        .into_any_element(),
                    cx,
                ),
            };
        }
        let (icon, title) = match &self.place {
            Place::Folder(folder) => (
                folder_glyph(folder.role),
                folder_label(folder.role, &folder.name),
            ),
            Place::Waiting(kind, _) => (kind_glyph(*kind), kind_name(*kind).into()),
            _ => ("inbox", strings::INBOX.into()),
        };
        PanelHeading {
            icon,
            title,
            active: true,
            tools: self.tools(place.into_any_element(), cx),
        }
    }

    /// Where the picked mail is read, or what is to be done with several.
    fn beside(&self, cx: &mut Context<Self>) -> AnyElement {
        let count = self.selection.marked.len();
        if count == 0 {
            return self.reader.clone().into_any_element();
        }
        let clear = cx.listener(|this: &mut Self, _, window, cx| {
            this.focus.focus(window, cx);
            this.clear_selection(cx);
        });
        let clear = ActionButton::new(
            "clear-selection",
            strings::CLEAR_SELECTION,
            ButtonKind::Secondary,
        )
        .on_click(clear);
        let details = [
            strings::SELECTED_HINT.into(),
            strings::SELECTION_KEYS.into(),
        ];
        let heading = match count {
            1 => strings::ONE_SELECTED.get().to_owned(),
            count => format!("{count} {}", strings::SELECTED),
        };
        let screen = state_screen("selection", None, heading, details, vec![clear], cx);
        surface(screen, cx)
    }

    /// How many mails are listed, and how many of them are new.
    fn foot(&self) -> String {
        let Load::Ready(mails) = &self.load else {
            return String::new();
        };
        let unread = self.listed.iter().filter(|&&i| !mails[i].seen).count();
        let count = match self.listed.len() {
            1 => strings::ONE_MAIL.get().to_owned(),
            count => format!("{count} {}", strings::MAILS),
        };
        format!("{count}, {unread} {}", strings::UNREAD_COUNT)
    }
}

impl Render for Inbox {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (body, foot) = if let Some(search) = &self.search {
            (self.results(search, cx), Self::result_texts(search).1)
        } else {
            let body = match self.instead(cx) {
                Some(state) => div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(state)
                    .into_any_element(),
                None => self.mails(cx),
            };
            (body, self.foot())
        };
        let heading = self.heading(cx);
        let body = self.keyboard(body, window, cx);
        let list = panel("inbox-panel", heading, body, foot, cx);
        div()
            .id("inbox-page")
            .test_support()
            .flex_1()
            .min_w_0()
            // Without this a long mail makes the page taller than the window, and nothing scrolls.
            .min_h_0()
            .flex()
            .gap(px(8.))
            .child(div().w(px(LIST)).flex_shrink_0().child(list))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(self.beside(cx)),
            )
            .children(self.menu.as_ref().map(OpenMenu::element))
    }
}
