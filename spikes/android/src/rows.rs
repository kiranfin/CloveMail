//! The rows of the approved layout: two sizes of mail rows, day headings and faces.

use gpui::{
    AnyElement, FontWeight, IntoElement, ParentElement as _, Rgba, SharedString, Styled as _, div,
    px,
};

use crate::{components::icon, mails::Mail, theme::Theme};

const ADDRESS_GLYPHS: [&str; 3] = ["start", "cap", "code"];

fn mix(top: Rgba, below: Rgba, share: f32) -> Rgba {
    let channel = |a: f32, b: f32| a * share + b * (1. - share);
    Rgba {
        r: channel(top.r, below.r),
        g: channel(top.g, below.g),
        b: channel(top.b, below.b),
        a: 1.,
    }
}

/// A circle with initials and the sign of the address.
fn face(theme: &Theme, mail: &Mail) -> impl IntoElement {
    let c = &theme.colors;
    let size = if mail.unread { 44. } else { 36. };
    let tint = c.addresses()[mail.sender.len() % 6];
    let letters: String = mail
        .sender
        .split_whitespace()
        .take(2)
        .filter_map(|word| word.chars().next())
        .collect();
    div().w(px(44.)).flex_none().flex().justify_center().child(
        div()
            .relative()
            .size(px(size))
            .rounded_full()
            .bg(mix(tint, c.panel, 0.34))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(if mail.unread { 15. } else { 13. }))
            .font_weight(FontWeight::SEMIBOLD)
            .child(SharedString::from(letters))
            .child(
                div()
                    .absolute()
                    .right(px(-4.))
                    .bottom(px(-4.))
                    .size(px(20.))
                    .rounded_full()
                    .bg(c.panel)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        icon(ADDRESS_GLYPHS[mail.address], [c.addr_koralle, c.addr_blau, c.addr_ocker][mail.address])
                            .size(px(14.)),
                    ),
            ),
    )
}

fn top_line(theme: &Theme, mail: &Mail) -> impl IntoElement {
    let c = &theme.colors;
    let mut line = div().flex().items_center().gap(px(7.)).child(
        div()
            .flex_1()
            .min_w_0()
            .truncate()
            .text_size(px(if mail.unread { 16. } else { 15. }))
            .line_height(px(if mail.unread { 22. } else { 21. }))
            .font_weight(if mail.unread {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::NORMAL
            })
            .child(mail.sender),
    );
    if mail.starred {
        line = line.child(icon("star", c.important).size(px(15.)));
    }
    line = line.child(
        div()
            .text_size(px(13.))
            .text_color(c.muted)
            .child(SharedString::from(mail.time.clone())),
    );
    if mail.unread {
        line = line.child(div().size(px(8.)).rounded_full().bg(c.accent));
    }
    line
}

pub fn mail(theme: &Theme, mail: &Mail) -> AnyElement {
    let c = &theme.colors;
    let mut words = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(top_line(theme, mail))
        .child(
            div()
                .truncate()
                .text_size(px(if mail.unread { 15. } else { 14. }))
                .line_height(px(if mail.unread { 21. } else { 20. }))
                .text_color(if mail.unread { c.text } else { c.muted })
                .child(mail.subject),
        );
    if let Some(file) = mail.file {
        words = words.child(
            div()
                .mt(px(7.))
                .h(px(32.))
                .px(px(12.))
                .flex()
                .items_center()
                .gap(px(7.))
                .rounded_full()
                .bg(c.control)
                .text_size(px(13.))
                .child(icon("clip", c.muted))
                .child(file),
        );
    } else if mail.unread {
        words = words.child(
            div()
                .mt(px(1.))
                .text_size(px(14.))
                .line_height(px(20.))
                .text_color(c.muted)
                .line_clamp(2)
                .child(mail.preview),
        );
    }
    let row = div()
        .w_full()
        .pl(px(14.))
        .pr(px(18.))
        .py(px(if mail.unread { 11. } else { 9. }))
        .flex()
        .gap(px(13.));
    let row = if mail.unread {
        row.items_start()
    } else {
        row.items_center()
    };
    row.child(face(theme, mail)).child(words).into_any_element()
}

pub fn day(theme: &Theme, name: &'static str) -> AnyElement {
    div()
        .pt(px(16.))
        .pb(px(4.))
        .pl(px(71.))
        .text_size(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.colors.muted)
        .child(name)
        .into_any_element()
}
