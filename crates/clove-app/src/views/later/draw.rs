//! The page "Tomorrow and later": the waiting mails under their days.

use clove_core::snooze::{Group, group};
use clove_store::Snoozed;
use gpui_kit::{
    AnyElement, App, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, Styled as _, Window, base::TestSupportExt as _, div, px,
};
use jiff::ZonedDateTime;

use super::Later;
use crate::{
    components::{ActionButton, ButtonKind, LaterRow, Scrolled, address_mark, notice, said},
    strings, theme,
    views::start_page::{local, words::until_words},
};

fn heading(group: Group) -> strings::Text {
    match group {
        Group::Today => strings::LATER_TODAY,
        Group::Tomorrow => strings::TOMORROW,
        Group::ThisWeek => strings::LATER_THIS_WEEK,
        Group::NextWeek => strings::NEXT_WEEK,
        Group::Later => strings::LATER_AFTER,
    }
}

impl Later {
    fn row(&self, mail: &Snoozed, now: &ZonedDateTime, cx: &mut Context<Self>) -> Option<LaterRow> {
        let account = self.accounts.iter().find(|a| a.id == mail.account)?;
        let settings = &account.settings;
        let number = u64::try_from(mail.key.0).unwrap_or_default();
        let sender = match mail.from.shown_as() {
            "" => strings::NO_SENDER.get(),
            sender => sender,
        };
        let subject = match mail.subject.as_str() {
            "" => strings::NO_SUBJECT.get(),
            subject => subject,
        };
        let key = mail.key;
        let back = cx.listener(move |this: &mut Self, _, _, cx| this.bring_back(key, cx));
        let back = ActionButton::new(
            ("bring-back", number),
            strings::BRING_BACK.get(),
            ButtonKind::Secondary,
        )
        .on_click(back);
        Some(LaterRow::new(
            ("later", number),
            address_mark(settings.symbol, settings.color, cx),
            (sender.to_owned(), subject.to_owned()),
            until_words(&local(mail.until), now),
            back,
        ))
    }

    fn list(&self, mails: &[Snoozed], cx: &mut Context<Self>) -> AnyElement {
        let now = local(self.clock.now(cx));
        let muted = theme::current(cx).colors.muted;
        let mut lines: Vec<AnyElement> = Vec::new();
        let mut last = None;
        for mail in mails {
            let under = group(local(mail.until).date(), now.date());
            if last != Some(under) {
                last = Some(under);
                let title = said(heading(under).get())
                    .px(px(12.))
                    .pt(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(muted);
                lines.push(title.into_any_element());
            }
            lines.extend(self.row(mail, &now, cx).map(IntoElement::into_any_element));
        }
        let column = div().flex().flex_col().px(px(12.)).children(lines);
        Scrolled::column("later-scroll", column)
            .flex_1()
            .min_h_0()
            .into_any_element()
    }

    fn content(&self, cx: &mut Context<Self>) -> AnyElement {
        match self.mails.as_deref() {
            None if self.failed => notice(strings::LATER_FAILED, true, None, cx),
            None => notice(strings::LATER_LOADING, false, None, cx),
            Some([]) => notice(strings::NOTHING_LATER, false, None, cx),
            Some(mails) => self.list(mails, cx),
        }
    }

    fn header(&self, cx: &App) -> impl IntoElement {
        let c = &theme::current(cx).colors;
        let failed = (self.failed && self.mails.is_some())
            .then(|| said(strings::ACTION_FAILED.get()).text_color(c.bad));
        div()
            .flex_shrink_0()
            .px(px(24.))
            .pt(px(28.))
            .pb(px(8.))
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                said(strings::LATER.get())
                    .text_size(px(24.))
                    .line_height(px(30.))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(said(strings::LATER_NOTE.get()).text_color(c.muted))
            .children(failed)
    }
}

impl Render for Later {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.content(cx);
        let header = self.header(cx);
        let theme = theme::current(cx);
        div()
            .id("later-page")
            .test_support()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(px(theme.radii.panel))
            .bg(theme.colors.panel)
            .child(header)
            .child(content)
    }
}
