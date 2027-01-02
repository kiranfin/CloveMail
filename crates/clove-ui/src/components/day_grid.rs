//! The days of a month to choose one from, in weeks that start on Monday.

use std::rc::Rc;

use gpui_kit::{
    App, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, Styled as _, Window, base::Button, div, prelude::FluentBuilder as _, px,
};

use super::{IconButton, said};
use crate::{strings, theme};

/// Width and height of one day.
const DAY: f32 = 36.;

/// One field of the grid.
pub struct DayCell {
    /// The number of the day in its month.
    pub number: i8,
    /// Said for it, the whole date.
    pub said: SharedString,
    /// It belongs to the shown month.
    pub inside: bool,
    /// It can be chosen.
    pub open: bool,
    /// It is the chosen one.
    pub chosen: bool,
}

type Pick = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type Turn = Rc<dyn Fn(i32, &mut Window, &mut App)>;

/// A month with arrows to the one before and after.
#[derive(IntoElement)]
pub struct DayGrid {
    title: SharedString,
    days: Vec<DayCell>,
    on_pick: Pick,
    on_turn: Turn,
}

impl DayGrid {
    /// `days` are whole weeks. `on_pick` gets the place of a day among them, `on_turn` -1
    /// or 1 for the month before or after.
    pub fn new(
        title: impl Into<SharedString>,
        days: Vec<DayCell>,
        on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
        on_turn: impl Fn(i32, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            days,
            on_pick: Rc::new(on_pick),
            on_turn: Rc::new(on_turn),
        }
    }
}

fn arrow(
    id: &'static str,
    glyph: &'static str,
    label: strings::Text,
    by: i32,
    turn: &Turn,
) -> IconButton {
    let turn = Rc::clone(turn);
    IconButton::new(id, glyph, label.get(), move |_, window, cx| {
        turn(by, window, cx);
    })
}

fn day(place: usize, cell: DayCell, on_pick: &Pick, cx: &App) -> Button {
    let theme = theme::current(cx);
    let (c, radius) = (theme.colors.clone(), theme.radii.control);
    let pick = Rc::clone(on_pick);
    let text = match (cell.chosen, cell.inside && cell.open) {
        (true, _) => c.primary_ink,
        (false, true) => c.text,
        (false, false) => c.muted,
    };
    Button::new(("day", u64::try_from(place).unwrap_or_default()))
        .focusable(false)
        .accessibility_label(cell.said)
        .selected(cell.chosen)
        .disabled(!cell.open)
        .size(px(DAY))
        .rounded(px(radius))
        .text_color(text)
        .when(!cell.open, |this| this.opacity(0.45))
        .when(cell.chosen, |this| {
            this.bg(c.primary).font_weight(FontWeight::SEMIBOLD)
        })
        .when(cell.open && !cell.chosen, |this| {
            this.hover(move |style| style.bg(c.control_hover))
        })
        .on_click(move |_, window, cx| pick(place, window, cx))
        .child(SharedString::from(cell.number.to_string()))
}

impl RenderOnce for DayGrid {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let muted = theme::current(cx).colors.muted;
        let head = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(said(self.title).flex_1().font_weight(FontWeight::MEDIUM))
            .child(arrow(
                "month-before",
                "left",
                strings::MONTH_BEFORE,
                -1,
                &self.on_turn,
            ))
            .child(arrow(
                "month-after",
                "chevron",
                strings::MONTH_AFTER,
                1,
                &self.on_turn,
            ));
        let weekdays = strings::SHORT_WEEKDAYS.map(|name| {
            div()
                .w(px(DAY))
                .flex()
                .justify_center()
                .text_size(px(12.))
                .text_color(muted)
                .child(name.get())
        });
        let on_pick = self.on_pick;
        let days = self.days.into_iter().enumerate();
        let days = days.map(|(place, cell)| day(place, cell, &on_pick, cx));
        div()
            .w(px(DAY * 7.))
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(head)
            .child(div().flex().children(weekdays))
            .child(div().flex().flex_wrap().children(days))
            .into_any_element()
    }
}
