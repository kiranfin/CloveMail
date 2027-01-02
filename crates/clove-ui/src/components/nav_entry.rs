//! An entry of the side panel, with its name or only its icon.

use gpui_kit::{
    App, ClickEvent, Div, ElementId, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, ParentElement as _, Pixels, Point, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled as _, Svg, Window, base::Button, div,
    prelude::FluentBuilder as _, px,
};

use super::{cut_line, cut_small};
use super::{
    icon::{hint, icon},
    nav_entry_drag::{Landing, Place, carried, landing},
    shown::shown,
};
use crate::{
    strings,
    theme::{self, Palette},
};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type MenuHandler = Box<dyn Fn(Point<Pixels>, &mut Window, &mut App)>;

/// How far each level below an address is set in, and the first one.
const FIRST_LEVEL: f32 = 28.;
const LEVEL: f32 = 16.;

/// Height of an entry.
pub const NAV_ENTRY: f32 = 32.;
/// Height of an entry with a second line.
pub const NAV_ENTRY_TALL: f32 = 46.;

/// The button that shows what belongs below an entry.
struct Fold {
    open: bool,
    on_toggle: ClickHandler,
}

/// An icon and a name, with the number of unread mails. In a folded panel the name is the
/// tooltip.
#[derive(IntoElement)]
pub struct NavEntry {
    id: ElementId,
    icon: Svg,
    label: SharedString,
    /// A quiet second line. A folded panel has none.
    detail: Option<SharedString>,
    count: Option<usize>,
    /// Something about it needs a look, in words.
    mark: Option<SharedString>,
    current: bool,
    /// Only the icon.
    narrow: bool,
    /// How many levels it is set in below the entry it belongs to.
    depth: u8,
    fold: Option<Fold>,
    /// One entry of a list that is one stop of the keyboard, and whether the keys are on
    /// it.
    listed: Option<bool>,
    on_click: ClickHandler,
    on_menu: Option<MenuHandler>,
    landings: Vec<Landing>,
    /// Where it stands in its list, if it can be dragged to another place.
    carried: Option<Place>,
}

impl NavEntry {
    /// An entry that calls `on_click`.
    pub fn new(
        id: impl Into<ElementId>,
        icon: Svg,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            icon,
            label: shown(label.into()),
            detail: None,
            count: None,
            mark: None,
            current: false,
            narrow: false,
            depth: 0,
            fold: None,
            listed: None,
            on_click: Box::new(on_click),
            on_menu: None,
            landings: Vec::new(),
            carried: None,
        }
    }

    /// Says more in a small second line, which makes the entry taller.
    #[must_use]
    pub fn detail(mut self, detail: Option<SharedString>) -> Self {
        self.detail = detail.map(shown);
        self
    }

    /// A number at the right end; none for nothing.
    #[must_use]
    pub fn count(mut self, count: usize) -> Self {
        self.count = (count > 0).then_some(count);
        self
    }

    /// A quiet sign that something needs a look. `hint` says what.
    #[must_use]
    pub fn mark(mut self, hint: Option<impl Into<SharedString>>) -> Self {
        self.mark = hint.map(Into::into);
        self
    }

    /// Marks the entry on screen.
    #[must_use]
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    /// Called when the right button goes down, with the place for the menu.
    #[must_use]
    pub fn on_menu(
        mut self,
        on_menu: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_menu = Some(Box::new(on_menu));
        self
    }

    /// Takes a dragged `T` that `accepts` says yes to.
    #[must_use]
    pub fn takes<T: 'static>(
        mut self,
        accepts: impl Fn(&T) -> bool + 'static,
        on_drop: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.landings.push(Landing::ringed(accepts, on_drop));
        self
    }

    /// Lets the entry be dragged to another place in its `list`, where it stands `at` and is
    /// known by `key`. `on_move` is told the key of the one let go on this one.
    #[must_use]
    pub fn reorders(
        mut self,
        (list, at, key): (u64, usize, u64),
        on_move: impl Fn(u64, &mut Window, &mut App) + 'static,
    ) -> Self {
        let place = Place { list, at, key };
        self.carried = Some(place);
        self.landings.push(Landing::reordering(place, on_move));
        self
    }

    /// Makes it part of a list that takes the keyboard as a whole; `cursor` rings it.
    #[must_use]
    pub fn listed(mut self, cursor: bool) -> Self {
        self.listed = Some(cursor);
        self
    }

    /// Shows only the icon, for a folded panel.
    #[must_use]
    pub fn icon_only(mut self, icon_only: bool) -> Self {
        self.narrow = icon_only;
        self
    }

    /// Sets the entry in by levels below the one it belongs to; a folded panel has none.
    #[must_use]
    pub fn depth(mut self, depth: u8) -> Self {
        self.depth = depth;
        self
    }

    /// Adds the button at the end that shows or hides what belongs below; `on_toggle` does
    /// it. A folded panel has none.
    #[must_use]
    pub fn fold(
        mut self,
        open: bool,
        on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.fold = Some(Fold {
            open,
            on_toggle: Box::new(on_toggle),
        });
        self
    }
}

