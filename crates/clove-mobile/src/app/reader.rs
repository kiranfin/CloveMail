//! One mail: its subject, who wrote it, what matters in it and its text.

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

use super::{Phone, frame::Room, mails::color};
use crate::{
    nav::Page,
    sample::{ADDRESSES, Mail},
};

/// The sentences of the bill that the design shows, word for word as they stand in its text.
const BILL: u32 = 3;
const SENTENCES: [&str; 2] = [
    "Daraus ergibt sich eine Nachzahlung von 84,20 €.",
    "Wir buchen den Betrag am 15. Januar von Ihrem Konto ab.",
];

fn text_of(mail: &Mail) -> Vec<String> {
    if mail.id == BILL {
        return vec![
            "Guten Tag,".to_owned(),
            "Ihre Abrechnung für das Jahr 2026 liegt bei. Ihr Verbrauch lag etwas über dem des \
             Vorjahres."
                .to_owned(),
            SENTENCES.join(" "),
            "Mit freundlichen Grüßen\nStadtwerke Lindenau".to_owned(),
        ];
    }
    let words = if mail.preview.is_empty() {
        mail.subject
    } else {
        mail.preview
    };
    vec![
        "Hallo,".to_owned(),
        words.to_owned(),
        "Viele Grüße".to_owned(),
    ]
}

impl Phone {
    fn reader_top(id: u32, cx: &mut Context<Self>) -> AnyElement {
        let back = Self::tap(cx, |this, window, cx| {
            this.back(window, cx);
        });
        let step = |cx: &mut Context<Self>, by: isize| {
            Self::tap(cx, move |this, _, cx| this.neighbor(id, by, cx))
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

    /// Shows the mail `by` places further down the list of the same folder.
    fn neighbor(&mut self, id: u32, by: isize, cx: &mut Context<Self>) {
        let Some(folder) = self.mails.iter().find(|m| m.id == id).map(|m| m.folder) else {
            return;
        };
        let ids: Vec<u32> = self
            .mails
            .iter()
            .filter(|mail| mail.folder == folder)
            .map(|mail| mail.id)
            .collect();
        let next = ids
            .iter()
            .position(|&known| known == id)
            .and_then(|at| at.checked_add_signed(by))
            .and_then(|at| ids.get(at));
        if let Some(&next) = next {
            self.nav.back(false);
            self.nav.open(Page::Reader(next));
            self.read(next);
            self.changed(cx);
        }
    }

    fn sender(mail: &Mail, cx: &mut Context<Self>) -> AnyElement {
        let c = theme::current(cx).colors.clone();
        let address = ADDRESSES[mail.address % ADDRESSES.len()];
        let mark = (color(mail.address, cx), address.glyph);
        let to = format!(
            "{} {}, {}",
            strings::PHONE_TO.get(),
            address.mail,
            mail.day.when(mail.date, strings::language())
        );
        div()
            .mt(px(14.))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(sized_avatar(mail.sender, 44., Some(mark), c.panel, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_size(sp(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(mail.sender),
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

    fn glance(cx: &mut Context<Self>) -> AnyElement {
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
            .children(SENTENCES.map(|words| div().text_size(sp(16.)).child(format!("„{words}“"))))
            .into_any_element()
    }

    fn attachment(file: &'static str, cx: &mut Context<Self>) -> AnyElement {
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
            .child(div().flex_1().min_w_0().truncate().child(file))
            .child(round_button(
                "file",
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

    pub(super) fn reader_page(&self, id: u32, room: Room, cx: &mut Context<Self>) -> AnyElement {
        let mut body = div()
            .id("reader")
            .test_support()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(20.))
            .pt(px(12.))
            .pb(px(120.) + room.low);
        if let Some(mail) = self.mails.iter().find(|mail| mail.id == id) {
            body = body
                .child(
                    div()
                        .text_size(sp(26.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(mail.subject),
                )
                .child(Self::sender(mail, cx))
                .children((mail.id == BILL).then(|| Self::glance(cx)))
                .children(mail.file.map(|file| Self::attachment(file, cx)))
                .children((mail.id == BILL).then(|| Self::pictures(cx)))
                .children(
                    text_of(mail)
                        .into_iter()
                        .map(|paragraph| div().mt(px(14.)).text_size(sp(17.)).child(paragraph)),
                );
        }
        div()
            .size_full()
            .pt(room.top + px(4.))
            .flex()
            .flex_col()
            .child(Self::reader_top(id, cx))
            .child(body)
            .into_any_element()
    }
}
