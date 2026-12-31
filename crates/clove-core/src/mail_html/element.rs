//! What one element says about itself: its attributes, links and looks.

use markup5ever_rcdom::{Handle, NodeData};

use super::{
    Frame, Marks,
    style::{self, Style},
};
use crate::AccentColor;

/// The value of an attribute, if the node is an element that has it.
pub(super) fn attribute(node: &Handle, wanted: &str) -> Option<String> {
    let NodeData::Element { attrs, .. } = &node.data else {
        return None;
    };
    let attrs = attrs.borrow();
    let found = attrs.iter().find(|a| &*a.name.local == wanted);
    found.map(|a| a.value.to_string())
}

/// Longest link that is kept, in bytes.
const MAX_LINK: usize = 8 * 1024;

/// A link that may be followed.
pub(super) fn safe_link(address: &str) -> Option<String> {
    let address: String = address.trim().chars().filter(|c| !c.is_control()).collect();
    let starts = |scheme: &str| {
        let head = address.get(..scheme.len());
        head.is_some_and(|head| head.eq_ignore_ascii_case(scheme))
    };
    let web = starts("https://") || starts("http://") || starts("mailto:");
    (web && address.len() <= MAX_LINK).then_some(address)
}

pub(super) fn heading_level(name: &str) -> Option<u8> {
    let digit = name.strip_prefix('h')?;
    digit.parse().ok().filter(|level| (1..=6).contains(level))
}

/// The looks an element gives its text.
pub(super) fn marks_of(name: &str, node: &Handle, style: &Style, mut marks: Marks) -> Marks {
    marks.bold |= matches!(name, "b" | "strong" | "th") || heading_level(name).is_some();
    marks.italic |= matches!(name, "i" | "em" | "cite");
    marks.underline |= matches!(name, "u" | "ins");
    marks.strike |= matches!(name, "s" | "strike" | "del");
    if let Some(weight) = style.get("font-weight") {
        marks.bold = matches!(weight, "bold" | "bolder" | "600" | "700" | "800" | "900");
    }
    let own_color = style.get("color").and_then(style::color);
    let font_color = attribute(node, "color").and_then(|c| style::color(&c));
    marks.color = own_color.or(font_color).or(marks.color);
    let size = style.get("font-size").and_then(style::pixels);
    if let Some(size) = size.filter(|&s| s > 0) {
        marks.size = u8::try_from(size.clamp(10, 40)).ok();
    }
    if name == "a" {
        marks.link = attribute(node, "href").and_then(|href| safe_link(&href));
    }
    marks
}

/// The looks of an area, from its style and the old attributes.
pub(super) fn frame_of(node: &Handle, style: &Style) -> Frame {
    let background = style
        .get("background-color")
        .or_else(|| style.get("background"))
        .and_then(style::color)
        .or_else(|| attribute(node, "bgcolor").and_then(|c| style::color(&c)));
    let width = style
        .get("width")
        .and_then(style::width)
        .or_else(|| attribute(node, "width").and_then(|w| style::width(&w)));
    Frame {
        background,
        padding: style.get("padding").and_then(style::padding).unwrap_or(0),
        width,
    }
}

/// The fill an element asks for.
pub(super) fn background(node: &Handle) -> Option<AccentColor> {
    let written = attribute(node, "style").unwrap_or_default();
    frame_of(node, &Style::of(&written)).background
}
