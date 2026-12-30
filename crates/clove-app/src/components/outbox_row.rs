//! One mail of the outbox: who it is for, what it is about, where it stands and what can be
//! done about it.

use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, Styled as _, Window, base::TestSupportExt as _,
    div, px,
};

use super::{ActionButton, said, shown::shown};
use crate::theme;

/// A row of the outbox.
#[derive(IntoElement)]
pub struct OutboxRow {
    id: ElementId,
    mark: AnyElement,
    recipients: SharedString,
    subject: SharedString,
    state: SharedString,
    bad: bool,
    actions: Vec<ActionButton>,
}

impl OutboxRow {
    /// A row with no button yet.
    pub fn new(
        id: impl Into<ElementId>,
        mark: impl IntoElement,
        recipients: impl Into<SharedString>,
        subject: impl Into<SharedString>,
        state: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            mark: mark.into_any_element(),
            recipients: shown(recipients.into()),
            subject: shown(subject.into()),
            state: state.into(),
            bad: false,
            actions: Vec::new(),
        }
    }

    /// Draws the state as something that went wrong.
    #[must_use]
    pub fn bad(mut self, bad: bool) -> Self {
        self.bad = bad;
        self
    }

    /// A button at the end of the row.
    #[must_use]
    pub fn action(mut self, button: ActionButton) -> Self {
        self.actions.push(button);
        self
    }
}

impl RenderOnce for OutboxRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let c = &theme.colors;
        let state = if self.bad { c.bad } else { c.muted };
        let head = div()
            .flex()
            .gap(px(8.))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.recipients),
            )
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_color(c.muted)
                    .child(self.subject),
            );
        let words = div()
            .flex_1()
            .min_w_0()
            .child(head)
            .child(said(self.state).text_size(px(12.)).text_color(state));
        div()
            .id(self.id)
            .test_support()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(10.))
            .py(px(8.))
            .rounded(px(theme.radii.row))
            .border_1()
            .border_color(c.line)
            .child(self.mark)
            .child(words)
            .children(self.actions)
    }
}
