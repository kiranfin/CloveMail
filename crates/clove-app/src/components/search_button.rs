//! What opens the search: it looks like the field that then appears.

use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, RenderOnce, SharedString, Styled as _, Window, base::Button, div,
    prelude::FluentBuilder as _, px,
};

use super::cut_line;
use super::icon::icon;
use crate::theme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Wide enough for the word and its keys.
const WIDTH: f32 = 180.;
/// How far a full toolbar may press it together.
const MIN_WIDTH: f32 = 140.;

#[derive(IntoElement)]
struct SearchButton {
    id: ElementId,
    label: SharedString,
    keys: Option<SharedString>,
    on_click: ClickHandler,
}

/// A field to click on, with a magnifier, `label` and the keys that do the same. It does not
/// take the keyboard, so that the search knows where it was.
pub fn search_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    keys: Option<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    SearchButton {
        id: id.into(),
        label: label.into(),
        keys,
        on_click: Box::new(on_click),
    }
    .into_any_element()
}

impl RenderOnce for SearchButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let keys = self.keys.map(|keys| div().flex_shrink_0().child(keys));
        Button::new(self.id)
            .accessibility_label(self.label.clone())
            // Tab comes to it, but a click leaves the keyboard where it is.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(c.accent))
            .w(px(WIDTH))
            .h(px(30.))
            .flex_shrink(1.)
            .min_w(px(MIN_WIDTH))
            .justify_start()
            .gap(px(8.))
            .px(px(10.))
            .rounded(px(theme::current(cx).radii.control))
            .bg(c.control)
            .text_color(c.muted)
            .hover(move |style| style.bg(c.control_hover))
            .on_click(self.on_click)
            .child(icon("search", c.muted))
            .child(cut_line().flex_1().child(self.label))
            .when_some(keys, gpui_kit::ParentElement::child)
    }
}
