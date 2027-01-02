//! The glyphs of the design system on a 20 px grid, drawn in one of three styles. A glyph is
//! an area and lines; the style says what happens to the area.

use std::fmt::Write as _;

use clove_core::IconStyle;

/// Name, path of the area (may be empty) and path of the lines (may be empty).
pub const GLYPHS: &[(&str, &str, &str)] = &[
    (
        "settings",
        "M12.5 4.5a2 2 0 1 0 0 4 2 2 0 0 0 0-4zM7.5 11.5a2 2 0 1 0 0 4 2 2 0 0 0 0-4zM3.5 6.5h7M14.5 6.5h2M3.5 13.5h2M9.5 13.5h7",
        "",
    ),
    ("start", "M3.5 9L10 3.5 16.5 9v7.5h-13z", "M8 16.5V12h4v4.5"),
    ("inbox", "M5 4.5h10l2 7v5H3v-5z", "M3 11.5h4l1 2h4l1-2h4"),
    (
        "later",
        "M10 3a7 7 0 1 0 0 14 7 7 0 0 0 0-14z",
        "M10 6.2V10l2.6 1.8",
    ),
    ("sent", "M3 9.5L17 3l-5 14-2.5-5.5z", "M9.5 11.5L13 7.5"),
    (
        "archive",
        "M3.5 4h13v3.5h-1V16h-11V7.5h-1z",
        "M4.5 7.5h11M8 10.5h4",
    ),
    (
        "spam",
        "M10 2.8L16 5v5c0 3.6-2.6 6-6 7.2C6.6 16 4 13.6 4 10V5z",
        "M10 7v3.5M10 13h.01",
    ),
    (
        "trash",
        "M5.5 5.5h9l-.7 11H6.2z",
        "M4 5.5h12M8 5.5v-2h4v2M8.5 8.5v5M11.5 8.5v5",
    ),
    ("type", "", "M4.5 16L10 4l5.5 12M6.6 11.5h6.8"),
    (
        "more",
        "M10 3a7 7 0 1 0 0 14 7 7 0 0 0 0-14z",
        "M6.5 10h.6M9.7 10h.6M12.9 10h.6",
    ),
    (
        "look",
        "M10 3a7 7 0 1 0 0 14c1.2 0 1.6-.8 1.3-1.7-.4-1.2.3-2.3 1.7-2.3h1.5c1.5 0 2.5-1.2 2.5-2.8C17 6 14 3 10 3z",
        "M7 7.5h.01M11 6.2h.01M6.2 11h.01",
    ),
    ("folder", "M3 5h5l1.5 2H17v9H3z", "M3 10h14"),
    (
        "move",
        "M3 5h5l1.5 2H17v9H3z",
        "M7 11.5h6M10.5 9l2.5 2.5-2.5 2.5",
    ),
    (
        "receipt",
        "M5 3h10v14l-2.5-1.5L10 17l-2.5-1.5L5 17z",
        "M7.5 7h5M7.5 10h5",
    ),
    ("suitcase", "M3.5 7h13v9h-13zM7.5 7V4.5h5V7", "M3.5 11h13"),
    (
        "cap",
        "M10 4l8 3.8-8 3.8-8-3.8zM5.5 10.3V14c2.6 1.8 6.4 1.8 9 0v-3.7L10 12.5z",
        "",
    ),
    ("flask", "M8 3h4v5l4 8.5H4L8 8z", "M6.5 12.5h7"),
    (
        "people",
        "M7.5 9.5a2.8 2.8 0 1 0 0-5.6 2.8 2.8 0 0 0 0 5.6zM2.5 16.5c0-3 2.2-5 5-5s5 2 5 5zM14 9.3a2.4 2.4 0 1 0 0-4.8M14.5 11.8c1.9.6 3 2.3 3 4.7h-2.5",
        "",
    ),
    (
        "heart",
        "M10 16.5S3 12.6 3 7.9C3 5.6 4.7 4 6.7 4 8.2 4 9.4 4.9 10 6c.6-1.1 1.8-2 3.3-2C15.3 4 17 5.6 17 7.9c0 4.7-7 8.6-7 8.6z",
        "",
    ),
    (
        "star",
        "M10 3l2.1 4.6 5 .6-3.7 3.4 1 4.9L10 14l-4.4 2.5 1-4.9-3.7-3.4 5-.6z",
        "",
    ),
    (
        "book",
        "M4 4h5c.6 0 1 .4 1 1 0-.6.4-1 1-1h5v11.5h-5c-.6 0-1 .4-1 1 0-.6-.4-1-1-1H4z",
        "M10 5v11",
    ),
    (
        "leaf",
        "M4 16C3 8 8 3.5 16.5 3.5 17 12 12 17 4 16z",
        "M5.5 14.5L11 9",
    ),
    (
        "music",
        "M5.5 16a2 2 0 1 0 0-4 2 2 0 0 0 0 4zM13.5 14.5a2 2 0 1 0 0-4 2 2 0 0 0 0 4zM7.5 14V5l8-1.5v9",
        "",
    ),
    (
        "bag",
        "M4.5 7h11l1 9.5h-13z",
        "M7.5 9.5V6a2.5 2.5 0 0 1 5 0v3.5",
    ),
    (
        "camera",
        "M3 6h3.5L8 4h4l1.5 2H17v10H3z",
        "M10 13.5a2.7 2.7 0 1 0 0-5.4 2.7 2.7 0 0 0 0 5.4z",
    ),
    ("code", "M3 4h14v12H3z", "M8 8l-2 2 2 2M12 8l2 2-2 2"),
    ("compose", "", "M3.5 16.5l.9-3.8L13 4l3 3-8.7 8.6z"),
    (
        "reply",
        "",
        "M8 5L3.5 9.5 8 14M3.5 9.5H12c2.8 0 4.5 1.7 4.5 4.5v1.5",
    ),
    (
        "reply-all",
        "",
        "M10 5L5.5 9.5 10 14M6 5L1.5 9.5 6 14M5.5 9.5H13c2.3 0 3.8 1.7 3.8 4.5v1.5",
    ),
    (
        "forward",
        "",
        "M12 5l4.5 4.5L12 14M16.5 9.5H8c-2.8 0-4.5 1.7-4.5 4.5v1.5",
    ),
    (
        "move",
        "",
        "M3 5h5l1.5 2H17v9H3zM7.5 11.5H12M10.5 9.5l2 2-2 2",
    ),
    (
        "search",
        "",
        "M8.5 3.5a5 5 0 1 0 0 10 5 5 0 0 0 0-10zM12.2 12.2L16.5 16.5",
    ),
    ("mail", "M3 5h14v10H3z", "M3.5 5.5L10 11l6.5-5.5"),
    (
        "clip",
        "",
        "M15.5 9.5l-5.7 5.7a3.2 3.2 0 0 1-4.5-4.5l6-6a2.1 2.1 0 0 1 3 3l-5.8 5.8a1 1 0 0 1-1.5-1.5l5.2-5.2",
    ),
    ("send", "", "M17 3L9 11M17 3l-5 14-3-6-6-3z"),
    ("download", "", "M10 3.5v9M6 8.5l4 4 4-4M4 14v2.5h12V14"),
    ("plus", "", "M10 4.5v11M4.5 10h11"),
    (
        "bell",
        "M5.5 14V9a4.5 4.5 0 0 1 9 0v5z",
        "M3.5 14h13M8.5 16.8h3",
    ),
    ("panel", "", "M3 4.5h14v11H3zM8 4.5v11"),
    ("check", "", "M5 10.5l3.2 3.2L15 6.5"),
    ("close", "", "M5.5 5.5l9 9M14.5 5.5l-9 9"),
    ("chevron", "", "M7.5 5l5 5-5 5"),
    ("down", "", "M5 7.5l5 5 5-5"),
    ("image", "", "M3 4h14v12H3zM3 13l4-4 3 3 3-3 4 4"),
    (
        "info",
        "",
        "M10 3a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM10 9v4.5M10 6.5h.01",
    ),
    (
        "external",
        "",
        "M11.5 4H16v4.5M16 4l-6.5 6.5M14 11.5V16H4V6h4.5",
    ),
    ("lock", "", "M5 9h10v7.5H5zM7 9V6.5a3 3 0 0 1 6 0V9"),
    ("up", "", "M5 12.5l5-5 5 5"),
    ("left", "", "M12.5 5l-5 5 5 5"),
    ("warn", "M10 3l7.5 13.5h-15z", "M10 8v4M10 14.2h.01"),
    (
        "bold",
        "",
        "M6 4h5a3 3 0 0 1 0 6H6zM6 10h5.8a3 3 0 0 1 0 6H6z",
    ),
    ("italic", "", "M9 4h6M5 16h6M12 4L8 16"),
    (
        "list",
        "",
        "M8 5.5h8M8 10h8M8 14.5h8M4 5.5h.01M4 10h.01M4 14.5h.01",
    ),
    (
        "link",
        "",
        "M8.5 11.5l3-3M9 6.5l1.5-1.5a3 3 0 0 1 4.5 4.5L13.5 11M11 13.5L9.5 15A3 3 0 0 1 5 10.5L6.5 9",
    ),
    ("quote", "", "M4 4.5v11M8 7h8M8 10h8M8 13h5"),
    (
        "eye",
        "",
        "M2.5 10C4.5 6.5 7 5 10 5s5.5 1.5 7.5 5c-2 3.5-4.5 5-7.5 5s-5.5-1.5-7.5-5zM10 12.2a2.2 2.2 0 1 0 0-4.4 2.2 2.2 0 0 0 0 4.4z",
    ),
    ("minimize", "", "M4 10h12"),
    ("maximize", "", "M4.5 4.5h11v11h-11z"),
];

