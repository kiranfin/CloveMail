//! The start page: the landscape with the greeting, what is due and what can wait.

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
    Rgba, StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _, div, px,
};

use super::{
    Phone,
    due::DEADLINES,
    frame::{Room, sky},
    mails::color,
};
use crate::nav::Sheet;

fn heading(words: &'static str) -> AnyElement {
    div()
        .px(px(18.))
        .pt(px(20.))
        .pb(px(6.))
        .text_size(sp(20.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(words)
        .into_any_element()
}

impl Phone {
    fn greeting() -> AnyElement {
        div()
            .pt(px(10.))
            .pb(px(96.))
            .px(px(18.))
            .child(
                div()
                    .text_size(sp(34.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(strings::GOOD_MORNING.get()),
            )
            .child(
                div()
                    .text_size(sp(15.))
                    .font_weight(FontWeight::MEDIUM)
                    .child("Mittwoch, 30. Dezember"),
            )
            .child(div().text_size(sp(15.)).child(strings::PHONE_MATTER.get()))
            .into_any_element()
    }

    fn code(cx: &mut Context<Self>) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        let tint = color(1, cx);
        div()
            .px(px(14.))
            .mb(px(14.))
            .flex()
            .items_center()
            .gap(px(13.))
            .child(
                div()
                    .w(px(44.))
                    .flex()
                    .justify_center()
                    .child(icon("lock", tint).size(px(22.))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(sp(21.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("482 913"),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(sp(13.))
                            .text_color(muted)
                            .child("Kontoportal, vor 4 Minuten"),
                    ),
            )
            .child(wide_button(
                "copy-code",
                None,
                strings::COPY_CODE,
                false,
                Self::not_yet(cx),
                cx,
            ))
            .into_any_element()
    }

    fn can_wait(cx: &mut Context<Self>) -> Vec<AnyElement> {
        let muted = theme::current(cx).colors.muted;
        let kinds = [
            ("people", strings::KIND_COLLABORATION, 2),
            ("heart", strings::KIND_PERSONAL, 1),
            ("bag", strings::KIND_ORDERS, 1),
            ("book", strings::KIND_NEWSLETTERS, 1),
            ("more", strings::KIND_OTHER, 3),
        ];
        let mut lines = vec![heading(strings::CAN_WAIT.get())];
        lines.extend(kinds.map(|(glyph, name, count)| {
            div()
                .h(px(52.))
                .px(px(14.))
                .flex()
                .items_center()
                .gap(px(13.))
                .child(
                    div()
                        .w(px(44.))
                        .flex()
                        .justify_center()
                        .child(icon(glyph, muted).size(px(22.))),
                )
                .child(div().flex_1().text_size(sp(16.)).child(name.get()))
                .child(div().text_color(muted).child(count.to_string()))
                .into_any_element()
        }));
        lines.push(heading(strings::PHONE_WAITING.get()));
        lines.push(Self::waiting(cx));
        lines
    }

    fn waiting(cx: &mut Context<Self>) -> AnyElement {
        let c = theme::current(cx).colors.clone();
        div()
            .px(px(14.))
            .py(px(6.))
            .flex()
            .items_center()
            .gap(px(13.))
            .child(sized_avatar("Hausverwaltung Ost", 44., None, c.panel, cx))
            .child(
                div()
                    .flex_1()
                    .child(div().text_size(sp(16.)).child("Frage zur Heizung"))
                    .child(
                        div()
                            .text_size(sp(14.))
                            .text_color(c.muted)
                            .child("Hausverwaltung, seit drei Tagen"),
                    ),
            )
            .into_any_element()
    }

    fn start_head(room: Room, cx: &mut Context<Self>) -> AnyElement {
        let side = Self::go(cx, |nav| nav.side = true);
        let looks = Self::go(cx, |nav| nav.sheet = Some(Sheet::Looks));
        let bar = div()
            .pt(room.top + px(4.))
            .px(px(14.))
            .flex()
            .items_center()
            .justify_between()
            .child(round_button(
                "open-side",
                "panel",
                strings::OPEN_SIDE,
                44.,
                true,
                side,
                cx,
            ))
            .child(round_button(
                "looks",
                "look",
                strings::PHONE_LOOKS,
                44.,
                true,
                looks,
                cx,
            ));
        // The tint of the sky behind the landscape.
        let tint = Rgba {
            a: 0.12,
            ..theme::current(cx).colors.primary
        };
        div()
            .relative()
            .bg(tint)
            .children(sky(36., 1., cx))
            .child(div().relative().child(bar).child(Self::greeting()))
            .into_any_element()
    }

    pub(super) fn start_page(room: Room, cx: &mut Context<Self>) -> AnyElement {
        let panel = theme::current(cx).colors.panel;
        let sheet = div()
            .mt(px(-28.))
            .relative()
            .pt(px(18.))
            .pb(px(110.) + room.low)
            .rounded_t(px(28.))
            .bg(panel)
            .child(Self::code(cx))
            .child(Self::hero(cx))
            .child(div().h(px(8.)))
            .children(DEADLINES.iter().map(|due| Self::deadline(due, cx)))
            .children(Self::can_wait(cx));
        div()
            .id("start")
            .test_support()
            .size_full()
            .overflow_y_scroll()
            .bg(panel)
            .child(Self::start_head(room, cx))
            .child(sheet)
            .into_any_element()
    }
}
