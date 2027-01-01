//! The colors of a mail turned for a dark ground. Mails count on light paper, so light fills
//! become dark ones and dark letters light ones, while strong colors stay as the sender chose
//! them.

use crate::AccentColor;

/// Fills lighter than this that are no strong color are turned.
const DARK: f32 = 0.35;
/// From this spread of its parts on a color counts as strong, unless it is very light.
const STRONG: f32 = 0.25;
const PALE: f32 = 0.75;
/// The most of its own color a turned fill keeps.
const TINT: f32 = 0.2;
/// The lightest that letters become.
const BRIGHTEST: f32 = 0.93;

/// Turns the colors of one mail that is drawn on a dark panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shade {
    panel: AccentColor,
}

/// Hue from 0 to 6, saturation and lightness.
fn hsl(color: AccentColor) -> (f32, f32, f32) {
    let [r, g, b] = [color.red, color.green, color.blue].map(|c| f32::from(c) / 255.);
    let (high, low) = (r.max(g).max(b), r.min(g).min(b));
    let span = high - low;
    let light = f32::midpoint(high, low);
    let hue = if span == 0. {
        0.
    } else if color.red >= color.green && color.red >= color.blue {
        ((g - b) / span).rem_euclid(6.)
    } else if color.green >= color.blue {
        (b - r) / span + 2.
    } else {
        (r - g) / span + 4.
    };
    let room = 1. - (2. * light - 1.).abs();
    let saturation = if room <= 0. { 0. } else { span / room };
    (hue, saturation, light)
}

fn from_hsl(hue: f32, saturation: f32, light: f32) -> AccentColor {
    let chroma = (1. - (2. * light - 1.).abs()) * saturation;
    let part = |offset: f32| {
        let k = (offset + hue).rem_euclid(6.);
        let share = (k.min(4. - k)).clamp(0., 1.);
        crate::accent::byte(light + chroma * (0.5 - share))
    };
    // The share of red is lowest opposite of red, and so on round the wheel.
    AccentColor::new(part(5.), part(3.), part(1.))
}

fn chroma(color: AccentColor) -> f32 {
    let parts = [color.red, color.green, color.blue];
    let high = parts.into_iter().max().unwrap_or(0);
    let low = parts.into_iter().min().unwrap_or(0);
    f32::from(high - low) / 255.
}

impl Shade {
    /// For a mail on a panel of this color.
    #[must_use]
    pub const fn new(panel: AccentColor) -> Self {
        Self { panel }
    }

    /// A fill. Light and grey ones become dark ones near the panel, with their steps kept.
    /// Strong colors and those that are dark already stay.
    #[must_use]
    pub fn fill(self, color: AccentColor) -> AccentColor {
        let (_, _, light) = hsl(color);
        let strong = chroma(color) >= STRONG && light <= PALE;
        if light <= DARK || strong {
            return color;
        }
        let base = self.panel.towards(AccentColor::WHITE, (1. - light) * 0.35);
        base.towards(color, (chroma(color) * 0.9).min(TINT))
    }

    /// Letters on a fill that was turned: dark ones become light ones of the same hue, as
    /// light as it takes to be read on `ground`.
    #[must_use]
    pub fn ink(self, color: AccentColor, ground: AccentColor) -> AccentColor {
        let (hue, saturation, light) = hsl(color);
        let turned = if light < 0.5 {
            from_hsl(hue, saturation, (1. - light).min(BRIGHTEST))
        } else {
            color
        };
        turned.readable_on(ground)
    }

    /// A line around a box. Light grey ones would shine and black ones would vanish, so
    /// both become a quiet one.
    #[must_use]
    pub fn line(self, color: AccentColor) -> AccentColor {
        if chroma(color) < STRONG {
            self.panel.towards(AccentColor::WHITE, 0.16)
        } else {
            color
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::READABLE;

    const PANEL: AccentColor = AccentColor::new(0x15, 0x16, 0x1A);
    const GREY: AccentColor = AccentColor::new(0xf2, 0xf2, 0xf2);
    const GREEN: AccentColor = AccentColor::new(0x1f, 0x88, 0x3d);
    const NIGHT: AccentColor = AccentColor::new(0x0b, 0x2e, 0x26);

    #[test]
    fn light_fills_become_dark_and_strong_and_dark_ones_stay() {
        let shade = Shade::new(PANEL);

        assert_eq!(shade.fill(AccentColor::WHITE), PANEL);
        let page = shade.fill(GREY);
        assert!(page != PANEL && page.contrast(AccentColor::WHITE) > 12.);
        assert_eq!(shade.fill(GREEN), GREEN);
        assert_eq!(shade.fill(NIGHT), NIGHT);
        let yellow = shade.fill(AccentColor::new(0xff, 0xf3, 0xb0));
        assert!(yellow.red > yellow.blue && yellow.contrast(AccentColor::WHITE) > 7.);
    }

    #[test]
    fn letters_can_be_read_and_keep_their_hue() {
        let shade = Shade::new(PANEL);
        let blue = AccentColor::new(0x09, 0x39, 0x8a);
        for color in [AccentColor::BLACK, blue, GREEN, GREY] {
            let ink = shade.ink(color, PANEL);
            assert!(ink.contrast(PANEL) >= READABLE, "{}", color.text());
        }
        let ink = shade.ink(blue, PANEL);
        assert!(ink.blue > ink.red && ink.blue > ink.green);
        assert!(shade.ink(AccentColor::BLACK, PANEL).red < 255);
    }

    #[test]
    fn hue_saturation_and_lightness_lead_back_to_the_color() {
        for color in [PANEL, GREY, GREEN, NIGHT, AccentColor::new(200, 40, 130)] {
            let (hue, saturation, light) = hsl(color);
            assert_eq!(from_hsl(hue, saturation, light), color, "{}", color.text());
        }
    }
}
