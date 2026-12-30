//! An entry of the side panel, with its name or only its icon.

use gpui_kit::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, ParentElement as _, Pixels, Point, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled as _, Svg, Window, base::Button, div,
    prelude::FluentBuilder as _, px,
};

use super::{
    icon::{hint, icon},
    shown::shown,
};
use crate::theme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type MenuHandler = Box<dyn Fn(Point<Pixels>, &mut Window, &mut App)>;

/// How much of the entry there is room for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    /// Icon and name.
    Named,
    /// The same, set in below the entry it belongs to.
    Indented,
    /// Only the icon.
    Icon,
}

/// An icon and a name, with the number of unread mails. In a folded panel the name is the
/// tooltip.
#[derive(IntoElement)]
pub struct NavEntry {
    id: ElementId,
    icon: Svg,
    label: SharedString,
    count: Option<usize>,
    /// Something about it needs a look, in words.
    mark: Option<SharedString>,
    current: bool,
    shape: Shape,
    /// One entry of a list that is one stop of the keyboard, and whether the keys are on
    /// it.
    listed: Option<bool>,
    on_click: ClickHandler,
    on_menu: Option<MenuHandler>,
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
            count: None,
            mark: None,
            current: false,
            shape: Shape::Named,
            listed: None,
            on_click: Box::new(on_click),
            on_menu: None,
        }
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

    /// Makes it part of a list that takes the keyboard as a whole; `cursor` rings it.
    #[must_use]
    pub fn listed(mut self, cursor: bool) -> Self {
        self.listed = Some(cursor);
        self
    }

    /// Shows only the icon, for a folded panel.
    #[must_use]
    pub fn icon_only(mut self, icon_only: bool) -> Self {
        if icon_only {
            self.shape = Shape::Icon;
        }
        self
    }

    /// Sets the entry in, below the one it belongs to; a folded panel has none.
    #[must_use]
    pub fn indented(mut self, indented: bool) -> Self {
        if indented && self.shape == Shape::Named {
            self.shape = Shape::Indented;
        }
        self
    }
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
        let narrow = self.shape == Shape::Icon;
        let indented = self.shape == Shape::Indented;
        let count = self.count.map(|count| count.to_string());
        let said = [Some(&self.label), self.mark.as_ref()];
        let mut said: Vec<&str> = said.into_iter().flatten().map(AsRef::as_ref).collect();
        said.extend(count.as_deref());
        let named = SharedString::from(said.join(", "));
        let mark = self
            .mark
            .is_some()
            .then(|| icon("warn", c.important).size(px(13.)));
        // A folded panel has no room beside the icon, so the sign takes its place.
        let sign = match &mark {
            Some(_) if narrow => icon("warn", c.important),
            _ => self.icon,
        };
        let tip = narrow.then(|| named.clone());
        let ring = match self.listed {
            Some(true) => c.accent.into(),
            _ => gpui_kit::transparent_black(),
        };
        Button::new(self.id)
            .focusable(self.listed.is_none())
            .accessibility_label(named)
            .when(self.listed == Some(true), |this| {
                this.aria_active_descendant()
            })
            .selected(self.current)
            .w_full()
            .h(px(30.))
            .flex_shrink_0()
            .when(!narrow, |this| this.justify_start().gap(px(9.)).px(px(9.)))
            .when(indented, |this| this.pl(px(28.)))
            .when_some(tip, |this, tip| this.tooltip(hint(tip)))
            .rounded(px(radius))
            .border_1()
            .border_color(ring)
            .focus_visible(move |style| style.border_color(c.accent))
            // The current entry keeps its tint under the pointer.
            .hover(move |style| style.bg(if current { c.control_hover } else { c.control }))
            .when(current, |this| {
                this.bg(c.control_hover).font_weight(FontWeight::MEDIUM)
            })
            .on_click(self.on_click)
            .when_some(self.on_menu, on_right_click)
            .child(sign)
            .when(!narrow, |this| {
                this.child(div().flex_1().min_w_0().truncate().child(self.label))
                    .children(mark)
                    .children(count.map(|count| div().text_color(c.muted).child(count)))
            })
    }
}
