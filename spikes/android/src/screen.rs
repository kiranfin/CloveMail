//! The inbox in the approved layout, with the side panel, the dock and a search field for
//! the keyboard. The switch at the top right compares the old and the new pacing.

use std::{rc::Rc, time::Instant};

use gpui::{
    Animation, AnimationExt as _, AppContext as _, Context, Entity, InteractiveElement as _,
    IntoElement, ListAlignment, ListState, MouseButton, ParentElement as _, Render, Styled as _,
    Window, div, list, point, px,
};

use crate::{
    chrome::{self, DOCK, PANEL},
    components::{FieldState, TextField, field_state},
    mails::{self, Row},
    rows, theme, trial,
};

const MAILS: usize = 500;

pub struct Screen {
    rows: Rc<Vec<Row>>,
    list: ListState,
    field: Entity<FieldState>,
    searching: bool,
    open: bool,
    turned: Option<Instant>,
    blind: trial::Blind,
}

impl Screen {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let rows = Rc::new(mails::rows(MAILS));
        Self {
            list: ListState::new(rows.len(), ListAlignment::Top, px(200.)),
            rows,
            field: field_state("Suchen", false, window, cx),
            searching: false,
            open: false,
            turned: None,
            blind: trial::Blind::new(),
        }
    }

    fn turn(&mut self, cx: &mut Context<Self>) {
        self.open = !self.open;
        self.turned = Some(Instant::now());
        cx.notify();
    }

    fn search(&mut self, cx: &mut Context<Self>) {
        self.searching = !self.searching;
        cx.notify();
    }

    fn page(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let theme = theme::current(cx).clone();
        let (top, bottom) = insets();
        let (rows, look) = (self.rows.clone(), theme.clone());
        let mails = list(self.list.clone(), move |index, _, _| match &rows[index] {
            Row::Top => chrome::top(&look, top),
            Row::Day(name) => rows::day(&look, name),
            Row::Mail(mail) => rows::mail(&look, mail),
        })
        .size_full();
        let this = cx.entity();
        let (turn, search, compose, blind) = (this.clone(), this.clone(), this.clone(), this);
        let mut dock = div()
            .absolute()
            .left(px(14.))
            .right(px(14.))
            .bottom(px(bottom + 12.))
            .flex()
            .flex_col()
            .gap(px(10.));
        if self.searching {
            dock = dock.child(
                div()
                    .h(px(DOCK))
                    .px(px(18.))
                    .rounded_full()
                    .bg(theme.colors.float)
                    .flex()
                    .items_center()
                    .child(TextField::new("search", "Suchen", &self.field).bare()),
            );
        }
        dock = dock.child(
            div()
                .flex()
                .gap(px(8.))
                .child(chrome::switch(&theme))
                .child(chrome::round(&theme, "search", DOCK, false, Box::new(move |_, cx| {
                    search.update(cx, Screen::search);
                })))
                .child(chrome::round(&theme, "compose", DOCK, true, Box::new(move |window, cx| {
                    compose.update(cx, |this, cx| this.fling_to_top(window, cx));
                }))),
        );
        let _ = window;
        div()
            .size_full()
            .relative()
            .child(mails)
            .child(chrome::fade(&theme, bottom + DOCK + 44.))
            .child(dock)
            .child(div().absolute().top(px(top + 8.)).left(px(14.)).child(chrome::round(
                &theme,
                "panel",
                44.,
                false,
                Box::new(move |_, cx| turn.update(cx, Screen::turn)),
            )))
            .child(self.blind.buttons(&theme, top, blind))
    }

    /// The compose button jumps back to the top, so that every run starts alike.
    fn fling_to_top(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.list.scroll_to(gpui::ListOffset::default());
        cx.notify();
    }

    pub fn choose(&mut self, side: usize, cx: &mut Context<Self>) {
        self.blind.choose(side);
        cx.notify();
    }
}

/// Room for the status and navigation bars of the phone.
fn insets() -> (f32, f32) {
    #[cfg(target_os = "android")]
    if let Some(window) = gpui_mobile::android::jni::platform().and_then(|p| p.primary_window()) {
        let insets = window.safe_area_insets_logical();
        return (insets.top, insets.bottom);
    }
    (0., 0.)
}

fn eased(t: f32) -> f32 {
    1. - (1. - t).powi(3)
}

impl Render for Screen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::current(cx).clone();
        let (top, _) = insets();
        let (open, turned) = (self.open, self.turned.is_some());
        let page = div()
            .absolute()
            .top_0()
            .w_full()
            .h_full()
            .bg(theme.colors.panel)
            .overflow_hidden()
            .child(self.page(window, cx));
        // Trial only: bit 32 draws the gliding page without its shadow.
        #[cfg(target_os = "android")]
        let shadowed = gpui_mobile::android::trial::fixes() & 32 == 0;
        #[cfg(not(target_os = "android"))]
        let shadowed = true;
        let place = move |page: gpui::Div, progress: f32| {
            let share = if open { progress } else { 1. - progress };
            let page = page.left(px(PANEL * share)).rounded(px(32. * share));
            if share > 0. && shadowed {
                page.shadow(vec![gpui::BoxShadow {
                    color: gpui::black().opacity(0.18),
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(40.),
                    spread_radius: px(0.),
                    inset: false,
                }])
            } else {
                page
            }
        };
        let page = if turned {
            let key = if open { "open" } else { "shut" };
            page.with_animation(
                key,
                Animation::new(std::time::Duration::from_millis(300)).with_easing(eased),
                place,
            )
            .into_any_element()
        } else {
            place(page, 1.).into_any_element()
        };
        let mut root = div()
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(theme.colors.bg)
            .text_color(theme.colors.text)
            .font_family(theme.appearance.typeface.interface_family())
            .text_size(px(15.))
            .on_mouse_down(MouseButton::Left, |_, _, _| {});
        if open || turned {
            root = root.child(chrome::side_panel(&theme, top));
        }
        root.child(page)
    }
}
