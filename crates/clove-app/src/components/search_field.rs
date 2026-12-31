//! The field of the search: a magnifier, what is typed and a cross that ends the search.

use gpui_kit::{
    App, Entity, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, Styled as _, Window, base::TestSupportExt as _, component::input::Input, div, px,
};

use super::{IconButton, icon::icon, text_field::FieldState, text_menu::field_menu};
use crate::theme;

type CloseHandler = Box<dyn Fn(&mut Window, &mut App)>;

/// The search field.
#[derive(IntoElement)]
pub struct SearchField {
    state: Entity<FieldState>,
    label: SharedString,
    close: SharedString,
    on_close: CloseHandler,
}

impl SearchField {
    /// `label` names the field, `close` the cross that calls `on_close`.
    pub fn new(
        state: &Entity<FieldState>,
        label: impl Into<SharedString>,
        close: impl Into<SharedString>,
        on_close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            state: state.clone(),
            label: label.into(),
            close: close.into(),
            on_close: Box::new(on_close),
        }
    }
}

impl RenderOnce for SearchField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let focused = gpui_kit::Focusable::focus_handle(self.state.read(cx), cx).is_focused(window);
        let on_close = self.on_close;
        let cross = IconButton::new("search-close", "close", self.close, move |_, window, cx| {
            on_close(window, cx);
        });
        div()
            .id("search-field")
            .test_support()
            .w_full()
            .h(px(30.))
            .flex()
            .items_center()
            .gap(px(4.))
            .pl(px(10.))
            .pr(px(1.))
            .rounded(px(theme::current(cx).radii.control))
            .border_1()
            .border_color(if focused { c.accent } else { c.line })
            .bg(c.bg)
            .child(icon("search", c.muted))
            .child(
                div().flex_1().min_w_0().child(
                    Input::new(&self.state)
                        .aria_label(self.label)
                        .context_menu(field_menu(&self.state))
                        .appearance(false),
                ),
            )
            .child(cross)
    }
}
