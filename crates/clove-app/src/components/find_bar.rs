//! The small card that looks through an open mail: the field, which match of how many, the
//! arrows and the cross.

use gpui_kit::{
    App, ClickEvent, Entity, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, Styled as _, Window, base::TestSupportExt as _, component::input::Input, div, px,
};

use super::{IconButton, said::told, text_field::FieldState, text_menu::field_menu};
use crate::{strings, theme};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The bar.
#[derive(IntoElement)]
pub struct FindBar {
    state: Entity<FieldState>,
    count: SharedString,
    steps: bool,
    on_back: ClickHandler,
    on_next: ClickHandler,
    on_close: ClickHandler,
}

impl FindBar {
    /// `count` says which match of how many, and `steps` whether there is one to step to.
    pub fn new(
        state: &Entity<FieldState>,
        count: impl Into<SharedString>,
        steps: bool,
        on_back: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        on_next: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            state: state.clone(),
            count: count.into(),
            steps,
            on_back: Box::new(on_back),
            on_next: Box::new(on_next),
            on_close: Box::new(on_close),
        }
    }
}

impl RenderOnce for FindBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let (c, radius) = (theme.colors.clone(), theme.radii.control);
        let menu = theme.radii.menu;
        let field = div()
            .w(px(200.))
            .h(px(28.))
            .flex()
            .items_center()
            .px(px(2.))
            .rounded(px(radius))
            .border_1()
            .border_color(c.line)
            .bg(c.bg)
            .child(
                Input::new(&self.state)
                    .aria_label(strings::FIND_IN_MAIL.get())
                    .context_menu(field_menu(&self.state))
                    .appearance(false),
            );
        let count = div()
            .min_w(px(64.))
            .px(px(6.))
            .text_size(px(12.))
            .text_color(c.muted)
            .child(
                told(div().id("find-count"), self.count.clone())
                    .child(self.count)
                    .test_support(),
            );
        let back = IconButton::new("find-back", "up", strings::FIND_BEFORE, self.on_back);
        let next = IconButton::new("find-next", "down", strings::FIND_NEXT, self.on_next);
        let close = IconButton::new("find-close", "close", strings::FIND_CLOSE, self.on_close);
        div()
            .id("find-bar")
            .test_support()
            .occlude()
            .flex()
            .items_center()
            .gap(px(2.))
            .p(px(5.))
            .rounded(px(menu))
            .border_1()
            .border_color(c.line)
            .bg(c.float)
            .child(field)
            .child(count)
            .child(back.enabled(self.steps))
            .child(next.enabled(self.steps))
            .child(close)
    }
}
