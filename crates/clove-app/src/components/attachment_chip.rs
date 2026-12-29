//! A file of a mail: what it is called and how large it is. A click saves it.

use gpui_kit::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, base::Button, div, px,
};

use super::{
    icon::{hint, icon},
    shown::shown,
    spoken::spoken,
};
use crate::theme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A button for one file. Its name comes from a stranger and is cleaned before it is drawn.
#[derive(IntoElement)]
pub struct AttachmentChip {
    id: ElementId,
    name: SharedString,
    size: SharedString,
    /// What a click does, for the tooltip and screen readers.
    does: SharedString,
    on_click: ClickHandler,
}

impl AttachmentChip {
    /// A chip that calls `on_click`; `does` says what that is for.
    pub fn new(
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        size: impl Into<SharedString>,
        does: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            name: shown(name.into()),
            size: size.into(),
            does: does.into(),
            on_click: Box::new(on_click),
        }
    }
}

impl RenderOnce for AttachmentChip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let (c, radius) = (theme.colors.clone(), theme.radii.control);
        let said = spoken([&*self.does, &*self.name, &*self.size]);
        Button::new(self.id)
            .accessibility_label(said)
            .h(px(30.))
            .max_w_full()
            .px(px(12.))
            .gap(px(8.))
            .rounded(px(radius))
            .bg(c.control)
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(c.accent))
            .hover(move |style| style.bg(c.control_hover))
            .tooltip(hint(self.does))
            .on_click(self.on_click)
            .child(icon("clip", c.muted))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.name),
            )
            .child(div().flex_shrink_0().text_color(c.muted).child(self.size))
    }
}
