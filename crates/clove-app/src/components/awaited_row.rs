//! One own mail that waits for an answer: the subject, and below it whom it went to and how
//! long ago.

use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, Styled as _, Window, base::Button, div, px,
};

use super::{shown::shown, spoken::spoken};
use crate::theme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A mail that waits, to open it.
#[derive(IntoElement)]
pub struct AwaitedRow {
    id: ElementId,
    subject: SharedString,
    detail: SharedString,
    on_click: ClickHandler,
}

impl AwaitedRow {
    /// `detail` says whom and since when.
    pub fn new(
        id: impl Into<ElementId>,
        subject: impl Into<SharedString>,
        detail: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            subject: shown(subject.into()),
            detail: shown(detail.into()),
            on_click: Box::new(on_click),
        }
    }
}

impl RenderOnce for AwaitedRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let (c, radius) = (theme.colors.clone(), theme.radii.row);
        Button::new(self.id)
            .accessibility_label(spoken([self.subject.as_ref(), self.detail.as_ref()]))
            .w_full()
            .flex_shrink_0()
            .px(px(9.))
            .py(px(6.))
            .justify_start()
            .rounded(px(radius))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(c.accent))
            .hover(move |style| style.bg(c.control))
            .on_click(self.on_click)
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .line_height(px(17.))
                    .child(div().truncate().text_color(c.text).child(self.subject))
                    .child(
                        div()
                            .truncate()
                            .text_size(px(12.))
                            .text_color(c.muted)
                            .child(self.detail),
                    ),
            )
    }
}
