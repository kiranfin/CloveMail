//! A few named choices with a picture, side by side in three columns, so that all are seen at
//! once.

use std::rc::Rc;

use gpui_kit::{
    App, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    Styled as _, Window, base::Button, div, prelude::FluentBuilder as _, px,
};

use super::Tile;
use crate::theme;

const COLUMNS: usize = 3;

type PickHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Equally wide tiles of which exactly one is chosen.
#[derive(IntoElement)]
pub struct PickGrid {
    id: &'static str,
    choices: Vec<Tile>,
    chosen: usize,
    on_pick: PickHandler,
}

impl PickGrid {
    /// `on_pick` receives the position of the clicked tile.
    pub fn new(
        id: &'static str,
        choices: Vec<Tile>,
        chosen: usize,
        on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            choices,
            chosen,
            on_pick: Rc::new(on_pick),
        }
    }

    fn tile(&self, index: usize, choice: Tile, cx: &App) -> Button {
        let theme = theme::current(cx);
        let (c, radius) = (&theme.colors, theme.radii.control);
        let (accent, hover) = (c.accent, c.control);
        let chosen = index == self.chosen;
        let on_pick = Rc::clone(&self.on_pick);
        Button::new((self.id, index))
            .accessibility_label(choice.label.clone())
            .selected(chosen)
            .flex_1()
            .min_w_0()
            .h(px(56.))
            .flex_col()
            .gap(px(4.))
            .rounded(px(radius))
            .border_1()
            .border_color(if chosen { c.accent } else { c.line })
            .when(chosen, |this| {
                this.bg(c.selection).font_weight(FontWeight::SEMIBOLD)
            })
            .when(!chosen, |this| this.hover(move |style| style.bg(hover)))
            .focus_visible(move |style| style.border_color(accent))
            .on_click(move |_, window, cx| on_pick(index, window, cx))
            .child(choice.picture)
            .child(choice.label)
    }
}

impl RenderOnce for PickGrid {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let choices = std::mem::take(&mut self.choices);
        let choices = choices.into_iter().enumerate();
        let mut tiles: Vec<_> = choices
            .map(|(index, choice)| self.tile(index, choice, cx))
            .collect();
        let mut rows = Vec::new();
        while !tiles.is_empty() {
            let row: Vec<_> = tiles.drain(..tiles.len().min(COLUMNS)).collect();
            rows.push(div().flex().gap(px(6.)).children(row));
        }
        div().flex().flex_col().w_full().gap(px(6.)).children(rows)
    }
}
