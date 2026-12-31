//! Every color scheme of the app has to be readable. The schemes are data of the app crate;
//! the rule they have to hold lives here.

use serde_json::Value;

use crate::{AccentColor, ColorScheme, READABLE};

const SCHEMES: [(ColorScheme, &str); 9] = [
    (
        ColorScheme::Graphit,
        include_str!("../../clove-app/themes/graphit.json"),
    ),
    (
        ColorScheme::Aubergine,
        include_str!("../../clove-app/themes/aubergine.json"),
    ),
    (
        ColorScheme::Hell,
        include_str!("../../clove-app/themes/hell.json"),
    ),
    (
        ColorScheme::Mitternacht,
        include_str!("../../clove-app/themes/mitternacht.json"),
    ),
    (
        ColorScheme::Wald,
        include_str!("../../clove-app/themes/wald.json"),
    ),
    (
        ColorScheme::Espresso,
        include_str!("../../clove-app/themes/espresso.json"),
    ),
    (
        ColorScheme::Schwarz,
        include_str!("../../clove-app/themes/schwarz.json"),
    ),
    (
        ColorScheme::Sand,
        include_str!("../../clove-app/themes/sand.json"),
    ),
    (
        ColorScheme::Nebel,
        include_str!("../../clove-app/themes/nebel.json"),
    ),
];
const ADDRESSES: [&str; 7] = [
    "blau", "petrol", "moos", "pflaume", "koralle", "ocker", "grau",
];
/// Lines and boxes need less than text does.
const SEEN: f32 = 3.0;

/// `#RRGGBB` or `#RRGGBBAA`, the latter laid over `under`.
fn color(text: &str, under: AccentColor) -> AccentColor {
    let solid = AccentColor::parse(&text[..7]).unwrap();
    let Some(alpha) = text.get(7..).filter(|alpha| !alpha.is_empty()) else {
        return solid;
    };
    let alpha = f32::from(u8::from_str_radix(alpha, 16).unwrap()) / 255.;
    let mix = |top: u8, below: u8| {
        let value = f32::from(top) * alpha + f32::from(below) * (1. - alpha);
        // A mix of two bytes is a byte.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let byte = value.round() as u8;
        byte
    };
    AccentColor::new(
        mix(solid.red, under.red),
        mix(solid.green, under.green),
        mix(solid.blue, under.blue),
    )
}

struct Scheme(Value);

impl Scheme {
    fn get(&self, token: &str) -> AccentColor {
        color(self.0[token].as_str().unwrap(), AccentColor::BLACK)
    }

    /// Every surface text lies on: the three grounds, the selection and the tints.
    fn grounds(&self) -> Vec<AccentColor> {
        let solid = ["bg", "panel", "float", "selection"].map(|name| self.get(name));
        let tinted = ["bg", "panel", "float"]
            .map(|name| color(self.0["control"].as_str().unwrap(), self.get(name)));
        let hovered = color(self.0["control-hover"].as_str().unwrap(), self.get("bg"));
        let selected = self.0["accents"]
            .as_object()
            .unwrap()
            .values()
            .map(|accent| color(accent["selection"].as_str().unwrap(), AccentColor::BLACK));
        solid
            .into_iter()
            .chain(tinted)
            .chain([hovered])
            .chain(selected)
            .collect()
    }
}

fn schemes() -> impl Iterator<Item = (ColorScheme, Scheme)> {
    SCHEMES
        .into_iter()
        .map(|(name, text)| (name, Scheme(serde_json::from_str(text).unwrap())))
}

#[test]
fn there_is_a_file_for_every_scheme() {
    for scheme in ColorScheme::ALL {
        assert!(
            SCHEMES.iter().any(|(known, _)| *known == scheme),
            "{scheme:?}"
        );
    }
}

#[test]
fn text_and_address_colors_can_be_read_on_every_surface() {
    for (name, scheme) in schemes() {
        let text = ["text", "muted", "important", "spam"].map(String::from);
        let addresses = ADDRESSES.map(|address| format!("addr-{address}"));
        for ground in scheme.grounds() {
            for token in text.iter().chain(&addresses) {
                let ratio = scheme.get(token).contrast(ground);
                assert!(
                    ratio >= READABLE,
                    "{name:?} {token} on {}: {ratio}",
                    ground.text()
                );
            }
        }
    }
}

#[test]
fn accents_and_edges_can_be_seen_and_buttons_read() {
    for (name, scheme) in schemes() {
        let panel = scheme.get("panel");
        assert!(
            scheme.get("line-strong").contrast(panel) >= SEEN,
            "{name:?} line-strong"
        );
        let buttons = [("primary", "primary-ink"), ("danger", "danger-ink")];
        let danger = scheme.get(buttons[1].0).contrast(scheme.get(buttons[1].1));
        assert!(danger >= READABLE, "{name:?} danger: {danger}");
        for (accent, colors) in scheme.0["accents"].as_object().unwrap() {
            let of = |key: &str| color(colors[key].as_str().unwrap(), AccentColor::BLACK);
            let button = of(buttons[0].0).contrast(of(buttons[0].1));
            assert!(button >= READABLE, "{name:?} {accent} button: {button}");
            for ground in ["bg", "panel", "float"] {
                let ratio = of("accent").contrast(scheme.get(ground));
                assert!(ratio >= READABLE, "{name:?} {accent} on {ground}: {ratio}");
            }
        }
    }
}

#[test]
fn errors_and_the_band_behind_spam_can_be_read() {
    for (name, scheme) in schemes() {
        for ground in ["bg", "panel", "float"] {
            let ground = scheme.get(ground);
            let ratio = scheme.get("bad").contrast(ground);
            assert!(
                ratio >= READABLE,
                "{name:?} bad on {}: {ratio}",
                ground.text()
            );
            // Success is only a sign or a bar, never the words.
            let ratio = scheme.get("ok").contrast(ground);
            assert!(ratio >= SEEN, "{name:?} ok on {}: {ratio}", ground.text());
        }
        let band = color(scheme.0["spam-soft"].as_str().unwrap(), scheme.get("panel"));
        for token in ["text", "muted", "spam"] {
            let ratio = scheme.get(token).contrast(band);
            assert!(ratio >= READABLE, "{name:?} {token} on spam-soft: {ratio}");
        }
    }
}
