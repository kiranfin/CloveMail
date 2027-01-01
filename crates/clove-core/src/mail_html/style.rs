//! The few looks that are taken from attributes, style sheets and inline styles.

use super::{Align, Width};
use crate::AccentColor;

/// The declarations that count for an element. Later ones win.
#[derive(Debug, Default)]
pub(super) struct Style<'a>(Vec<(&'a str, &'a str)>);

impl<'a> Style<'a> {
    /// Adds the declarations of `written`, which win over those before.
    pub(super) fn add(&mut self, written: &'a str) {
        let declarations = written.split(';').filter_map(|declaration| {
            let (name, value) = declaration.split_once(':')?;
            let value = value.trim();
            let value = value.strip_suffix("!important").unwrap_or(value);
            Some((name.trim(), value.trim()))
        });
        self.0.extend(declarations);
    }

    pub(super) fn get(&self, name: &str) -> Option<&'a str> {
        let mut found = self.0.iter().rev();
        found
            .find(|(known, _)| known.eq_ignore_ascii_case(name))
            .map(|&(_, value)| value)
    }

    /// Whether the element is meant to be unseen, as preview lines of newsletters are.
    pub(super) fn hides(&self) -> bool {
        let is = |name, value| {
            self.get(name)
                .is_some_and(|v| v.eq_ignore_ascii_case(value))
        };
        let zero = |name| self.get(name).is_some_and(|v| pixels(v) == Some(0));
        is("display", "none")
            || is("visibility", "hidden")
            || is("mso-hide", "all")
            || zero("font-size") && zero("line-height")
            || zero("max-height") && is("overflow", "hidden")
    }
}

const NAMED: &[(&str, u32)] = &[
    ("black", 0x00_00_00),
    ("windowtext", 0x00_00_00),
    ("white", 0xff_ff_ff),
    ("red", 0xff_00_00),
    ("green", 0x00_80_00),
    ("blue", 0x00_00_ff),
    ("yellow", 0xff_ff_00),
    ("orange", 0xff_a5_00),
    ("purple", 0x80_00_80),
    ("gray", 0x80_80_80),
    ("grey", 0x80_80_80),
    ("silver", 0xc0_c0_c0),
    ("navy", 0x00_00_80),
    ("teal", 0x00_80_80),
];

fn from_number(number: u32) -> AccentColor {
    let [_, red, green, blue] = number.to_be_bytes();
    AccentColor::new(red, green, blue)
}

fn hex(digits: &str) -> Option<AccentColor> {
    if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let long = match digits.len() {
        3 => digits.chars().flat_map(|c| [c, c]).collect(),
        6 => digits.to_owned(),
        _ => return None,
    };
    u32::from_str_radix(&long, 16).ok().map(from_number)
}

fn rgb(arguments: &str) -> Option<AccentColor> {
    let inside = arguments.split_once('(')?.1.strip_suffix(')')?;
    let mut parts = inside.split(',').map(str::trim);
    let mut share = || parts.next()?.parse::<u8>().ok();
    let color = AccentColor::new(share()?, share()?, share()?);
    // Fully transparent is no color at all.
    let unseen = parts
        .next()
        .is_some_and(|alpha| alpha.parse() == Ok(0.0_f32));
    (!unseen).then_some(color)
}

/// `#abc`, `#aabbcc`, `rgb()`, `rgba()` or one of the common names. Old mails also leave the
/// `#` away in attributes.
pub(super) fn color(value: &str) -> Option<AccentColor> {
    let value = value.trim();
    if let Some(digits) = value.strip_prefix('#') {
        return hex(digits);
    }
    if value.starts_with("rgb") {
        return rgb(value);
    }
    let named = NAMED
        .iter()
        .find(|(name, _)| value.eq_ignore_ascii_case(name));
    named
        .map(|&(_, number)| from_number(number))
        .or_else(|| hex(value))
}

/// A whole number of pixels from `12`, `12px`, `12.5px` or `9pt`, as Word writes it.
pub(super) fn pixels(value: &str) -> Option<u16> {
    let value = value.trim();
    let points = value.strip_suffix("pt");
    let number = points.or_else(|| value.strip_suffix("px"));
    let number = number.unwrap_or(value).trim();
    let whole = number.split_once('.').map_or(number, |(whole, _)| whole);
    let whole: u16 = whole.parse().ok()?;
    // Three points are four pixels.
    Some(match points {
        Some(_) => whole.saturating_add(whole.saturating_add(1) / 3),
        None => whole,
    })
}

pub(super) fn width(value: &str) -> Option<Width> {
    if let Some(share) = value.trim().strip_suffix('%') {
        let share: u8 = share.trim().parse().ok()?;
        return (1..=100).contains(&share).then_some(Width::Percent(share));
    }
    pixels(value).filter(|&p| p > 0).map(Width::Pixels)
}

pub(super) fn align(value: &str) -> Option<Align> {
    match value.trim().to_ascii_lowercase().as_str() {
        "left" | "start" | "justify" => Some(Align::Left),
        "center" | "middle" => Some(Align::Center),
        "right" | "end" => Some(Align::Right),
        _ => None,
    }
}

/// Pixels of room or of a line, kept within reason.
pub(super) fn room(value: &str) -> Option<u8> {
    pixels(value).map(|p| u8::try_from(p.min(40)).unwrap_or(40))
}

/// The parts of a shorthand of one to four values, as top, right, bottom and left.
pub(super) fn sides(value: &str) -> Option<[&str; 4]> {
    let mut parts = value.split_whitespace();
    let top = parts.next()?;
    let right = parts.next().unwrap_or(top);
    let bottom = parts.next().unwrap_or(top);
    let left = parts.next().unwrap_or(right);
    Some([top, right, bottom, left])
}

/// The first color among the words of a shorthand such as `1px solid #ccc`.
pub(super) fn color_in(value: &str) -> Option<AccentColor> {
    if let Some(at) = value.find("rgb") {
        let end = value[at..].find(')')?;
        return color(&value[at..=at + end]);
    }
    let words = value.split_whitespace();
    // A bare number is a width, not a color without its `#`.
    let mut words = words.filter(|w| !w.chars().next().is_some_and(|c| c.is_ascii_digit()));
    words.find_map(color)
}
