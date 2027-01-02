//! Color tokens of the design system, one JSON file per color scheme.

use std::collections::BTreeMap;

use clove_core::{Accent, AccentColor, ColorScheme, READABLE};
use gpui_kit::Rgba;
use serde::Deserialize;

/// The file of a scheme.
const fn source(scheme: ColorScheme) -> &'static str {
    match scheme {
        ColorScheme::Graphit => include_str!("../../themes/graphit.json"),
        ColorScheme::Aubergine => include_str!("../../themes/aubergine.json"),
        ColorScheme::Hell => include_str!("../../themes/hell.json"),
        ColorScheme::Mitternacht => include_str!("../../themes/mitternacht.json"),
        ColorScheme::Wald => include_str!("../../themes/wald.json"),
        ColorScheme::Espresso => include_str!("../../themes/espresso.json"),
        ColorScheme::Schwarz => include_str!("../../themes/schwarz.json"),
        ColorScheme::Sand => include_str!("../../themes/sand.json"),
        ColorScheme::Nebel => include_str!("../../themes/nebel.json"),
    }
}

/// The name a scheme file gives a built-in accent.
const fn accent_name(accent: Accent) -> Option<&'static str> {
    match accent {
        Accent::Blau => Some("blau"),
        Accent::Petrol => Some("petrol"),
        Accent::Moos => Some("moos"),
        Accent::Pflaume => Some("pflaume"),
        Accent::Koralle => Some("koralle"),
        Accent::Ocker => Some("ocker"),
        Accent::Custom(_) => None,
    }
}

/// Percent of a custom color in the selection at most, in dark and light schemes.
const SELECTION_MIX: (u8, u8) = (24, 16);

