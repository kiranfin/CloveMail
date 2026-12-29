//! The list of mails beside the place where the picked one is read.

use std::ops::Range;

use clove_core::mail::{Account, MessageKey};
use clove_store::ListedMail;
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    SharedString, Styled as _, Window, base::TestSupportExt as _, div, px, uniform_list,
};
use jiff::ZonedDateTime;

use super::{Inbox, Load, date::date_label};
use crate::{
    components::{
        MailLines, MailRow, PanelHeading, Scrolled, address_color, address_mark, icon, panel, said,
        state_screen,
    },
    strings, theme,
};

/// Width of the list.
const LIST: f32 = 340.;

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
        cursor: bool,
        cx: &mut Context<Self>,
    ) -> MailRow {
        let settings = &account.settings;
        let key = mail.key;
        let lines = MailLines {
            sender: or(mail.from.shown_as(), strings::NO_SENDER),
            subject: or(&mail.subject, strings::NO_SUBJECT),
            date: date_label(mail.received, now).into(),
            address: settings.name.clone().into(),
            color: address_color(settings.color, cx),
        };
        let mark = address_mark(settings.symbol, settings.color, cx);
        let pick = cx.listener(move |this: &mut Self, _, window: &mut Window, cx| {
            this.pick(key, window, cx);
        });
        let number = u64::try_from(key.0).unwrap_or_default();
        MailRow::new(("mail", number), mark, lines, pick)
            .unread(!mail.seen, strings::UNREAD)
            .selected(self.selected == Some(key), cursor)
    }

    fn pick(&mut self, key: MessageKey, window: &mut Window, cx: &mut Context<Self>) {
        self.selected = Some(key);
        self.focus.focus(window, cx);
        cx.notify();
    }

    /// The rows that are on screen.
    fn rows(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let Load::Ready(mails) = &self.load else {
            return Vec::new();
        };
        let mails = mails.clone();
        let now = ZonedDateTime::now();
        let cursor = self.focus.is_focused(window);
        let places = self.listed.get(range).unwrap_or_default();
        let mut rows = Vec::with_capacity(places.len());
        for mail in places.iter().map(|&i| &mails[i]) {
            let account = self.accounts.iter().find(|a| a.id == mail.account);
            if let Some(account) = account {
                let row = self.row(mail, account, &now, cursor, cx);
                rows.push(row.into_any_element());
            }
        }
        rows
    }

    fn mails(&self, cx: &mut Context<Self>) -> AnyElement {
        let count = self.listed.len();
        let list = uniform_list("mail-rows", count, cx.processor(Self::rows));
        let list = Scrolled::rows("mail-scroll", list, &self.scroll).size_full();
        div()
            .id("mail-list")
            .test_support()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .size_full()
            .flex()
            .flex_col()
            .children(self.trouble(cx))
            .child(list.flex_1().min_h_0())
            .into_any_element()
    }

    fn heading(&self, cx: &Context<Self>) -> PanelHeading {
        let muted = theme::current(cx).colors.muted;
        let only = self.accounts.iter().find(|a| Some(a.id) == self.only);
        let place = only.map_or_else(
            || strings::ALL_ADDRESSES.into(),
            |account| SharedString::from(account.settings.name.clone()),
        );
        let place = said(place).min_w_0().truncate().text_color(muted);
        PanelHeading {
            icon: "inbox",
            title: strings::INBOX.into(),
            active: true,
            tools: vec![place.into_any_element()],
        }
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

    fn reader(&self, cx: &Context<Self>) -> AnyElement {
        let theme = theme::current(cx);
        let muted = theme.colors.muted;
        let sign = icon("inbox", muted).size(px(40.)).into_any_element();
        let (id, heading) = match self.selected {
            None => ("reader-none", strings::PICK_A_MAIL),
            Some(_) => ("reader-later", strings::NO_READER_YET),
        };
        let none = Vec::<SharedString>::new();
        let message = state_screen(id, Some(sign), heading, none, Vec::new(), cx);
        div()
            .id("reader")
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .rounded(px(theme.radii.panel))
            .bg(theme.colors.panel)
            .child(message)
            .into_any_element()
    }
}

impl Render for Inbox {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.instead(cx) {
            Some(state) => div()
                .size_full()
                .flex()
                .flex_col()
                .child(state)
                .into_any_element(),
            None => self.mails(cx),
        };
        let heading = self.heading(cx);
        let list = panel("inbox-panel", heading, body, self.foot(), cx);
        div()
            .id("inbox-page")
            .test_support()
            .flex_1()
            .min_w_0()
            .flex()
            .gap(px(8.))
            .child(div().w(px(LIST)).flex_shrink_0().child(list))
            .child(self.reader(cx))
    }
}
