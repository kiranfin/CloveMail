//! A mail that waits: sender and subject, when it comes back, and the way to have it now.

use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _,
    Svg, Window, base::TestSupportExt as _, div, px,
};

use super::{ActionButton, shown::shown, spoken::spoken};
use crate::theme;

/// One line of the page of the mails put aside.
#[derive(IntoElement)]
pub struct LaterRow {
    id: ElementId,
    mark: Svg,
    sender: SharedString,
    subject: SharedString,
    time: SharedString,
    back: AnyElement,
}

impl LaterRow {
    /// `mark` is that of the address; `back` brings the mail back.
    pub fn new(
        id: impl Into<ElementId>,
        mark: Svg,
        (sender, subject): (impl Into<SharedString>, impl Into<SharedString>),
        time: impl Into<SharedString>,
        back: ActionButton,
    ) -> Self {
        Self {
            id: id.into(),
            mark,
            sender: shown(sender.into()),
            subject: shown(subject.into()),
            time: time.into(),
            back: back.into_any_element(),
        }
    }
}

impl RenderOnce for LaterRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let said = spoken([&self.sender, &self.subject, &self.time].map(AsRef::as_ref));
        let lines = div()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.sender),
            )
            .child(
                div()
                    .truncate()
                    .text_size(px(12.))
                    .text_color(c.muted)
                    .child(self.subject),
            );
        div()
            .id(self.id)
            .test_support()
            .aria_label(said)
            .flex_shrink_0()
            .h(px(53.))
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(12.))
            .border_b_1()
            .border_color(c.line)
            .child(self.mark.size(px(15.)))
            .child(lines)
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(12.))
                    .text_color(c.muted)
                    .child(self.time),
            )
            .child(self.back)
    }
}
