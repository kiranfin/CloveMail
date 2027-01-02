//! The address a mail is written from: a field that opens the choice of all addresses.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, Styled as _, Svg, Window, base::Button, div, prelude::FluentBuilder as _, px,
};

use super::menu::Handler;
use super::{cut_line, icon::icon, shown::shown};
use crate::theme;

/// The mark and the address, with an arrow that says there is more to choose.
#[derive(IntoElement)]
pub struct SenderSelect {
    id: &'static str,
    mark: Svg,
    address: SharedString,
    menu: Option<AnyElement>,
    on_press: Handler,
    on_click: Handler,
}

impl SenderSelect {
    /// `menu` is the open choice. `on_press` comes before an open menu closes itself and
    /// `on_click` after, so that a second click can close it.
    pub fn new(
        id: &'static str,
        mark: Svg,
        address: impl Into<SharedString>,
        menu: Option<AnyElement>,
        on_press: impl Fn(&mut Window, &mut App) + 'static,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            mark,
            address: shown(address.into()),
            menu,
            on_press: Rc::new(on_press),
            on_click: Rc::new(on_click),
        }
    }
}

impl RenderOnce for SenderSelect {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let (c, radius) = (theme.colors.clone(), theme.radii.control);
        let open = self.menu.is_some();
        let (on_press, on_click) = (self.on_press, self.on_click);
        let button = Button::new(self.id)
            .accessibility_label(self.address.clone())
            .selected(open)
            .h(px(26.))
            .max_w_full()
            .px(px(9.))
            .gap(px(7.))
            .rounded(px(radius))
            .border_1()
            .border_color(if open { c.line_strong } else { c.line })
            .focus_visible(move |style| style.border_color(c.accent))
            .text_color(c.text)
            .when(open, |this| this.bg(c.control))
            .hover(move |style| style.bg(c.control))
            .capture_any_mouse_down(move |_, window, cx| on_press(window, cx))
            .on_click(move |_, window, cx| on_click(window, cx))
            .child(self.mark)
            .child(cut_line().child(self.address))
            .child(icon("down", c.muted));
        let menu = self
            .menu
            .map(|menu| div().absolute().left_0().top(px(30.)).child(menu));
        div().relative().flex().child(button).children(menu)
    }
}
