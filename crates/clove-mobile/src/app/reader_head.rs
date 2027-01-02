//! The head of the reader: the way back and to the neighbors, the subject and who wrote.

use clove_core::shown_line;
use clove_flow::dates::long_date;
use clove_ui::{
    components::{
        marked_each,
        phone::{round_button, sp},
        sized_avatar,
    },
    strings, theme,
};
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, Window, base::TestSupportExt as _, div, px,
};
use jiff::ZonedDateTime;

use super::{Phone, opened::Shown};
use crate::nav::Page;

impl Phone {
    pub(super) fn reader_top(key: i64, cx: &mut Context<Self>) -> AnyElement {
        let back = Self::tap(cx, |this, window, cx| {
            this.back(window, cx);
        });
        let step = |cx: &mut Context<Self>, by: isize| {
            Self::tap(cx, move |this, window, cx| {
                this.neighbor(key, by, window, cx);
            })
        };
        let pill = clove_ui::components::phone::pill(cx)
            .child(round_button(
                "previous",
                "up",
                strings::PHONE_PREVIOUS,
                44.,
                false,
                step(cx, -1),
                cx,
            ))
            .child(round_button(
                "next",
                "down",
                strings::PHONE_NEXT,
                44.,
                false,
                step(cx, 1),
                cx,
            ));
        div()
            .h(px(48.))
            .px(px(14.))
            .flex()
            .items_center()
            .justify_between()
            .child(round_button(
                "back",
                "left",
                strings::BACK,
                44.,
                true,
                back,
                cx,
            ))
            .child(pill)
            .into_any_element()
    }

    /// Shows the mail `by` places further down the list it was opened from.
    fn neighbor(&mut self, key: i64, by: isize, window: &mut Window, cx: &mut Context<Self>) {
        let mails = self.listed();
        let next = mails
            .iter()
            .position(|mail| mail.key.0 == key)
            .and_then(|at| at.checked_add_signed(by))
            .and_then(|at| mails.get(at))
            .map(|mail| mail.key.0);
        if let Some(next) = next {
            let before = self.nav.page().clone();
            self.nav.back(false);
            self.nav.open(Page::Reader(next));
            self.arrive(&before, window, cx);
        }
    }

    /// The subject, with the words that are looked for.
    pub(super) fn subject(&self, shown: &Shown, cx: &Context<Self>) -> AnyElement {
        let subject = match shown.letter.subject.as_str() {
            "" => strings::NO_SUBJECT.get(),
            subject => subject,
        };
        let subject = SharedString::from(shown_line(subject).into_owned());
        let (finding, current) = self.subject_marks(cx);
        let colors = &theme::current(cx).colors;
        let looks = finding.in_text(&subject).into_iter().enumerate();
        let looks: Vec<_> = looks
            .map(|(at, range)| (range, colors.found(current == Some(at))))
            .collect();
        let line = div()
            .id("subject")
            .test_support()
            .text_size(sp(26.))
            .font_weight(FontWeight::SEMIBOLD);
        if looks.is_empty() {
            line.child(subject).into_any_element()
        } else {
            line.child(marked_each(subject, looks)).into_any_element()
        }
    }

    pub(super) fn sender(&self, shown: &Shown, cx: &mut Context<Self>) -> AnyElement {
        let letter = &shown.letter;
        let c = theme::current(cx).colors.clone();
        let mark = self.mark(letter.account, cx);
        let name = shown_line(letter.from.shown_as()).into_owned();
        let own = self.account(letter.account);
        let own = own.map_or("", |a| a.settings.address.as_str());
        let when = long_date(letter.received, &ZonedDateTime::now());
        let others = match letter.others {
            0 => String::new(),
            count => format!(" +{count}"),
        };
        let to = format!("{} {own}{others}, {when}", strings::PHONE_TO.get());
        let line = |words: String| {
            div()
                .truncate()
                .text_size(sp(14.))
                .text_color(c.muted)
                .child(words)
        };
        let address = shown_line(letter.from.address()).into_owned();
        div()
            .mt(px(14.))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(sized_avatar(&name, 44., mark, c.panel, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_size(sp(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(name.clone()),
                    )
                    .child(line(address))
                    .child(line(to)),
            )
            .into_any_element()
    }
}
