//! What the user can change about the look of the app.

use serde::{Deserialize, Serialize};

use crate::AccentColor;

/// Color scheme of the whole app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ColorScheme {
    /// Neutral dark.
    #[default]
    Graphit,
    /// Violet dark.
    Aubergine,
    /// Light.
    Hell,
    /// Deep blue dark.
    Mitternacht,
    /// Green dark.
    Wald,
    /// Brown dark.
    Espresso,
    /// Pure black.
    Schwarz,
    /// Warm light.
    Sand,
    /// Cool light.
    Nebel,
}

impl ColorScheme {
    /// All schemes, in the order they are offered.
    pub const ALL: [Self; 9] = [
        Self::Graphit,
        Self::Hell,
        Self::Nebel,
        Self::Sand,
        Self::Wald,
        Self::Mitternacht,
        Self::Aubergine,
        Self::Espresso,
        Self::Schwarz,
    ];
}

/// Color of the main button, of focus rings and of the selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Accent {
    /// Blue.
    #[default]
    Blau,
    /// Blue green.
    Petrol,
    /// Moss green.
    Moos,
    /// Plum.
    Pflaume,
    /// Coral.
    Koralle,
    /// Ochre.
    Ocker,
    /// One of the user's own, from the color wheel.
    #[serde(untagged)]
    Custom(AccentColor),
}

impl Accent {
    /// The accents that come with the app.
    pub const BUILT_IN: [Self; 6] = [
        Self::Blau,
        Self::Petrol,
        Self::Moos,
        Self::Pflaume,
        Self::Koralle,
        Self::Ocker,
    ];
}

/// Which fonts the app writes with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Typeface {
    /// Geist everywhere.
    #[default]
    Klar,
    /// Figtree everywhere.
    Weich,
    /// Geist for the interface, a book face for headings and mail text.
    Buch,
}

impl Typeface {
    /// All type options.
    pub const ALL: [Self; 3] = [Self::Klar, Self::Weich, Self::Buch];

    /// The family of menus, lists and buttons.
    #[must_use]
    pub const fn interface_family(self) -> &'static str {
        match self {
            Self::Klar | Self::Buch => "Geist",
            Self::Weich => "Figtree",
        }
    }

    /// The family of headings and mail text.
    #[must_use]
    pub const fn reading_family(self) -> &'static str {
        match self {
            Self::Klar => "Geist",
            Self::Weich => "Figtree",
            // Part of Windows, so nothing has to be bundled for it.
            Self::Buch => "Georgia",
        }
    }
}

/// How the glyphs are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum IconStyle {
    /// Lines only.
    #[default]
    Line,
    /// Lines on a faint area.
    Duo,
    /// A filled area.
    Full,
}

impl IconStyle {
    /// All styles.
    pub const ALL: [Self; 3] = [Self::Line, Self::Duo, Self::Full];
}

/// How round the corners are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Corners {
    /// Nearly square.
    Eckig,
    /// The usual rounding.
    #[default]
    Weich,
    /// Very round.
    Rund,
}

impl Corners {
    /// All roundings.
    pub const ALL: [Self; 3] = [Self::Eckig, Self::Weich, Self::Rund];
}

/// The picture at the foot of the start page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Scene {
    /// No picture.
    Off,
    /// Mountains at a lake.
    #[default]
    See,
    /// A forest.
    Wald,
    /// Hills with a house.
    Huegel,
    /// A town at night.
    Stadt,
}

/// All look settings together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    /// Color scheme.
    pub scheme: ColorScheme,
    /// Accent color.
    pub accent: Accent,
    /// Fonts.
    pub typeface: Typeface,
    /// How glyphs are drawn.
    pub icons: IconStyle,
    /// Rounding.
    pub corners: Corners,
    /// Picture of the start page.
    pub scene: Scene,
}

/// A ready made look (Stimmung). Choosing one sets every value of [`Appearance`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    /// The default.
    Graphit,
    /// Cool and light.
    Seeufer,
    /// Green.
    Waldhuette,
    /// Plum and round.
    Lavendelfeld,
    /// Warm, with a book face.
    Kaminabend,
    /// Deep blue.
    Nachtzug,
}

impl Mood {
    /// All moods, in the order they are offered.
    pub const ALL: [Self; 6] = [
        Self::Graphit,
        Self::Seeufer,
        Self::Waldhuette,
        Self::Lavendelfeld,
        Self::Kaminabend,
        Self::Nachtzug,
    ];

    /// The values this mood stands for.
    #[must_use]
    pub const fn appearance(self) -> Appearance {
        use {
            Accent as A, ColorScheme as C, Corners as R, IconStyle as I, Scene as S, Typeface as T,
        };
        let (scheme, accent, scene, icons, typeface, corners) = match self {
            Self::Graphit => (C::Graphit, A::Blau, S::See, I::Line, T::Klar, R::Weich),
            Self::Seeufer => (C::Nebel, A::Petrol, S::See, I::Line, T::Klar, R::Weich),
            Self::Waldhuette => (C::Wald, A::Moos, S::Wald, I::Duo, T::Klar, R::Weich),
            Self::Lavendelfeld => (
                C::Aubergine,
                A::Pflaume,
                S::Huegel,
                I::Duo,
                T::Weich,
                R::Rund,
            ),
            Self::Kaminabend => (C::Espresso, A::Ocker, S::Huegel, I::Duo, T::Buch, R::Weich),
            Self::Nachtzug => (
                C::Mitternacht,
                A::Blau,
                S::Stadt,
                I::Line,
                T::Klar,
                R::Weich,
            ),
        };
        Appearance {
            scheme,
            accent,
            typeface,
            icons,
            corners,
            scene,
        }
    }

    /// The mood `look` is, if it is one of them unchanged.
    #[must_use]
    pub fn of(look: &Appearance) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|mood| mood.appearance() == *look)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_accent_is_saved_by_name_or_as_its_color_code() {
        let own = Accent::Custom(AccentColor::new(0x33, 0x66, 0xCC));
        for (accent, saved) in [(Accent::Petrol, r#""Petrol""#), (own, r##""#3366CC""##)] {
            assert_eq!(serde_json::to_string(&accent).unwrap(), saved);
            assert_eq!(serde_json::from_str::<Accent>(saved).unwrap(), accent);
        }
        assert!(serde_json::from_str::<Accent>(r#""Purple""#).is_err());
    }

    #[test]
    fn graphit_is_what_a_new_installation_looks_like() {
        assert_eq!(Mood::Graphit.appearance(), Appearance::default());
        assert_eq!(Mood::of(&Appearance::default()), Some(Mood::Graphit));
    }

    #[test]
    fn every_mood_is_recognized_and_a_change_leaves_it() {
        for mood in Mood::ALL {
            let look = mood.appearance();
            assert_eq!(Mood::of(&look), Some(mood));
            let changed = Appearance {
                scene: Scene::Off,
                ..look
            };
            assert_eq!(Mood::of(&changed), None, "{mood:?}");
        }
    }
}
