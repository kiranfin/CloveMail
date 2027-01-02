//! What floats and what lies around the list: dock, fade, top of the page and side panel.

use gpui::{
    AnyElement, BoxShadow, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    ObjectFit, ParentElement as _, Rgba, Styled as _, StyledImage as _, Window, App, div, img,
    linear_color_stop, linear_gradient, point, px,
};

use crate::{assets::scene_path, components::icon, theme::Theme};

pub const DOCK: f32 = 56.;
pub const PANEL: f32 = 292.;

type Tap = Box<dyn Fn(&mut Window, &mut App) + 'static>;

fn shadow(theme: &Theme) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: theme.colors.shadow.into(),
        offset: point(px(0.), px(6.)),
        blur_radius: px(20.),
        spread_radius: px(0.),
        inset: false,
    }]
}

/// A round button that floats.
pub fn round(theme: &Theme, glyph: &str, size: f32, primary: bool, tap: Tap) -> AnyElement {
    let c = &theme.colors;
    let (back, ink) = if primary {
        (c.primary, c.primary_ink)
    } else {
        (c.float, c.text)
    };
    div()
        .flex_none()
        .size(px(size))
        .rounded_full()
        .bg(back)
        .shadow(shadow(theme))
        .flex()
        .items_center()
        .justify_center()
        .child(icon(glyph, ink).size(px(20.)))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_up(MouseButton::Left, move |_, window, cx| tap(window, cx))
        .into_any_element()
}

/// The switch "Start | Posteingang 5" of the dock.
pub fn switch(theme: &Theme) -> impl IntoElement {
    let c = &theme.colors;
    let place = |name: &'static str, on: bool| {
        let item = div()
            .flex_1()
            .h(px(48.))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .child(name)
            .font_weight(if on {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            });
        if on {
            item.bg(c.selection).child(div().text_color(c.accent).child("5"))
        } else {
            item.text_color(c.muted)
        }
    };
    div()
        .flex_1()
        .h(px(DOCK))
        .p(px(4.))
        .rounded_full()
        .bg(c.float)
        .shadow(shadow(theme))
        .flex()
        .text_size(px(15.))
        .child(place("Start", false))
        .child(place("Posteingang", true))
}

/// The content runs out behind the dock.
pub fn fade(theme: &Theme, height: f32) -> impl IntoElement {
    let panel = theme.colors.panel;
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(px(height))
        .bg(linear_gradient(
            180.,
            linear_color_stop(Rgba { a: 0., ..panel }, 0.),
            linear_color_stop(panel, 0.46),
        ))
}

/// Landscape, title and the addresses as chips: the top of the inbox.
pub fn top(theme: &Theme, inset: f32) -> AnyElement {
    let c = &theme.colors;
    let panel = c.panel;
    let chips = ["Alle 5", "Privat 3", "Studium 2", "Projekte"]
        .into_iter()
        .enumerate()
        .map(|(index, name)| {
            div()
                .flex_none()
                .h(px(40.))
                .px(px(15.))
                .rounded_full()
                .bg(if index == 0 { c.selection } else { c.control })
                .flex()
                .items_center()
                .text_size(px(15.))
                .child(name)
        });
    let mut page = div().relative().w_full().pt(px(inset + 56.));
    if let Some(path) = scene_path(theme.appearance.scene, c) {
        page = page
            .child(
                img(path)
                    .absolute()
                    .top_0()
                    .left_0()
                    .w_full()
                    .h(px(232.))
                    .object_fit(ObjectFit::Cover),
            )
            .child(div().absolute().top_0().left_0().w_full().h(px(232.)).bg(linear_gradient(
                180.,
                linear_color_stop(Rgba { a: 0.35, ..panel }, 0.),
                linear_color_stop(panel, 0.88),
            )));
    }
    page.child(
        div()
            .relative()
            .px(px(18.))
            .pt(px(12.))
            .text_size(px(30.))
            .line_height(px(36.))
            .font_weight(FontWeight::SEMIBOLD)
            .child("Posteingang"),
    )
    .child(
        div()
            .relative()
            .flex()
            .gap(px(8.))
            .px(px(18.))
            .pt(px(12.))
            .pb(px(10.))
            .overflow_hidden()
            .children(chips),
    )
    .into_any_element()
}

/// What the gliding page uncovers.
pub fn side_panel(theme: &Theme, inset: f32) -> impl IntoElement {
    let c = &theme.colors;
    let entries = [
        ("inbox", "Alle Adressen", "5"),
        ("start", "Privat", "3"),
        ("cap", "Studium", "2"),
        ("code", "Projekte", ""),
        ("plus", "Adresse hinzufügen", ""),
        ("folder", "Rechnungen", "1"),
        ("later", "Morgen und später", "2"),
        ("compose", "Entwürfe", "1"),
        ("send", "Ausgang", "1"),
    ];
    div()
        .absolute()
        .left(px(12.))
        .top(px(inset + 8.))
        .w(px(268.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .children(entries.into_iter().enumerate().map(|(index, (glyph, name, count))| {
            let row = div()
                .h(px(48.))
                .px(px(8.))
                .rounded(px(16.))
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .size(px(40.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon(glyph, c.text).size(px(21.))),
                )
                .child(div().flex_1().text_size(px(16.)).child(name))
                .child(div().text_size(px(14.)).text_color(c.muted).child(count));
            if index == 0 { row.bg(c.selection) } else { row }
        }))
}
