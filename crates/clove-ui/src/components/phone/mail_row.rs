//! A mail in a list of the phone, in two sizes: an unread one shows what it says, a read one
//! steps back to two lines.

use gpui_kit::{
    AnyElement, App, Div, ElementId, FontWeight, IntoElement, ParentElement as _, RenderOnce, Rgba,
    SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use super::{
    buttons::{Tap, tappable},
    gestures::on_long_press,
    sp,
};
use crate::{
    components::{icon, shown::shown, sized_avatar, spoken},
    theme::{self, Palette},
};

/// What a row says. Sender, subject, preview and file come from strangers and are cleaned
/// before they are drawn.
#[derive(Debug, Clone, Default)]
pub struct PhoneMail {
    /// Who wrote it.
    pub sender: SharedString,
    /// What it is about.
    pub subject: SharedString,
    /// How it starts, shown while it is unread.
    pub preview: Option<SharedString>,
    /// The name of its file, shown instead of the preview while it is unread.
    pub file: Option<SharedString>,
    /// When it came.
    pub date: SharedString,
    /// The glyph and color of its address, where the list holds several.
    pub mark: Option<(Rgba, &'static str)>,
    /// Whether it is unread.
    pub unread: bool,
    /// Whether it has a file.
    pub attached: bool,
    /// Whether it has a star.
    pub starred: bool,
    /// Said for an unread mail.
    pub unread_word: &'static str,
}

/// A row of a mail list on the phone.
#[derive(IntoElement)]
pub struct PhoneMailRow {
    id: ElementId,
    mail: PhoneMail,
    /// Whether it is picked, `None` while nothing is being picked.
    ticked: Option<bool>,
    on_tap: Tap,
    on_press: Tap,
}

impl PhoneMailRow {
    /// A row that calls `on_tap`, or `on_press` when a finger rests on it.
    pub fn new(id: impl Into<ElementId>, mail: PhoneMail, on_tap: Tap, on_press: Tap) -> Self {
        Self {
            id: id.into(),
            mail,
            ticked: None,
            on_tap,
            on_press,
        }
    }

    /// Shows whether it is picked.
    #[must_use]
    pub fn ticked(mut self, ticked: Option<bool>) -> Self {
        self.ticked = ticked;
        self
    }
}

fn first_line(mail: &PhoneMail, c: &Palette) -> Div {
    let name = div()
        .flex_1()
        .min_w_0()
        .truncate()
        .text_size(sp(if mail.unread { 16. } else { 15. }))
        .when(mail.unread, |this| this.font_weight(FontWeight::SEMIBOLD))
        .child(shown(mail.sender.clone()));
    let date = div()
        .flex_shrink_0()
        .text_size(sp(13.))
        .text_color(c.muted)
        .child(mail.date.clone());
    let dot = mail
        .unread
        .then(|| div().size(px(8.)).rounded(px(4.)).bg(c.accent));
    let clip = (mail.attached && (mail.file.is_none() || !mail.unread))
        .then(|| icon("clip", c.muted).size(px(15.)));
    let star = mail
        .starred
        .then(|| icon("star", c.important).size(px(15.)));
    div()
        .flex()
        .items_center()
        .gap(px(7.))
        .child(name)
        .children(clip)
        .children(star)
        .child(date)
        .children(dot)
}

fn file_chip(name: SharedString, c: &Palette) -> AnyElement {
    let chip = div()
        .mt(px(7.))
        .h(px(32.))
        .max_w_full()
        .pl(px(10.))
        .pr(px(12.))
        .flex()
        .items_center()
        .gap(px(7.))
        .rounded(px(16.))
        .bg(c.control)
        .text_size(sp(13.))
        .child(icon("clip", c.muted).size(px(16.)))
        .child(div().min_w_0().truncate().child(shown(name)));
    div().flex().child(chip).into_any_element()
}

fn words(mail: &PhoneMail, c: &Palette) -> Div {
    let subject = div()
        .truncate()
        .text_size(sp(if mail.unread { 15. } else { 14. }))
        .when(mail.unread, |this| this.font_weight(FontWeight::MEDIUM))
        .when(!mail.unread, |this| this.text_color(c.muted))
        .child(shown(mail.subject.clone()));
    let below = match (mail.unread, &mail.file, &mail.preview) {
        (true, Some(file), _) => Some(file_chip(file.clone(), c)),
        (true, None, Some(preview)) => Some(
            div()
                .line_clamp(2)
                .text_ellipsis()
                .text_size(sp(14.))
                .text_color(c.muted)
                .child(shown(preview.clone()))
                .into_any_element(),
        ),
        _ => None,
    };
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .line_height(gpui_kit::relative(1.4))
        .child(first_line(mail, c))
        .child(subject)
        .children(below)
}

impl RenderOnce for PhoneMailRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let mail = &self.mail;
        let size = if mail.unread { 44. } else { 36. };
        let behind = if self.ticked == Some(true) {
            c.selection
        } else {
            c.panel
        };
        let face = match self.ticked {
            Some(true) => div()
                .size(px(36.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(18.))
                .bg(c.primary)
                .child(icon("check", c.primary_ink).size(px(18.)))
                .into_any_element(),
            _ => sized_avatar(&mail.sender, size, mail.mark, behind, cx),
        };
        let said = spoken([
            if mail.unread { mail.unread_word } else { "" },
            &shown(mail.sender.clone()),
            &shown(mail.subject.clone()),
            &mail.date,
        ]);
        let button = tappable(self.id, said, self.on_tap)
            .w_full()
            .flex()
            .justify_start()
            .text_left()
            .map(|this| {
                if mail.unread {
                    this.items_start().py(px(11.))
                } else {
                    this.items_center().py(px(9.))
                }
            })
            .gap(px(13.))
            .pl(px(14.))
            .pr(px(18.))
            .when(self.ticked == Some(true), |this| {
                this.bg(c.selection).rounded(px(20.))
            })
            .child(div().w(px(44.)).flex().justify_center().child(face))
            .child(words(mail, &c));
        div()
            .relative()
            .w_full()
            .child(button)
            .child(on_long_press(self.on_press))
    }
}
