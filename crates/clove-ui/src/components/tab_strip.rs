//! Tabs side by side, such as the mails that are open.

mod reorder;

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, FontWeight, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent,
    ParentElement as _, Pixels, Point, Rgba, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled, Window, base::Button, base::TestSupportExt as _, div,
    prelude::FluentBuilder as _, px,
};

use super::cut_line;
use super::{
    icon::{hint, icon},
    shown::shown,
};
use crate::theme;

/// How wide a tab is, and how narrow it gets before the strip scrolls.
const WIDTH: f32 = 180.;
const MINIMUM: f32 = 110.;

/// One tab, already formatted.
pub struct TabItem {
    /// What the tab holds.
    pub label: SharedString,
    /// A glyph in front and its color, such as the address of a mail.
    pub mark: Option<(&'static str, Rgba)>,
    /// Tooltip, and with the label the name for screen readers.
    pub state: SharedString,
    /// Whether it is on screen.
    pub current: bool,
    /// Whether it holds something that is not saved.
    pub unsaved: bool,
}

/// Something done to the tab at a position.
type TabHandler = Box<dyn Fn(usize, &mut Window, &mut App)>;
/// The same with a place on screen.
type TabMenuHandler = Box<dyn Fn(usize, Point<Pixels>, &mut Window, &mut App)>;
/// From one position to another.
type TabMoveHandler = Box<dyn Fn(usize, usize, &mut Window, &mut App)>;

/// What can be done with a tab, told by its position.
pub struct TabActions {
    /// Brings it to the front.
    pub show: TabHandler,
    /// Closes it, by the cross or the middle button.
    pub close: TabHandler,
    /// The right button went down at that place.
    pub menu: TabMenuHandler,
    /// Takes it to another position, where it was dragged to.
    pub move_to: TabMoveHandler,
    /// The label of the close buttons.
    pub close_label: SharedString,
}

/// The tabs side by side. `scroll` keeps the place when there are more than fit.
pub fn tab_strip(
    tabs: Vec<TabItem>,
    scroll: &ScrollHandle,
    actions: TabActions,
    cx: &App,
) -> AnyElement {
    let actions = Rc::new(actions);
    let tabs = tabs.into_iter().enumerate().map(|(index, mut item)| {
        // Tabs are named after mails, whose subjects anybody can write.
        (item.label, item.state) = (shown(item.label), shown(item.state));
        tab(index, &item, &actions, cx)
    });
    div()
        .id("tabs")
        .test_support()
        .min_w_0()
        .flex()
        .gap(px(3.))
        .overflow_x_scroll()
        .track_scroll(scroll)
        .children(tabs)
        .into_any_element()
}

fn tab(index: usize, item: &TabItem, actions: &Rc<TabActions>, cx: &App) -> AnyElement {
    let theme = theme::current(cx);
    let (c, radius) = (theme.colors.clone(), theme.radii.control);
    let group = SharedString::from(format!("tab-{index}"));
    let main = main_button(index, item, actions, cx);
    let main = reorder::carried(main, index, item.label.clone());
    let close = close_button(index, group.clone(), item.current, actions, cx);
    let (menu, middle) = (Rc::clone(actions), Rc::clone(actions));
    let holder = div()
        .relative()
        .group(group)
        .w(px(WIDTH))
        .min_w(px(MINIMUM))
        .h(px(28.))
        .flex()
        .items_center()
        .rounded(px(radius))
        .text_color(if item.current { c.text } else { c.muted })
        .when(item.current, |this| {
            this.bg(c.control_hover).font_weight(FontWeight::MEDIUM)
        })
        .when(!item.current, |this| {
            this.hover(move |style| style.bg(c.control).text_color(c.text))
        })
        .on_mouse_down(
            MouseButton::Right,
            move |event: &MouseDownEvent, window, cx| {
                // The tab must not take the keyboard from the menu it opens.
                window.prevent_default();
                (menu.menu)(index, event.position, window, cx);
            },
        )
        .on_mouse_down(MouseButton::Middle, move |_, window, cx| {
            (middle.close)(index, window, cx);
        })
        .child(main)
        .child(close);
    reorder::landing(holder, index, actions, cx).into_any_element()
}

/// The tab without its cross: what is clicked to bring it to the front.
fn main_button(index: usize, item: &TabItem, actions: &Rc<TabActions>, cx: &App) -> Button {
    let theme = theme::current(cx);
    let (c, radius) = (theme.colors.clone(), theme.radii.control);
    let name = SharedString::from(format!("{}, {}", item.label, item.state));
    let show = Rc::clone(actions);
    let unsaved = item.unsaved.then(|| {
        div()
            .size(px(8.))
            .flex_shrink_0()
            .rounded_full()
            .bg(c.important)
    });
    Button::new(("tab", index))
        .accessibility_label(name)
        .selected(item.current)
        .flex_1()
        .min_w_0()
        .h_full()
        .justify_start()
        .gap(px(8.))
        .pl(px(10.))
        .pr(px(4.))
        .rounded(px(radius))
        .border_1()
        .border_color(gpui_kit::transparent_black())
        .focus_visible(move |style| style.border_color(c.accent))
        .tooltip(hint(item.state.clone()))
        .on_click(move |_, window, cx| (show.show)(index, window, cx))
        .children(
            item.mark
                .map(|(name, color)| icon(name, color).size(px(14.))),
        )
        .child(cut_line().child(item.label.clone()))
        .children(unsaved)
}

/// The cross. Only the tab on screen keeps room for it; on the others it lies over the end of
/// the name while the pointer is there.
fn close_button(
    index: usize,
    group: SharedString,
    current: bool,
    actions: &Rc<TabActions>,
    cx: &App,
) -> impl IntoElement + use<> {
    let theme = theme::current(cx);
    let (c, radius) = (&theme.colors, theme.radii.control);
    let (backdrop, hover, muted) = (c.float, c.control_hover, c.muted);
    let label = actions.close_label.clone();
    let close = Rc::clone(actions);
    Button::new(("close-tab", index))
        .accessibility_label(label.clone())
        .size(px(20.))
        .flex_shrink_0()
        .mr(px(5.))
        .ml(px(2.))
        .rounded(px(radius))
        .when(!current, |this| {
            this.absolute()
                .right(px(5.))
                .top(px(4.))
                .mr(px(0.))
                .bg(backdrop)
                .invisible()
                .group_hover(group, Styled::visible)
        })
        .hover(move |style| style.bg(hover))
        .tooltip(hint(label))
        .on_click(move |_, window, cx| (close.close)(index, window, cx))
        .child(icon("close", muted).size(px(12.)))
}
