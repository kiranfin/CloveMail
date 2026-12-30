//! One filter of the search: offered in outline, or switched on with a cross that takes it off.

use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, Styled as _, Window, base::Button, div, prelude::FluentBuilder as _,
    px,
};

use super::{icon::icon, shown::shown};
use crate::theme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A filter that can be pressed.
#[derive(IntoElement)]
pub struct FilterChip {
    id: ElementId,
    label: SharedString,
    active: bool,
    menu: bool,
    on_click: ClickHandler,
}

impl FilterChip {
    /// A chip that calls `on_click`. The label may come from a mail server and is cleaned.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            active: false,
            menu: false,
            on_click: Box::new(on_click),
        }
    }

    /// Switched on: a click takes the filter off again.
    #[must_use]
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// A click opens a choice.
    #[must_use]
    pub fn menu(mut self) -> Self {
        self.menu = true;
        self
    }
}

impl RenderOnce for FilterChip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let (accent, hover) = (c.accent, c.control);
        let label = shown(self.label);
        let sign = match (self.active, self.menu) {
            (true, _) => Some("close"),
            (false, true) => Some("down"),
            (false, false) => None,
        };
        Button::new(self.id)
            .accessibility_label(label.clone())
            .selected(self.active)
            .h(px(26.))
            .max_w(px(220.))
            .gap(px(5.))
            .px(px(9.))
            .rounded(px(theme::current(cx).radii.control))
            .border_1()
            .border_color(if self.active { c.line_strong } else { c.line })
            .text_color(if self.active { c.text } else { c.muted })
            .when(self.active, |this| this.bg(c.control))
            .focus_visible(move |style| style.border_color(accent))
            .hover(move |style| style.bg(hover))
            .on_click(self.on_click)
            .child(div().min_w_0().truncate().child(label))
            .children(sign.map(|sign| icon(sign, c.muted)))
    }
}
