//! A color to choose, large enough to be judged, with a ring around the chosen one.

use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, base::Button, div, px,
};

use super::icon::hint;
use crate::theme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Width and height with the ring.
const SIZE: f32 = 32.;

/// One choice of a row. `label` is its tooltip and its name for screen readers.
#[derive(IntoElement)]
pub struct ColorDot {
    id: ElementId,
    label: SharedString,
    picture: AnyElement,
    chosen: bool,
    round: bool,
    on_click: ClickHandler,
}

impl ColorDot {
    /// A square dot that shows `picture`, which fills it.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        picture: AnyElement,
        chosen: bool,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            picture,
            chosen,
            round: false,
            on_click: Box::new(on_click),
        }
    }

    /// A circle instead of a square.
    #[must_use]
    pub fn round(mut self) -> Self {
        self.round = true;
        self
    }
}

impl RenderOnce for ColorDot {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let (accent, strong) = (theme.colors.accent, theme.colors.line_strong);
        let radius = if self.round {
            SIZE
        } else {
            theme.radii.control
        };
        let ring = if self.chosen {
            accent
        } else {
            gpui_kit::transparent_black().into()
        };
        Button::new(self.id)
            .accessibility_label(self.label.clone())
            .selected(self.chosen)
            .size(px(SIZE))
            .p(px(1.))
            .flex_shrink_0()
            .rounded(px(radius))
            .border_2()
            .border_color(ring)
            .focus_visible(move |style| style.border_color(strong))
            .tooltip(hint(self.label))
            .on_click(self.on_click)
            .child(div().size_full().child(self.picture))
    }
}
