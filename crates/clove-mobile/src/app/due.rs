//! What is due: the first with its buttons, the others led by their day.

use clove_ui::{
    components::{
        icon,
        phone::{sp, wide_button},
        sized_avatar,
    },
    strings, theme,
};
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _, div, px,
};

use super::{Phone, mails::color};
use crate::nav::Page;

pub(super) struct Deadline {
    day: &'static str,
    weekday: &'static str,
    what: &'static str,
    who: &'static str,
    address: usize,
    glyph: &'static str,
}

pub(super) const DEADLINES: [Deadline; 3] = [
    Deadline {
        day: "4",
        weekday: "Montag",
        what: "Zwei Bücher zurückgeben",
        who: "Bibliothek",
        address: 1,
        glyph: "cap",
    },
    Deadline {
        day: "8",
        weekday: "Freitag",
        what: "Zur Klausur anmelden",
        who: "Prüfungsamt",
        address: 1,
        glyph: "cap",
    },
    Deadline {
        day: "15",
        weekday: "Freitag",
        what: "84,20 € Nachzahlung",
        who: "Stadtwerke Lindenau",
        address: 0,
        glyph: "start",
    },
];

impl Phone {
    /// Who asks, and what.
    fn asked(cx: &mut Context<Self>) -> AnyElement {
        let c = theme::current(cx).colors.clone();
        div()
            .mt(px(10.))
            .flex()
            .gap(px(11.))
            .child(sized_avatar(
                "Miriam Vogt",
                36.,
                Some((color(0, cx), "start")),
                c.selection,
                cx,
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(sp(15.))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("Miriam Vogt"))
                    .child(
                        "Sagst du mir bis morgen Abend, ob du Nachtisch oder Getränke mitbringst?",
                    ),
            )
            .into_any_element()
    }

    /// The two things that can be done with it right away.
    fn answers(cx: &mut Context<Self>) -> AnyElement {
        let answer = wide_button(
            "hero-answer",
            Some("reply"),
            strings::ANSWER,
            false,
            Self::not_yet(cx),
            cx,
        );
        let later = wide_button(
            "hero-later",
            Some("later"),
            strings::PHONE_TOMORROW,
            false,
            Self::not_yet(cx),
            cx,
        );
        div()
            .mt(px(14.))
            .flex()
            .gap(px(8.))
            .child(div().flex_1().flex().flex_col().child(answer))
            .child(div().flex_1().flex().flex_col().child(later))
            .into_any_element()
    }

    /// What is due first, with what can be done about it.
    pub(super) fn hero(cx: &mut Context<Self>) -> AnyElement {
        let c = theme::current(cx).colors.clone();
        let open = Self::go(cx, |nav| nav.open(Page::Reader(2)));
        div()
            .mx(px(14.))
            .px(px(16.))
            .pt(px(14.))
            .pb(px(16.))
            .rounded(px(22.))
            .bg(c.selection)
            .child(
                div()
                    .id("hero")
                    .test_support()
                    .on_click(move |_, window, cx| open(window, cx))
                    .child(
                        div()
                            .text_size(sp(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c.important)
                            .child("Bis morgen"),
                    )
                    .child(
                        div()
                            .text_size(sp(20.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Nachtisch oder Getränke?"),
                    )
                    .child(Self::asked(cx)),
            )
            .child(Self::answers(cx))
            .into_any_element()
    }

    pub(super) fn deadline(due: &Deadline, cx: &mut Context<Self>) -> AnyElement {
        let c = theme::current(cx).colors.clone();
        let when = div()
            .w(px(44.))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .text_size(sp(21.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(due.day),
            )
            .child(
                div()
                    .text_size(sp(12.))
                    .text_color(c.important)
                    .child(due.weekday),
            );
        let who = div()
            .flex()
            .items_center()
            .gap(px(5.))
            .child(icon(due.glyph, color(due.address, cx)).size(px(15.)))
            .child(
                div()
                    .truncate()
                    .text_size(sp(14.))
                    .text_color(c.muted)
                    .child(due.who),
            );
        div()
            .px(px(14.))
            .py(px(7.))
            .flex()
            .items_center()
            .gap(px(13.))
            .child(when)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_size(sp(16.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(due.what),
                    )
                    .child(who),
            )
            .into_any_element()
    }
}
