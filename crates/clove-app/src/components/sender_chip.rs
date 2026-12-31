//! One address a mail can be written from.

use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, Styled as _, Svg, Window, base::Button, prelude::FluentBuilder as _,
    px,
};

use super::cut_line;
use super::shown::shown;
use crate::theme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The mark of an address and the address itself; the chosen one is tinted.
#[derive(IntoElement)]
pub struct SenderChip {
    id: ElementId,
    mark: Svg,
    address: SharedString,
    chosen: bool,
    on_click: ClickHandler,
}

impl SenderChip {
    /// A chip that calls `on_click`.
    pub fn new(
        id: impl Into<ElementId>,
        mark: Svg,
        address: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            mark,
            address: shown(address.into()),
            chosen: false,
            on_click: Box::new(on_click),
        }
    }

    /// Marks the address the mail is written from.
    #[must_use]
    pub fn chosen(mut self, chosen: bool) -> Self {
        self.chosen = chosen;
        self
    }
}

impl RenderOnce for SenderChip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let (c, radius) = (theme.colors.clone(), theme.radii.control);
        let chosen = self.chosen;
        Button::new(self.id)
            .accessibility_label(self.address.clone())
            .selected(chosen)
            .h(px(26.))
            .px(px(9.))
            .gap(px(7.))
            .rounded(px(radius))
            .border_1()
            .border_color(if chosen { c.line_strong } else { c.line })
            .focus_visible(move |style| style.border_color(c.accent))
            .text_color(if chosen { c.text } else { c.muted })
            .when(chosen, |this| this.bg(c.control_hover))
            .hover(move |style| style.bg(if chosen { c.control_hover } else { c.control }))
            .on_click(self.on_click)
            .child(self.mark)
            .child(cut_line().child(self.address))
    }
}
