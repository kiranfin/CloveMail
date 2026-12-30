//! One draft of the list: who it is for, what about, and when it was last saved.

use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, Styled as _, Svg, Window, base::Button, div, px,
};

use super::shown::shown;
use crate::theme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The row opens the draft; an action may stand at its end and do something else with it.
#[derive(IntoElement)]
pub struct DraftRow {
    id: ElementId,
    mark: Svg,
    recipient: SharedString,
    subject: SharedString,
    date: SharedString,
    action: Option<AnyElement>,
    on_click: ClickHandler,
}

impl DraftRow {
    /// `mark` is that of the sending address.
    pub fn new(
        id: impl Into<ElementId>,
        mark: Svg,
        recipient: impl Into<SharedString>,
        subject: impl Into<SharedString>,
        date: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            mark,
            recipient: shown(recipient.into()),
            subject: shown(subject.into()),
            date: date.into(),
            action: None,
            on_click: Box::new(on_click),
        }
    }

    /// Something else to do with the draft, at the end of the row.
    #[must_use]
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl RenderOnce for DraftRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let (c, radius) = (theme.colors.clone(), theme.radii.row);
        let said = format!("{}, {}, {}", self.recipient, self.subject, self.date);
        let lines = div()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.recipient),
            )
            .child(div().truncate().text_color(c.muted).child(self.subject));
        let open = Button::new(self.id)
            .accessibility_label(said)
            .flex_1()
            .min_w_0()
            .h(px(52.))
            .justify_start()
            .gap(px(10.))
            .px(px(10.))
            .rounded(px(radius))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(c.accent))
            .hover(move |style| style.bg(c.control))
            .on_click(self.on_click)
            .child(self.mark)
            .child(lines)
            .child(div().flex_shrink_0().text_color(c.muted).child(self.date));
        div().flex().items_center().gap(px(4.)).child(open).child(
            self.action
                .unwrap_or_else(|| div().size(px(26.)).into_any_element()),
        )
    }
}
