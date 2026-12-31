//! All a second start shows: that Clove Mail runs already.

use gpui_kit::{Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div};

use crate::{
    components::{ActionButton, ButtonKind, state_screen},
    strings, theme,
};

/// The window of a second start.
pub(crate) struct SecondStart;

impl Render for SecondStart {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let close = ActionButton::new("second-close", strings::CLOSE, ButtonKind::Primary)
            .on_click(|_, _, cx| cx.quit());
        let detail = vec![strings::ALREADY_RUNNING_DETAIL.into()];
        let screen = state_screen(
            "already-running",
            None,
            strings::ALREADY_RUNNING,
            detail,
            vec![close],
            cx,
        );
        let c = &theme::current(cx).colors;
        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_center()
            .bg(c.bg)
            .text_color(c.text)
            .text_size(gpui_kit::px(13.))
            .font_family(theme::current(cx).appearance.typeface.interface_family())
            .child(screen)
    }
}
