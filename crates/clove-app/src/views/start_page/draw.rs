//! The page with its lines: greeting, what the sync says, the codes, the important mails and
//! the picture at the foot.

use clove_store::{LoginLine, Today};
use gpui_kit::{
    AnyElement, App, Context, Div, FontWeight, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Styled as _, Window, base::TestSupportExt as _, div, img,
    prelude::FluentBuilder as _, px,
};
use jiff::{Timestamp, ZonedDateTime, tz::TimeZone};

use super::{StartPage, words};
use crate::{
    assets::scene_path,
    components::{ActionButton, ButtonKind, CodeLine, Link, said},
    strings, theme,
};

/// The size of the picture at the foot of the page, which is that of its drawing.
const SCENE_HEIGHT: f32 = 170.;
const SCENE_WIDTH: f32 = 3600.;
/// The room at the sides.
pub(super) const SIDE: f32 = 24.;
/// Codes that are listed at most.
const CODES: usize = 3;

/// The time where the user is.
pub(in crate::views) fn local(second: i64) -> ZonedDateTime {
    let time = Timestamp::from_second(second).unwrap_or_default();
    time.to_zoned_datetime(TimeZone::system())
}

/// The picture of the chosen scene, if there is one: its middle, cut at the sides only.
fn picture(cx: &App) -> Option<Div> {
    let theme = theme::current(cx);
    let path = scene_path(theme.appearance.scene, &theme.colors)?;
    let drawing = img(path)
        .w(px(SCENE_WIDTH))
        .h(px(SCENE_HEIGHT))
        .flex_shrink_0();
    let window = div()
        .w_full()
        .h(px(SCENE_HEIGHT))
        .flex_shrink_0()
        .flex()
        .justify_center()
        .overflow_hidden()
        .child(drawing);
    Some(window)
}

/// The rest of the page: `above`, and the picture below it. Where the two do not fit, the
/// picture is left out instead of cut: the column wraps it beside the page, where nothing
/// shows.
pub(super) fn with_picture(above: Div, cx: &App) -> Div {
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .flex_wrap()
        .overflow_hidden()
        .child(above.w_full().flex_grow(1.))
        .children(picture(cx))
}

/// The greeting with the date and, while something matters, how much.
pub(super) fn header(now: &ZonedDateTime, count: Option<String>, cx: &App) -> Div {
    let muted = theme::current(cx).colors.muted;
    let date = words::today_in_words(now);
    let line = match count {
        Some(count) => format!("{date}. {count}"),
        None => format!("{date}."),
    };
    div()
        .flex_shrink_0()
        .px(px(SIDE))
        .pt(px(28.))
        .pb(px(14.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            said(words::greeting(now).get())
                .text_size(px(24.))
                .line_height(px(30.))
                .font_weight(FontWeight::SEMIBOLD),
        )
        .child(said(line).text_color(muted))
}

impl StartPage {
    pub(super) fn content(
        &self,
        today: &Today,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let now = local(self.clock.now(cx));
        let others = !today.waiting.is_empty();
        let count = words::how_many(today.tasks.len(), others);
        let header = header(&now, count, cx);
        let notes = self.notes(today, &now, cx);
        if today.tasks.is_empty() && today.codes.is_empty() && self.folding.is_none() {
            return div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .child(header)
                .children(notes)
                .child(with_picture(
                    div().flex().flex_col().child(self.empty(today, cx)),
                    cx,
                ))
                .into_any_element();
        }
        let codes = today.codes.iter().take(CODES);
        let codes: Vec<_> = codes.map(|code| self.code(code, cx)).collect();
        let codes = (!codes.is_empty()).then(|| {
            div()
                .flex_shrink_0()
                .px(px(SIDE))
                .pb(px(10.))
                .flex()
                .flex_col()
                .gap(px(6.))
                .children(codes)
        });
        // The picture takes what is left, and gives way when that is not enough.
        let foot = with_picture(div(), cx);
        div()
            .id("start-list")
            .test_support()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(header)
            .children(notes)
            .children(codes)
            .child(self.lines(&now, window, cx))
            .children(self.more(today, cx))
            .child(foot)
            .into_any_element()
    }

    /// The way to the lines beyond the first ones.
    fn more(&self, today: &Today, cx: &mut Context<Self>) -> Option<Div> {
        if today.tasks.len() <= clove_core::today::LISTED {
            return None;
        }
        let label = if self.all {
            strings::SHOW_FEWER
        } else {
            strings::SHOW_ALL
        };
        let show = cx.listener(|this: &mut Self, _, _, cx| this.show_all(cx));
        let link = Link::new("start-all", label.get(), show);
        Some(div().flex_shrink_0().px(px(SIDE)).flex().child(link))
    }

    fn code(&self, code: &LoginLine, cx: &mut Context<Self>) -> CodeLine {
        let number = u64::try_from(code.key.0).unwrap_or_default();
        let from = format!("{} {}", strings::CODE_FROM, code.from.shown_as());
        let secret = code.code.clone();
        let copy = cx.listener(move |_, _, _, cx| Self::copy(&secret, cx));
        let copy = ActionButton::new(
            ("copy-code", number),
            strings::COPY_CODE.get(),
            ButtonKind::Secondary,
        )
        .on_click(copy);
        let age = words::age(self.clock.now(cx) - code.received);
        CodeLine::new(
            ("code", number),
            from,
            words::grouped(&code.code),
            age,
            copy,
        )
    }

    /// What the sync says about the addresses, and that a tick was not saved.
    fn notes(&self, today: &Today, now: &ZonedDateTime, cx: &App) -> Option<AnyElement> {
        let lines = self.status_lines(today, now);
        let failed = self.not_saved.then_some(strings::ACTION_FAILED);
        if lines.is_empty() && failed.is_none() {
            return None;
        }
        let c = &theme::current(cx).colors;
        let lines = lines.into_iter().enumerate();
        // Two addresses of one name can have the same to say.
        let lines = lines.map(|(at, line)| div().id(("start-line", at)).child(said(line)));
        let failed = failed.map(|text| said(text.get()).text_color(c.bad));
        let notes = div()
            .id("start-sync")
            .test_support()
            .flex_shrink_0()
            .px(px(SIDE))
            .pb(px(10.))
            .text_size(px(12.))
            .text_color(c.muted)
            .children(lines)
            .when_some(failed, gpui_kit::ParentElement::child);
        Some(notes.into_any_element())
    }
}
