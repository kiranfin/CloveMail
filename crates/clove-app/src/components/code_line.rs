//! A code to sign in: who sent it, the code large, how old it is and a button to copy it.

use gpui_kit::{
    App, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, Styled as _, Window, base::TestSupportExt as _, div, px,
};

use super::{ActionButton, icon, said, shown::shown};
use crate::theme;

/// One code.
#[derive(IntoElement)]
pub struct CodeLine {
    id: ElementId,
    from: SharedString,
    code: SharedString,
    age: SharedString,
    copy: ActionButton,
}

impl CodeLine {
    /// A line that says `from` whom the `code` is and how old.
    pub fn new(
        id: impl Into<ElementId>,
        from: impl Into<SharedString>,
        code: impl Into<SharedString>,
        age: impl Into<SharedString>,
        copy: ActionButton,
    ) -> Self {
        Self {
            id: id.into(),
            from: shown(from.into()),
            code: shown(code.into()),
            age: age.into(),
            copy,
        }
    }
}

impl RenderOnce for CodeLine {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let c = &theme.colors;
        div()
            .id(self.id)
            .test_support()
            .flex_shrink_0()
            .h(px(44.))
            .px(px(12.))
            .flex()
            .items_center()
            .gap(px(10.))
            .rounded(px(theme.radii.row))
            .border_1()
            .border_color(c.line)
            .child(icon("lock", c.accent).size(px(15.)).flex_shrink_0())
            .child(said(self.from).min_w_0().truncate())
            .child(
                said(self.code)
                    .flex_shrink_0()
                    .text_size(px(16.))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(
                said(self.age)
                    .flex_1()
                    .text_size(px(12.))
                    .text_color(c.muted),
            )
            .child(self.copy)
    }
}
