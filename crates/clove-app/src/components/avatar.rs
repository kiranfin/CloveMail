//! A sender as a circle with initials. Never a picture from the web.

use gpui_kit::{
    AnyElement, App, FontWeight, IntoElement as _, ParentElement as _, SharedString, Styled as _,
    div, px,
};

use crate::theme;

/// The first letters of the first and the last word of a name.
fn initials(name: &str) -> String {
    let words = name.split(|c: char| !c.is_alphanumeric());
    let mut words = words.filter_map(|word| word.chars().next());
    let first = words.next();
    let letters = first.into_iter().chain(words.next_back());
    letters.flat_map(char::to_uppercase).collect()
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
        .bg(c.control_hover)
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(SharedString::from(initials(name)))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_are_taken_from_the_first_and_last_word() {
        assert_eq!(initials("Stadtwerke Lindenau"), "SL");
        assert_eq!(initials("Jo van der Berg"), "JB");
        assert_eq!(initials("noreply@example.org"), "NO");
        assert_eq!(initials("änne"), "Ä");
        assert_eq!(initials("(…)"), "");
    }
}
