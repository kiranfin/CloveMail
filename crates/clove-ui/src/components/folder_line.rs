//! A folder as a line that says whether it is shown and whether it is a favorite, with a
//! menu for what else can be done with it. Arrows and dragging move it to another place in
//! its list.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, ClickEvent, Div, ElementId, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, Pixels, Point, RenderOnce, Rgba, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled as _, Window, base::Button, base::TestSupportExt as _,
    div, prelude::FluentBuilder as _, px,
};

use super::{
    IconButton, cut_line,
    icon::icon,
    nav_entry_drag::{Place, carried, neighbor_of, reordered},
    shown::shown,
    tick_box::{Tick, tick_box},
};
use crate::{strings, theme};

/// How far each level is set in.
const LEVEL: f32 = 18.;
/// The room of a box or a button, which is also left free where there is none.
const SLOT: f32 = 26.;

type Handler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type MenuHandler = Rc<dyn Fn(Point<Pixels>, &mut Window, &mut App)>;
type MoveHandler = Box<dyn Fn(u64, &mut Window, &mut App)>;

/// One folder in a list where the user decides about it.
#[derive(IntoElement)]
pub struct FolderLine {
    number: u64,
    glyph: &'static str,
    label: SharedString,
    depth: u8,
    /// Whether it is shown, and what flips that; `None` flips nothing.
    shows: Option<(bool, Option<Handler>)>,
    star: Option<(bool, Handler)>,
    menu: Option<MenuHandler>,
    /// What "up" and "down" do; `None` inside at an end of the list.
    arrows: Option<[Option<Handler>; 2]>,
    moved: Option<(Place, MoveHandler)>,
}

impl FolderLine {
    /// `number` tells the lines apart for tests and screen readers.
    pub fn new(number: u64, glyph: &'static str, label: impl Into<SharedString>) -> Self {
        Self {
            number,
            glyph,
            label: shown(label.into()),
            depth: 0,
            shows: None,
            star: None,
            menu: None,
            arrows: None,
            moved: None,
        }
    }

    /// Sets it in by levels below the top.
    #[must_use]
    pub fn depth(mut self, depth: u8) -> Self {
        self.depth = depth;
        self
    }

    /// A box that says whether the folder is shown. Without `on_toggle` it cannot be
    /// changed.
    #[must_use]
    pub fn shows(
        mut self,
        shown: bool,
        on_toggle: Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
    ) -> Self {
        self.shows = Some((shown, on_toggle.map(|act| Box::new(act) as Handler)));
        self
    }

    /// A star that makes it a favorite or none.
    #[must_use]
    pub fn star(
        mut self,
        favorite: bool,
        on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.star = Some((favorite, Box::new(on_toggle)));
        self
    }

    /// Buttons that move the folder one place. Without its act a button is off.
    #[must_use]
    pub fn arrows(
        mut self,
        up: Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
        down: Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
    ) -> Self {
        let up = up.map(|act| Box::new(act) as Handler);
        let down = down.map(|act| Box::new(act) as Handler);
        self.arrows = Some([up, down]);
        self
    }

    /// A button and the right one on the line ask for a menu, with the place for it.
    #[must_use]
    pub fn menu(
        mut self,
        on_menu: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.menu = Some(Rc::new(on_menu));
        self
    }

    /// Lets the line be dragged to another place in its `list`, where it stands `at` and is
    /// known by `key`. `on_move` is told the key of the one let go on this one.
    #[must_use]
    pub fn reorders(
        mut self,
        (list, at, key): (u64, usize, u64),
        on_move: impl Fn(u64, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.moved = Some((Place { list, at, key }, Box::new(on_move)));
        self
    }
}

/// The box before the name.
fn show_box(number: u64, label: &SharedString, shows: (bool, Option<Handler>), cx: &App) -> Button {
    let (checked, on_toggle) = shows;
    let accent = theme::current(cx).colors.accent;
    let enabled = on_toggle.is_some();
    let named = format!("{label}, {}", strings::SHOWN_IN_PANEL);
    let button = Button::new(("folder-shown", number))
        .accessibility_label(SharedString::from(named))
        .selected(checked)
        .aria_toggled(Tick::of(checked).toggled())
        .disabled(!enabled)
        .when(!enabled, |this| this.opacity(0.45))
        .size(px(SLOT))
        .flex_shrink_0()
        .rounded(px(theme::current(cx).radii.control))
        .border_1()
        .border_color(gpui_kit::transparent_black())
        .focus_visible(move |style| style.border_color(accent))
        .child(tick_box(Tick::of(checked), false, cx));
    match on_toggle {
        Some(act) => button.on_click(act),
        None => button,
    }
}

/// "Up" and "down", or their room where the line has none.
fn arrow_buttons(number: u64, arrows: Option<[Option<Handler>; 2]>) -> [AnyElement; 2] {
    let Some([up, down]) = arrows else {
        return [free(), free()];
    };
    [
        ("folder-up", "up", strings::MOVE_UP, up),
        ("folder-down", "down", strings::MOVE_DOWN, down),
    ]
    .map(|(id, glyph, label, act)| {
        let enabled = act.is_some();
        let act = act.unwrap_or_else(|| Box::new(|_, _, _| {}));
        IconButton::new(ElementId::from((id, number)), glyph, label, act)
            .enabled(enabled)
            .into_any_element()
    })
}

/// The room of a button that is not there.
fn free() -> AnyElement {
    div().size(px(SLOT)).flex_shrink_0().into_any_element()
}

/// The line itself, which takes the right button and can be dragged.
fn line_row(
    number: u64,
    right: Option<MenuHandler>,
    moved: Option<(Place, MoveHandler)>,
    label: SharedString,
    accent: Rgba,
) -> Stateful<Div> {
    let row = div()
        .id(("folder-line", number))
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(8.))
        .h(px(30.))
        .border_1()
        .border_color(gpui_kit::transparent_black())
        .when_some(right, |row, act| {
            row.on_mouse_down(MouseButton::Right, move |event, window, cx| {
                // The line must not take the keyboard from the menu it opens.
                window.prevent_default();
                act(event.position, window, cx);
            })
        });
    let Some((place, on_move)) = moved else {
        return row;
    };
    let takes = neighbor_of(place);
    let row = row.can_drop(move |value, _, _| takes(value));
    reordered(carried(row, place, label), place, accent, on_move)
}

impl RenderOnce for FolderLine {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let number = self.number;
        let shows = match self.shows {
            Some(shows) => show_box(number, &self.label, shows, cx).into_any_element(),
            None => free(),
        };
        let star = self.star.map(|(favorite, act)| {
            let label = if favorite {
                strings::NOT_FAVORITE
            } else {
                strings::AS_FAVORITE
            };
            let id = ElementId::from(("folder-star", number));
            IconButton::new(id, "star", label, act)
                .pressed(favorite)
                .into_any_element()
        });
        let (right, label) = (self.menu.clone(), self.label.clone());
        let menu = self.menu.map(|act| {
            let id = ElementId::from(("folder-more", number));
            let act = move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
                act(event.position(), window, cx);
            };
            IconButton::new(id, "more", strings::FOLDER_MENU, act).into_any_element()
        });
        let row = line_row(number, right, self.moved, label, c.accent);
        row.child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap(px(8.))
                .pl(px(LEVEL * f32::from(self.depth)))
                .child(shows)
                .child(icon(self.glyph, c.muted))
                .child(cut_line().flex_1().child(self.label)),
        )
        .children(arrow_buttons(number, self.arrows))
        .child(star.unwrap_or_else(free))
        .child(menu.unwrap_or_else(free))
        .test_support()
    }
}
