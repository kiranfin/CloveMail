//! How round the corners are, by the radius tokens of the design system.

use clove_core::Corners;

/// Corner radii in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Radii {
    /// Rows of lists.
    pub row: f32,
    /// Buttons and fields.
    pub control: f32,
    /// Menus and small floating cards.
    pub menu: f32,
    /// Panels.
    pub panel: f32,
    /// Dialogs.
    pub dialog: f32,
}

impl Radii {
    /// The radii of one corner choice.
    #[must_use]
    pub const fn of(corners: Corners) -> Self {
        let (row, control, menu, panel, dialog) = match corners {
            Corners::Eckig => (3., 4., 4., 4., 6.),
            Corners::Weich => (8., 8., 11., 12., 14.),
            Corners::Rund => (13., 13., 16., 20., 22.),
        };
        Self {
            row,
            control,
            menu,
            panel,
            dialog,
        }
    }
}