macro_rules! palette {
    ($($(#[$doc:meta])* $name:ident),+ $(,)?) => {
        /// All colors of one look, named like the design system tokens.
        #[derive(Debug, Clone, PartialEq, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub struct Palette {
            $($(#[$doc])* pub $name: Rgba,)+
            /// Main buttons, from the accent.
            #[serde(skip)]
            pub primary: Rgba,
            /// Text on main buttons.
            #[serde(skip)]
            pub primary_ink: Rgba,
            /// Focus rings, progress, unread marks and switched on tools.
            #[serde(skip)]
            pub accent: Rgba,
            /// Selected rows.
            #[serde(skip)]
            pub selection: Rgba,
            accents: BTreeMap<String, AccentColors>,
        }
    };
}

palette! {
    /// Window background.
    bg,
    /// Panels and dialogs.
    panel,
    /// Menus and what is dragged.
    float,
    /// Tint of secondary buttons and hovered rows. Translucent, so that it works on every
    /// surface.
    control,
    /// The same, under the pointer.
    control_hover,
    /// Borders of fields and menus.
    line,
    /// Borders that have to be seen, such as those of checkboxes.
    line_strong,
    /// Main text.
    text,
    /// Secondary text.
    muted,
    /// Success.
    ok,
    /// Error texts.
    bad,
    /// Buttons that destroy something.
    danger,
    /// Text on those.
    danger_ink,
    /// Shadow of floating surfaces.
    shadow,
    /// Dims the window behind a dialog.
    veil,
    /// What is due.
    important,
    /// Spam.
    spam,
    /// Behind a mail in the spam folder.
    spam_soft,
    /// Lights in the pictures of the start page.
    glow,
    /// Color of an address.
    addr_blau,
    /// Color of an address.
    addr_petrol,
    /// Color of an address.
    addr_moos,
    /// Color of an address.
    addr_pflaume,
    /// Color of an address.
    addr_koralle,
    /// Color of an address.
    addr_ocker,
    /// Color of an address.
    addr_grau,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct AccentColors {
    primary: Rgba,
    primary_ink: Rgba,
    accent: Rgba,
    selection: Rgba,
}

impl Palette {
    /// Background of a tool that is switched on.
    #[must_use]
    pub fn switched_on(&self) -> Rgba {
        Rgba {
            a: 0.2,
            ..self.accent
        }
    }

    /// Behind marked text in a field: the accent, thin enough to read through.
    #[must_use]
    pub fn marked_text(&self) -> Rgba {
        Rgba {
            a: 0.22,
            ..self.accent
        }
    }

    /// Behind a found word: the color of what stands out, thin enough to read through. The
    /// one that is stepped to is stronger.
    #[must_use]
    pub fn found(&self, stepped_to: bool) -> Rgba {
        Rgba {
            a: if stepped_to { 0.6 } else { 0.28 },
            ..self.important
        }
    }

    /// The colors an address can have.
    #[must_use]
    pub fn addresses(&self) -> [Rgba; 7] {
        [
            self.addr_blau,
            self.addr_petrol,
            self.addr_moos,
            self.addr_pflaume,
            self.addr_koralle,
            self.addr_ocker,
            self.addr_grau,
        ]
    }

    /// Reads the colors of a scheme and lays the accent over them.
    ///
    /// # Panics
    ///
    /// Only if a theme file is broken, which a test rules out.
    #[must_use]
    pub fn load(scheme: ColorScheme, accent: Accent) -> Self {
        // The files are part of the program and a test reads every one of them.
        #[allow(clippy::expect_used)]
        let mut palette: Self = serde_json::from_str(source(scheme)).expect("theme file");
        palette.apply(accent);
        palette
    }

    fn apply(&mut self, accent: Accent) {
        let built_in = accent_name(accent).and_then(|name| self.accents.get(name).copied());
        let colors = match (built_in, accent) {
            (Some(colors), _) => colors,
            (None, Accent::Custom(color)) => self.own_accent(color),
            (None, _) => return,
        };
        self.primary = colors.primary;
        self.primary_ink = colors.primary_ink;
        self.accent = colors.accent;
        self.selection = colors.selection;
    }

    /// Main buttons take the chosen color as it is. Focus rings, links and unread marks stand
    /// on the grounds, so there its lightness is moved until it can be seen on all of them.
    fn own_accent(&self, color: AccentColor) -> AccentColors {
        let fill = rgba(color);
        let grounds = [self.bg, self.panel, self.float];
        let seen = grounds
            .into_iter()
            .fold(color, |seen, ground| seen.readable_on(opaque(ground)));
        AccentColors {
            primary: fill,
            primary_ink: rgba(color.ink()),
            accent: rgba(seen),
            selection: self.own_selection(fill),
        }
    }

    /// The panel with as much of `fill` as leaves every text of a selected row readable.
    fn own_selection(&self, fill: Rgba) -> Rgba {
        let most = if self.is_light() {
            SELECTION_MIX.1
        } else {
            SELECTION_MIX.0
        };
        (0..=most)
            .rev()
            .map(|percent| {
                let a = f32::from(percent) / 100.;
                self.panel.blend(Rgba { a, ..fill })
            })
            .find(|&ground| self.reads_on(ground))
            .unwrap_or(self.panel)
    }

    fn reads_on(&self, ground: Rgba) -> bool {
        let ground = opaque(ground);
        [self.text, self.muted, self.important, self.spam]
            .into_iter()
            .chain(self.addresses())
            .all(|ink| opaque(ink).contrast(ground) >= READABLE)
    }

    /// The color of the main buttons, to start the color wheel with.
    #[must_use]
    pub fn main_color(&self) -> AccentColor {
        opaque(self.primary)
    }

    /// Whether the background is bright, which the toolkit's own parts have to know.
    #[must_use]
    pub fn is_light(&self) -> bool {
        let Rgba { r, g, b, .. } = self.bg;
        0.2126 * r + 0.7152 * g + 0.0722 * b > 0.5
    }
}

fn rgba(color: AccentColor) -> Rgba {
    gpui_kit::rgb(u32::from_be_bytes([0, color.red, color.green, color.blue]))
}

/// A color of a theme without its transparency.
#[must_use]
pub fn opaque(color: Rgba) -> AccentColor {
    let [red, green, blue] = [color.r, color.g, color.b].map(|share| {
        // A share of a color is between nothing and full.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let byte = (share.clamp(0., 1.) * 255.).round() as u8;
        byte
    });
    AccentColor::new(red, green, blue)
}

#[cfg(test)]
mod tests {
    use clove_core::{Hsv, mail_html::Shade};

    use super::*;

    #[test]
    fn every_scheme_gives_every_accent_colors_of_its_own() {
        for scheme in ColorScheme::ALL {
            let colors = Accent::BUILT_IN.map(|accent| Palette::load(scheme, accent));
            for (palette, accent) in colors.iter().zip(Accent::BUILT_IN) {
                assert!(palette.accent.a > 0., "{scheme:?} {accent:?}");
                assert!(palette.selection.a > 0., "{scheme:?} {accent:?}");
            }
        }
    }

    #[test]
    fn the_colors_of_a_mail_can_be_read_in_every_dark_scheme() {
        let inks = [
            AccentColor::BLACK,
            AccentColor::new(0x1f, 0x23, 0x28),
            AccentColor::new(0x59, 0x63, 0x6e),
            AccentColor::new(0x00, 0x00, 0xff),
            AccentColor::new(0x88, 0x88, 0x88),
        ];
        let fills = [
            AccentColor::WHITE,
            AccentColor::new(0xf2, 0xf2, 0xf2),
            AccentColor::new(0xe6, 0xf4, 0xee),
            AccentColor::new(0xff, 0xf3, 0xb0),
        ];
        for scheme in ColorScheme::ALL {
            let palette = Palette::load(scheme, Accent::Blau);
            if palette.is_light() {
                continue;
            }
            let panel = opaque(palette.panel);
            let shade = Shade::new(panel);
            for fill in fills {
                let ground = shade.fill(fill);
                for color in inks {
                    let ratio = shade.ink(color, ground).contrast(ground);
                    let name = (color.text(), fill.text());
                    assert!(ratio >= READABLE, "{scheme:?} {name:?}: {ratio}");
                }
            }
        }
    }

    #[test]
    fn a_color_of_ones_own_fills_the_button_and_is_seen_on_the_panel() {
        let own = AccentColor::new(0x20, 0x20, 0x30);

        let palette = Palette::load(ColorScheme::Graphit, Accent::Custom(own));

        assert_eq!(palette.main_color(), own);
        let seen = opaque(palette.accent).contrast(opaque(palette.panel));
        assert!(seen >= READABLE, "{seen}");
    }

    #[test]
    fn any_color_of_ones_own_can_be_read_in_every_scheme() {
        let mut colors = vec![AccentColor::BLACK, AccentColor::WHITE];
        for hue in (0_u16..360).step_by(30) {
            for (saturation, value) in [(0.5, 1.), (1., 1.), (1., 0.5), (0.3, 0.3)] {
                let hue = f32::from(hue);
                colors.push(
                    Hsv {
                        hue,
                        saturation,
                        value,
                    }
                    .color(),
                );
            }
        }
        for scheme in ColorScheme::ALL {
            for &color in &colors {
                let palette = Palette::load(scheme, Accent::Custom(color));
                let name = color.text();
                for ground in [palette.bg, palette.panel, palette.float] {
                    let ratio = opaque(palette.accent).contrast(opaque(ground));
                    assert!(ratio >= READABLE, "{scheme:?} {name} accent: {ratio}");
                }
                assert!(palette.reads_on(palette.selection), "{scheme:?} {name}");
                let ink = opaque(palette.primary_ink).contrast(opaque(palette.primary));
                assert!(ink >= READABLE, "{scheme:?} {name} button: {ink}");
            }
        }
    }
}
