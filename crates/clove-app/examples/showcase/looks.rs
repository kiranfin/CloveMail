//! Glyphs, colors, fonts and pictures of the look on screen.

use clove_app::{
    assets::{GLYPHS, scene_path},
    components::{icon, logo},
    theme,
};
use clove_core::Scene;
use gpui_kit::{
    AnyElement, App, IntoElement as _, ObjectFit, ParentElement as _, Styled as _,
    StyledImage as _, div, img, px,
};

use crate::{block, columns, row, t};

pub fn page(cx: &App) -> AnyElement {
    columns(
        vec![
            block(t("Symbole", "Glyphs"), vec![glyphs(cx)], cx),
            block(t("Farben", "Colors"), colors(cx), cx),
        ],
        vec![
            block(t("Schrift und Zeichen", "Type and mark"), fonts(cx), cx),
            block(t("Bilder", "Pictures"), scenes(cx), cx),
        ],
    )
}

fn glyphs(cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    let glyphs = GLYPHS
        .iter()
        .map(|&(name, ..)| icon(name, c.text).size(px(20.)).into_any_element());
    row(glyphs.collect())
}

fn colors(cx: &App) -> Vec<AnyElement> {
    let c = &theme::current(cx).colors;
    let dot = |color| {
        div()
            .size(px(28.))
            .rounded(px(theme::current(cx).radii.control))
            .border_1()
            .border_color(c.line)
            .bg(color)
            .into_any_element()
    };
    let surfaces = [c.bg, c.panel, c.float, c.selection, c.primary, c.accent];
    let states = [
        c.ok,
        c.bad,
        c.danger,
        c.important,
        c.spam,
        c.spam_soft,
        c.glow,
    ];
    vec![
        row(surfaces.map(dot).into()),
        row(states.map(dot).into()),
        row(c.addresses().map(dot).into()),
    ]
}

fn fonts(cx: &App) -> Vec<AnyElement> {
    let typeface = theme::current(cx).appearance.typeface;
    let line = |family: &'static str, size: f32, text: &'static str| {
        div()
            .font_family(family)
            .text_size(px(size))
            .child(text)
            .into_any_element()
    };
    vec![
        line(
            typeface.reading_family(),
            22.,
            t("Guten Morgen", "Good morning"),
        ),
        line(
            typeface.reading_family(),
            13.,
            t(
                "So liest sich der Text einer Mail.",
                "This is how mail text reads.",
            ),
        ),
        line(
            typeface.interface_family(),
            13.,
            "Äußere Übersicht 0123456789",
        ),
        logo(48.).into_any_element(),
    ]
}

fn scenes(cx: &App) -> Vec<AnyElement> {
    let c = &theme::current(cx).colors;
    [Scene::See, Scene::Wald, Scene::Huegel, Scene::Stadt]
        .into_iter()
        .filter_map(|scene| scene_path(scene, c))
        .map(|path| {
            img(path)
                .w_full()
                .h(px(96.))
                .object_fit(ObjectFit::Cover)
                .into_any_element()
        })
        .collect()
}
