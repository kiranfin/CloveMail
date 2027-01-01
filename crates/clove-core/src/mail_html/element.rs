//! What one element says about itself: its attributes, links and looks.

use markup5ever_rcdom::{Handle, NodeData};

use super::{
    Align, Frame, Marks, Sides, VAlign,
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

fn background(node: &Handle, style: &Style) -> Option<AccentColor> {
    style
        .get("background-color")
        .or_else(|| style.get("background"))
        .and_then(style::color)
        .or_else(|| attribute(node, "bgcolor").and_then(|c| style::color(&c)))
}

/// The names of a shorthand and of its four sides, top, right, bottom and left.
const PADDING: [&str; 5] = [
    "padding",
    "padding-top",
    "padding-right",
    "padding-bottom",
    "padding-left",
];
const BORDER: [&str; 5] = [
    "border",
    "border-top",
    "border-right",
    "border-bottom",
    "border-left",
];

fn padding(style: &Style, usual: u8) -> Sides {
    let all = style.get(PADDING[0]).and_then(style::sides);
    let side = |at: usize| {
        let own = style.get(PADDING[at + 1]).and_then(style::room);
        own.or_else(|| all.map(|all| style::room(all[at]).unwrap_or(0)))
            .unwrap_or(usual)
    };
    Sides {
        top: side(0),
        right: side(1),
        bottom: side(2),
        left: side(3),
    }
}

/// How thick the line a `border` shorthand asks for is.
fn thickness(value: &str) -> u8 {
    let mut words = value.split_whitespace();
    if words.clone().any(|w| matches!(w, "none" | "hidden")) {
        return 0;
    }
    words
        .find_map(style::room)
        .map_or_else(|| u8::from(style::color_in(value).is_some()), |w| w.min(8))
}

/// The lines around a box and their color.
fn border(style: &Style) -> (Sides, Option<AccentColor>) {
    let all = style.get(BORDER[0]);
    let widths = style.get("border-width").and_then(style::sides);
    let side = |at: usize| {
        let own = style.get(BORDER[at + 1]).or(all).map(thickness);
        let wide = widths.and_then(|w| style::room(w[at]));
        wide.or(own).unwrap_or(0).min(8)
    };
    let sides = Sides {
        top: side(0),
        right: side(1),
        bottom: side(2),
        left: side(3),
    };
    let named = BORDER.iter().rev().find_map(|name| style.get(name));
    let color = style.get("border-color").or(named);
    let none = style.get("border-style").is_some_and(|s| s == "none");
    match (none, color.and_then(style::color_in)) {
        (false, Some(color)) => (sides, Some(color)),
        _ => (Sides::default(), None),
    }
}

/// Where `margin` says the box stands.
fn margins(style: &Style) -> (u8, u8, Option<Align>) {
    let all = style.get("margin").and_then(style::sides);
    let side = |name: &str, at: usize| style.get(name).or_else(|| all.map(|all| all[at]));
    let room = |name, at| side(name, at).and_then(style::room).unwrap_or(0);
    let auto = |name, at| side(name, at).is_some_and(|v| v.eq_ignore_ascii_case("auto"));
    let place = match (auto("margin-left", 3), auto("margin-right", 1)) {
        (true, true) => Some(Align::Center),
        (true, false) => Some(Align::Right),
        _ => None,
    };
    (room("margin-top", 0), room("margin-bottom", 2), place)
}

pub(super) fn valign(node: &Handle, style: &Style) -> Option<VAlign> {
    let written = style.get("vertical-align").map(str::to_owned);
    let written = written.or_else(|| attribute(node, "valign"))?;
    match written.trim().to_ascii_lowercase().as_str() {
        "top" => Some(VAlign::Top),
        "middle" => Some(VAlign::Middle),
        "bottom" => Some(VAlign::Bottom),
        _ => None,
    }
}

/// What a box takes over from what is around it.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Around {
    /// Room inside, if the box says none itself.
    pub(super) padding: u8,
    pub(super) valign: VAlign,
    /// Where the box stands, if it says nothing itself.
    pub(super) place: Align,
}

/// The looks of an area, from its style and the old attributes.
pub(super) fn frame_of(node: &Handle, style: &Style, around: Around) -> Frame {
    let size = |name: &str| {
        let written = style.get(name).and_then(style::width);
        written.or_else(|| attribute(node, name).and_then(|w| style::width(&w)))
    };
    let (border, border_color) = border(style);
    let (above, below, place) = margins(style);
    let radius = style.get("border-radius").and_then(style::sides);
    Frame {
        background: background(node, style),
        padding: padding(style, around.padding),
        above,
        below,
        width: size("width"),
        max_width: style
            .get("max-width")
            .and_then(style::pixels)
            .filter(|&w| w > 0),
        border,
        border_color,
        radius: radius.and_then(|r| style::room(r[0])).unwrap_or(0),
        valign: valign(node, style).unwrap_or(around.valign),
        place: place.unwrap_or(around.place),
        fit: false,
    }
}