const fn folder(style: IconStyle) -> &'static str {
    match style {
        IconStyle::Line => "line",
        IconStyle::Duo => "duo",
        IconStyle::Full => "full",
    }
}

/// Where the glyph `name` in `style` is found among the assets.
#[must_use]
pub fn glyph_path(style: IconStyle, name: &str) -> String {
    format!("glyph/{}/{name}.svg", folder(style))
}

/// The drawing behind a path of [`glyph_path`].
pub(super) fn draw(path: &str) -> Option<String> {
    let (style, file) = path.strip_prefix("glyph/")?.split_once('/')?;
    let style = IconStyle::ALL.into_iter().find(|&s| folder(s) == style)?;
    let name = file.strip_suffix(".svg")?;
    let &(_, area, lines) = GLYPHS.iter().find(|(known, ..)| *known == name)?;
    Some(svg(style, area, lines))
}

/// One color is enough: the glyph is tinted where it is drawn.
fn svg(style: IconStyle, area: &str, lines: &str) -> String {
    let mut svg = String::from(concat!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" "##,
        r##"stroke="#000" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round">"##,
    ));
    // Writing into a string cannot fail.
    let _ = match (style, area.is_empty()) {
        (_, true) => write!(svg, r#"<path d="{lines}"/>"#),
        (IconStyle::Line, false) => write!(svg, r#"<path d="{area}"/><path d="{lines}"/>"#),
        (IconStyle::Duo, false) => write!(
            svg,
            r##"<path d="{area}" fill="#000" fill-opacity=".22"/><path d="{lines}"/>"##
        ),
        // The lines are cut out of the filled area.
        (IconStyle::Full, false) => write!(
            svg,
            concat!(
                r##"<mask id="cut" maskUnits="userSpaceOnUse" x="0" y="0" width="20" "##,
                r##"height="20"><rect width="20" height="20" fill="#fff" stroke="none"/>"##,
                r##"<path d="{lines}" stroke="#000"/></mask>"##,
                r##"<path d="{area}" fill="#000" mask="url(#cut)"/>"##,
            ),
            lines = lines,
            area = area
        ),
    };
    svg.push_str("</svg>");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_glyph_is_drawn_in_every_style() {
        for style in IconStyle::ALL {
            for (name, ..) in GLYPHS {
                let svg = draw(&glyph_path(style, name));
                assert!(svg.is_some_and(|svg| svg.contains("<path")), "{name}");
            }
        }
    }

    #[test]
    fn there_is_no_drawing_for_a_name_that_is_not_known() {
        assert_eq!(draw("glyph/line/nothing.svg"), None);
        assert_eq!(draw("glyph/neon/inbox.svg"), None);
    }
}
