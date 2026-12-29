//! The label that follows the pointer while something is dragged.

use gpui_kit::{
    Context, FontWeight, IntoElement, ParentElement as _, Pixels, Point, Render, SharedString,
    Styled as _, Window, div, px,
};

use super::{floating, shown::shown};
use crate::theme;

/// How far the label sits from the tip of the pointer, so that it never covers the target.
const CHIP_GAP: f32 = 12.;

/// A card with the name of what is dragged.
pub struct DragChip {
    label: SharedString,
    /// Where inside the dragged element it was grabbed.
    grab: Point<Pixels>,
}

impl DragChip {
    /// A chip saying `label`, for an element grabbed at `grab`.
    #[must_use]
    pub fn new(label: impl Into<SharedString>, grab: Point<Pixels>) -> Self {
        Self {
            label: shown(label.into()),
            grab,
        }
    }
}

impl Render for DragChip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::current(cx);
        let text = theme.colors.text;
        let family = theme.appearance.typeface.interface_family();
        let radius = theme.radii.control;
        let chip = floating(cx)
            .px(px(10.))
            .py(px(5.))
            .text_color(text)
            .font_family(family)
            .rounded(px(radius))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .child(self.label.clone());
        // The toolkit places this view where the dragged element would be; the padding
        // moves the chip from there to the pointer.
        div()
            .pl(self.grab.x + px(CHIP_GAP))
            .pt(self.grab.y + px(CHIP_GAP))
            .child(chip)
    }
}
