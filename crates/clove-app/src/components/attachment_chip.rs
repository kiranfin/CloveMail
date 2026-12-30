//! A file of a mail: what it is called and how large it is. What a click does, and what stands
//! beside it, is up to the view.

use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, base::Button, base::TestSupportExt as _, div, px,
};

use super::{
    icon::{hint, icon},
    shown::shown,
    spoken::spoken,
};
use crate::theme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// One file. Its name may come from a stranger and is cleaned before it is drawn.
#[derive(IntoElement)]
pub struct AttachmentChip {
    id: ElementId,
    name: SharedString,
    size: SharedString,
    /// What a click does, for the tooltip and screen readers.
    click: Option<(SharedString, ClickHandler)>,
    beside: Option<AnyElement>,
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
            click: Some((does.into(), Box::new(on_click))),
            ..Self::still(id, name, size)
        }
    }

    /// A chip that only says which file is there.
    pub fn still(
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        size: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            name: shown(name.into()),
            size: size.into(),
            click: None,
            beside: None,
        }
    }

    /// Something else to do with the file, behind the chip.
    #[must_use]
    pub fn beside(mut self, action: impl IntoElement) -> Self {
        self.beside = Some(action.into_any_element());
        self
    }
}

impl RenderOnce for AttachmentChip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let (c, radius) = (theme.colors.clone(), theme.radii.control);
        let name = div()
            .min_w_0()
            .truncate()
            .font_weight(FontWeight::MEDIUM)
            .child(self.name.clone());
        let size = div()
            .flex_shrink_0()
            .text_color(c.muted)
            .child(self.size.clone());
        let parts = [
            icon("clip", c.muted).into_any_element(),
            name.into_any_element(),
            size.into_any_element(),
        ];
        let chip = match self.click {
            Some((does, on_click)) => Button::new(self.id)
                .accessibility_label(spoken([&*does, &*self.name, &*self.size]))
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
                .tooltip(hint(does))
                .on_click(on_click)
                .children(parts)
                .into_any_element(),
            None => div()
                .id(self.id)
                .test_support()
                .flex()
                .items_center()
                .h(px(30.))
                .min_w_0()
                .px(px(12.))
                .gap(px(8.))
                .rounded(px(radius))
                .bg(c.control)
                .children(parts)
                .into_any_element(),
        };
        div()
            .flex()
            .items_center()
            .min_w_0()
            .gap(px(2.))
            .child(chip)
            .children(self.beside)
    }
}
