//! One mail: its subject, who wrote it, what matters in it and its text.

use clove_core::{shown_line, shown_text};
use clove_flow::dates::long_date;
use clove_ui::{
    components::{
        icon,
        phone::{round_button, sp, wide_button},
        sized_avatar,
    },
    strings, theme,
};
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _, div, px,
};
use jiff::ZonedDateTime;

use super::{
    Phone,
    frame::Room,
    mails::part,
    opened::{Letter, State},
};
use crate::nav::Page;

impl Phone {
    fn reader_top(key: i64, cx: &mut Context<Self>) -> AnyElement {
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
    fn neighbor(
        &mut self,
        key: i64,
        by: isize,
        window: &mut gpui_kit::Window,
        cx: &mut Context<Self>,
    ) {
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

    fn sender(&self, letter: &Letter, cx: &mut Context<Self>) -> AnyElement {
        let c = theme::current(cx).colors.clone();
        let mark = self.mark(letter.account, cx);
        let name = shown_line(letter.from.shown_as()).into_owned();
        let own = self.account(letter.account);
        let own = own.map_or("", |a| a.settings.address.as_str());
        let when = long_date(letter.received, &ZonedDateTime::now());
        let to = format!("{} {own}, {when}", strings::PHONE_TO.get());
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
                    .child(
                        div()
                            .truncate()
                            .text_size(sp(14.))
                            .text_color(c.muted)
                            .child(shown_line(letter.from.address()).into_owned()),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(sp(14.))
                            .text_color(c.muted)
                            .child(to),
                    ),
            )
            .into_any_element()
    }

    fn glance(sentences: &[String], cx: &mut Context<Self>) -> AnyElement {
        let c = theme::current(cx).colors.clone();
        div()
            .id("glance")
            .test_support()
            .mt(px(18.))
            .px(px(16.))
            .py(px(14.))
            .rounded(px(22.))
            .bg(c.selection)
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .text_size(sp(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c.accent)
                    .child(strings::PHONE_GLANCE.get()),
            )
            .children(sentences.iter().map(|words| {
                let words = format!("„{}“", shown_line(words));
                div().text_size(sp(16.)).child(words)
            }))
            .into_any_element()
    }

    fn attachment(at: usize, file: &str, cx: &mut Context<Self>) -> AnyElement {
        let control = theme::current(cx).colors.control;
        let text = theme::current(cx).colors.text;
        div()
            .mt(px(14.))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .size(px(40.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(13.))
                    .bg(control)
                    .child(icon("clip", text).size(px(20.))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(shown_line(file).into_owned()),
            )
            .child(round_button(
                ("file", at),
                "download",
                strings::SAVE_FILE,
                44.,
                false,
                Self::not_yet(cx),
                cx,
            ))
            .into_any_element()
    }

    fn pictures(cx: &mut Context<Self>) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        div()
            .mt(px(10.))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .w(px(40.))
                    .flex()
                    .justify_center()
                    .child(icon("image", muted).size(px(20.))),
            )
            .child(
                div()
                    .flex_1()
                    .text_color(muted)
                    .child(strings::PHONE_BLOCKED.get()),
            )
            .child(wide_button(
                "load",
                None,
                strings::PHONE_LOAD,
                false,
                Self::not_yet(cx),
                cx,
            ))
            .into_any_element()
    }

    fn letter(&self, letter: &Letter, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut parts = vec![
            div()
                .text_size(sp(26.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(shown_line(&letter.subject).into_owned())
                .into_any_element(),
            self.sender(letter, cx),
        ];
        if !letter.glance.is_empty() {
            parts.push(Self::glance(&letter.glance, cx));
        }
        for (at, file) in letter.files.iter().enumerate() {
            parts.push(Self::attachment(at, file, cx));
        }
        if letter.blocked {
            parts.push(Self::pictures(cx));
        }
        parts.extend(letter.paragraphs.iter().map(|paragraph| {
            div()
                .mt(px(14.))
                .text_size(sp(17.))
                .child(shown_text(paragraph).into_owned())
                .into_any_element()
        }));
        parts
    }

    /// What stands in place of a mail that is not there, and a way to try again.
    fn waiting(words: String, again: Option<i64>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let muted = theme::current(cx).colors.muted;
        let retry = again.map(|key| {
            let run = Self::tap(cx, move |this, _, cx| {
                this.open_mail(key, cx);
                cx.notify();
            });
            wide_button("retry", None, strings::PHONE_RETRY, false, run, cx)
        });
        let said = div().text_color(muted).child(words).into_any_element();
        std::iter::once(said).chain(retry).collect()
    }

    pub(super) fn reader_page(&self, key: i64, room: Room, cx: &mut Context<Self>) -> AnyElement {
        let opened = self.opened.as_ref().filter(|opened| opened.key == key);
        let content = match opened.map(|opened| &opened.state) {
            Some(State::Ready(letter)) => self.letter(letter, cx),
            Some(State::Gone) => Self::waiting(strings::PHONE_GONE.get().into(), None, cx),
            Some(State::Failed(error)) => {
                let why =
                    clove_flow::status::sync_status(Some(clove_sync::SyncState::Failed(*error)));
                let words = format!("{}. {why}", strings::PHONE_NOT_LOADED.get());
                Self::waiting(words, Some(key), cx)
            }
            Some(State::Loading) | None => {
                Self::waiting(strings::PHONE_LOADING.get().into(), None, cx)
            }
        };
        let body = div()
            .id(("reader", part(key)))
            .test_support()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(20.))
            .pt(px(12.))
            .pb(px(120.) + room.low)
            .children(content);
        div()
            .size_full()
            .pt(room.top + px(4.))
            .flex()
            .flex_col()
            .child(Self::reader_top(key, cx))
            .child(body)
            .into_any_element()
    }
}