impl NavEntry {
    fn height(&self) -> f32 {
        if self.detail.is_some() && !self.narrow {
            NAV_ENTRY_TALL
        } else {
            NAV_ENTRY
        }
    }

    /// All it says, for a screen reader.
    fn named(&self) -> SharedString {
        let count = self.count.map(|count| count.to_string());
        let said = [Some(&self.label), self.detail.as_ref(), self.mark.as_ref()];
        let mut said: Vec<&str> = said.into_iter().flatten().map(AsRef::as_ref).collect();
        said.extend(count.as_deref());
        said.join(", ").into()
    }

    /// What a folded panel leaves out, else the second line, which may be cut off.
    fn tip(&self) -> Option<SharedString> {
        if self.narrow {
            Some(self.named())
        } else {
            self.detail.clone()
        }
    }
}

/// The arrow of an entry with more below it. Its click is not one on the entry.
fn arrow(id: ElementId, fold: Fold, c: &Palette) -> Button {
    let (glyph, label) = if fold.open {
        ("down", strings::HIDE_FOLDERS)
    } else {
        ("chevron", strings::SHOW_FOLDERS)
    };
    let on_toggle = fold.on_toggle;
    let hover = c.control_hover;
    Button::new((id, "fold"))
        .focusable(false)
        .accessibility_label(label)
        .size(px(18.))
        .flex_shrink_0()
        .rounded(px(4.))
        .hover(move |style| style.bg(hover))
        .on_click(move |event, window, cx| {
            cx.stop_propagation();
            on_toggle(event, window, cx);
        })
        .child(icon(glyph, c.muted).size(px(13.)))
}

/// The name, and below it what says more.
fn words(label: SharedString, detail: Option<SharedString>, c: &Palette) -> Div {
    let detail = detail.map(|detail| {
        cut_small()
            .text_size(px(11.))
            .font_weight(FontWeight::NORMAL)
            .text_color(c.muted)
            .child(detail)
    });
    let label = cut_line().child(label);
    div().flex_1().min_w_0().child(label).children(detail)
}

fn on_right_click(entry: Button, on_menu: MenuHandler) -> Button {
    entry.on_mouse_down(
        MouseButton::Right,
        move |event: &MouseDownEvent, window, cx| {
            // The entry must not take the keyboard from the menu it opens.
            window.prevent_default();
            on_menu(event.position, window, cx);
        },
    )
}

impl RenderOnce for NavEntry {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let current = self.current;
        let (c, radius) = (theme.colors.clone(), theme.radii.row);
        let narrow = self.narrow;
        let (height, named, tip) = (self.height(), self.named(), self.tip());
        let inset =
            (!narrow && self.depth > 0).then(|| FIRST_LEVEL + LEVEL * f32::from(self.depth - 1));
        let fold = self.fold.filter(|_| !narrow);
        let fold = fold.map(|fold| arrow(self.id.clone(), fold, &c));
        let mark = self
            .mark
            .is_some()
            .then(|| icon("warn", c.important).size(px(13.)));
        // A folded panel has no room beside the icon, so the sign takes its place.
        let sign = match &mark {
            Some(_) if narrow => icon("warn", c.important),
            _ => self.icon,
        };
        let ring = match self.listed {
            Some(true) => c.accent.into(),
            _ => gpui_kit::transparent_black(),
        };
        let (carry, dragged) = (self.carried, self.label.clone());
        let landings = self.landings;
        Button::new(self.id)
            .focusable(self.listed.is_none())
            .accessibility_label(named)
            .when(self.listed == Some(true), |this| {
                this.aria_active_descendant()
            })
            .selected(self.current)
            .w_full()
            .h(px(height))
            .flex_shrink_0()
            .when(!narrow, |this| this.justify_start().gap(px(9.)).px(px(9.)))
            .when_some(inset, |this, inset| this.pl(px(inset)))
            .when_some(tip, |this, tip| this.tooltip(hint(tip)))
            .rounded(px(radius))
            .border_1()
            .border_color(ring)
            .focus_visible(move |style| style.border_color(c.accent))
            // The current entry keeps its tint under the pointer.
            .hover(move |style| style.bg(if current { c.selection } else { c.control }))
            .when(current, |this| {
                this.bg(c.selection).font_weight(FontWeight::MEDIUM)
            })
            .on_click(self.on_click)
            .when_some(self.on_menu, on_right_click)
            .when_some(carry, |entry, place| carried(entry, place, dragged))
            .map(|entry| landing(entry, landings, c.accent))
            .child(sign)
            .when(!narrow, |this| {
                this.child(words(self.label, self.detail, &c))
                    .children(mark)
                    .children(
                        self.count
                            .map(|count| div().text_color(c.muted).child(count.to_string())),
                    )
                    .children(fold)
            })
    }
}
