//! A sender as a circle with initials in a quiet color. Never a picture from the web.

use gpui_kit::{
    AnyElement, App, Div, FontWeight, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Rgba, SharedString, StatefulInteractiveElement as _, Styled as _,
    base::TestSupportExt as _, div, px,
};

use super::{
    icon::{hint, icon},
    shown::shown,
};
use crate::theme::{self, Palette};

/// How much of its color a circle shows, so that the initials stay easy to read.
const TINT: f32 = 0.44;

/// The first letters of the first and the last word of a name.
fn initials(name: &str) -> String {
    let words = name.split(|c: char| !c.is_alphanumeric());
    let mut words = words.filter_map(|word| word.chars().next());
    let first = words.next();
    let letters = first.into_iter().chain(words.next_back());
    letters.flat_map(char::to_uppercase).collect()
}

/// Which of `count` colors a name has: always the same one, however it is written.
fn shade(name: &str, count: usize) -> usize {
    let letters = name.chars().flat_map(char::to_lowercase);
    let sum = letters.fold(7_usize, |sum, letter| {
        sum.wrapping_mul(31).wrapping_add(letter as usize)
    });
    sum % count
}

/// The color behind the initials. Nobody known is grey.
fn tint(name: &str, c: &Palette) -> Rgba {
    if initials(name).is_empty() {
        return c.control_hover;
    }
    // The last one is grey.
    let [colors @ .., _] = c.addresses();
    let color = colors[shade(name, colors.len())];
    Rgba { a: TINT, ..color }
}

/// The circle of `name`, which a screen reader leaves out as the name stands beside it.
#[must_use]
pub fn avatar(name: &str, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    div()
        .size(px(34.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(17.))
        .bg(tint(name, c))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(SharedString::from(initials(name)))
        .into_any_element()
}

/// The circle of `name` in the `size` of a list of the phone, with the sign of the address it
/// came to. `behind` is the color it is drawn on.
#[must_use]
pub fn sized_avatar(
    name: &str,
    size: f32,
    mark: Option<(Rgba, &'static str)>,
    behind: Rgba,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let circle = div()
        .relative()
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(size / 2.))
        .bg(tint(name, c))
        .text_size(px((size / 2.6).max(11.)))
        .font_weight(FontWeight::SEMIBOLD)
        .child(SharedString::from(initials(name)))
        .children(mark.map(|mark| badge(mark, behind)));
    circle.into_any_element()
}

/// A dot in `color` with the sign `glyph` at the lower right of the circle, so that the
/// address is not told by its color alone. `ring` is the color behind the circle, so that the
/// dot stands apart from it. The ring is a circle of its own below the dot: GPUI smooths a
/// border and the fill under it one after the other, which lets the fill show around the border.
fn badge((color, glyph): (Rgba, &'static str), ring: Rgba) -> Div {
    div()
        .absolute()
        .right(px(-3.))
        .bottom(px(-3.))
        .size(px(16.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.))
        .bg(ring)
        .child(
            div()
                .size(px(12.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.))
                .bg(color)
                .child(icon(glyph, ring).size(px(9.))),
        )
}

/// The circle of `name` with the color of the address a mail came to, which is named under the
/// pointer. `behind` is the color the circle is drawn on.
pub(super) fn avatar_of(
    name: &str,
    address: Option<(SharedString, (Rgba, &'static str))>,
    behind: Rgba,
    cx: &App,
) -> AnyElement {
    let circle = avatar(name, cx);
    let Some((address, mark)) = address else {
        return circle;
    };
    div()
        .id("avatar-address")
        .test_support()
        .relative()
        .child(circle)
        .child(badge(mark, behind))
        .tooltip(hint(shown(address)))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_keeps_its_color_and_names_differ() {
        assert_eq!(shade("GitHub", 6), shade("github", 6));
        let names = [
            "GitHub",
            "Proton",
            "OpenAI",
            "Miriam Vogt",
            "Bahnreisen",
            "Tom",
        ];
        let shades: std::collections::HashSet<_> = names.map(|name| shade(name, 6)).into();
        assert!(shades.len() >= 3, "{shades:?}");
    }

    #[test]
    fn initials_are_taken_from_the_first_and_last_word() {
        assert_eq!(initials("Stadtwerke Lindenau"), "SL");
        assert_eq!(initials("Jo van der Berg"), "JB");
        assert_eq!(initials("noreply@example.org"), "NO");
        assert_eq!(initials("änne"), "Ä");
        assert_eq!(initials("(…)"), "");
    }
}
