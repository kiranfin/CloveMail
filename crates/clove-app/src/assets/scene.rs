//! The pictures of the start page: layers of simple shapes, mixed from the accent and the
//! panel behind them, so that every scheme gets its own.

use std::fmt::Write as _;

use clove_core::{AccentColor, Scene};

use crate::theme::{Palette, opaque};

/// How a layer is colored.
#[derive(Clone, Copy)]
enum Fill {
    /// So much of the accent in the panel.
    Accent(f32),
    /// The light of a window.
    Glow,
    /// The light of the moon, of which there is only one: not mirrored.
    Moon,
}

/// The landscape as it is, mirrored to its left and mirrored to its right.
const MIRRORED: [&str; 3] = [
    "",
    r#" transform="scale(-1 1)""#,
    r#" transform="translate(2400 0) scale(-1 1)""#,
];

/// The share of the glow color in the panel.
const GLOW: f32 = 0.78;

const fn name(scene: Scene) -> Option<&'static str> {
    match scene {
        Scene::Off => None,
        Scene::See => Some("see"),
        Scene::Wald => Some("wald"),
        Scene::Huegel => Some("huegel"),
        Scene::Stadt => Some("stadt"),
    }
}

/// Where `scene` in these colors is found among the assets; nothing for no picture.
#[must_use]
pub fn scene_path(scene: Scene, colors: &Palette) -> Option<String> {
    let hex = |color| opaque(color).text().trim_start_matches('#').to_owned();
    let name = name(scene)?;
    let (accent, panel, glow) = (hex(colors.primary), hex(colors.panel), hex(colors.glow));
    Some(format!("scene/{name}/{accent}-{panel}-{glow}.svg"))
}

/// The drawing behind a path of [`scene_path`].
pub(super) fn draw(path: &str) -> Option<String> {
    let (scene, file) = path.strip_prefix("scene/")?.split_once('/')?;
    let scene = [Scene::See, Scene::Wald, Scene::Huegel, Scene::Stadt]
        .into_iter()
        .find(|&known| name(known) == Some(scene))?;
    let mut colors = file.strip_suffix(".svg")?.split('-');
    let mut color = || AccentColor::parse(&format!("#{}", colors.next()?));
    let (accent, panel, glow) = (color()?, color()?, color()?);

    // Three times as wide as the landscape, which is mirrored at both sides, so that a wide
    // window never has to scale the picture up.
    let mut svg = String::from(concat!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="3600" height="170" "#,
        r#"viewBox="-1200 50 3600 170">"#,
    ));
    for (shape, fill) in layers(scene) {
        let color = match fill {
            Fill::Accent(share) => mix(accent, panel, share),
            Fill::Glow | Fill::Moon => mix(glow, panel, GLOW),
        };
        let once = matches!(fill, Fill::Moon);
        let mirrors: &[&str] = if once { &[""] } else { &MIRRORED };
        for mirror in mirrors {
            // Writing into a string cannot fail.
            let _ = write!(
                svg,
                r#"<path d="{shape}" fill="{}"{mirror}/>"#,
                color.text()
            );
        }
    }
    svg.push_str("</svg>");
    Some(svg)
}

/// `share` of `top` in `below`.
fn mix(top: AccentColor, below: AccentColor, share: f32) -> AccentColor {
    let channel = |top: u8, below: u8| {
        let value = f32::from(top) * share + f32::from(below) * (1. - share);
        // A mix of two bytes is a byte.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let byte = value.round() as u8;
        byte
    };
    AccentColor::new(
        channel(top.red, below.red),
        channel(top.green, below.green),
        channel(top.blue, below.blue),
    )
}

fn disc(x: u32, y: u32, r: u32) -> String {
    let (left, across) = (x - r, 2 * r);
    format!("M{left} {y}a{r} {r} 0 1 0 {across} 0a{r} {r} 0 1 0 -{across} 0z")
}

fn block(x: u32, y: u32, width: u32, height: u32) -> String {
    format!("M{x} {y}h{width}v{height}h-{width}z")
}

/// A pine of height `h` that stands at `x`, `y`.
fn tree(x: u32, y: u32, h: u32) -> String {
    let size = f64::from(h);
    let (wide, step, half, inner) = (size * 0.17, size * 0.07, size * 0.5, size * 0.15);
    let top = y.saturating_sub(h);
    format!(
        "M{x} {top}l{wide:.1} {half:.1}h-{step:.1}l{inner:.1} {half:.1}h-{half:.1}\
         l{inner:.1} -{half:.1}h-{step:.1}z"
    )
}

/// A row of pines, a little uneven.
fn trees() -> String {
    (0..30)
        .map(|i| {
            tree(
                9 + i * 40 + (i * 13) % 23,
                196 + (i * 7) % 12,
                62 + (i * 13) % 34,
            )
        })
        .collect()
}

/// A row of `count` houses of at least `height`.
fn town(count: u32, height: u32, unevenness: u32) -> String {
    (0..count)
        .map(|i| {
            let tall = height + (i * unevenness) % 74;
            let width = 1200_u32.div_ceil(count) - (i % 3) * 5;
            block(i * 1200 / count, 270 - tall, width, tall)
        })
        .collect()
}

/// The lit windows of the town; every third one is dark.
fn lights() -> String {
    (0..46)
        .filter(|i| i % 3 != 0)
        .map(|i| block(14 + i * 26, 196 + (i * 17) % 52, 6, 8))
        .collect()
}

fn layers(scene: Scene) -> Vec<(String, Fill)> {
    use Fill::{Accent, Glow, Moon};
    let text = str::to_owned;
    match scene {
        Scene::Off => Vec::new(),
        Scene::See => vec![
            (disc(850, 104, 40), Moon),
            (
                text(
                    "M0 146L110 118 220 142 380 122 540 146 680 126 800 146 970 84 1090 138 \
                     1200 104V270H0z",
                ),
                Accent(0.25),
            ),
            (text("M0 158H1200V270H0z"), Accent(0.36)),
            (
                block(812, 170, 76, 4) + &block(826, 182, 48, 4) + &block(838, 194, 24, 4),
                Moon,
            ),
            (
                text("M0 208C180 186 380 226 620 214S1000 190 1200 206V270H0z"),
                Accent(0.58),
            ),
        ],
        Scene::Wald => vec![
            (disc(820, 92, 36), Moon),
            (
                text("M0 142C200 124 420 146 640 126S1040 82 1200 120V270H0z"),
                Accent(0.22),
            ),
            (trees(), Accent(0.35)),
            (block(0, 194, 1200, 76), Accent(0.35)),
            (text("M0 228C300 208 700 236 1200 220V270H0z"), Accent(0.54)),
        ],
        Scene::Huegel => vec![
            (disc(790, 96, 38), Moon),
            (
                text("M0 150C160 122 330 126 520 146S900 74 1200 128V270H0z"),
                Accent(0.22),
            ),
            (
                text("M0 184C260 120 440 190 700 170S1040 120 1200 160V270H0z"),
                Accent(0.33),
            ),
            (
                text("M846 176v-26l24-18 24 18v26z") + &block(882, 128, 7, 16),
                Accent(0.74),
            ),
            (block(864, 155, 12, 13), Glow),
            (
                text("M0 226C220 170 520 220 760 186S1080 168 1200 200V270H0z"),
                Accent(0.48),
            ),
        ],
        Scene::Stadt => vec![
            (text("M832 58a36 36 0 1 0 34 52a30 30 0 0 1-34-52z"), Moon),
            (town(26, 80, 31), Accent(0.26)),
            (town(17, 58, 43), Accent(0.44)),
            (lights(), Glow),
        ],
    }
}

#[cfg(test)]
mod tests {
    use clove_core::{Accent, ColorScheme};

    use super::*;

    fn colors() -> Palette {
        Palette::load(ColorScheme::Graphit, Accent::Blau)
    }

    #[test]
    fn every_scene_is_drawn_in_its_colors() {
        for scene in [Scene::See, Scene::Wald, Scene::Huegel, Scene::Stadt] {
            let path = scene_path(scene, &colors()).unwrap();

            let svg = draw(&path).unwrap();

            assert!(svg.contains("<path"), "{scene:?}");
            assert!(svg.contains("fill="), "{scene:?}");
        }
    }

    #[test]
    fn a_picture_is_mirrored_at_both_sides_and_has_one_moon() {
        let path = scene_path(Scene::Wald, &colors()).unwrap();

        let svg = draw(&path).unwrap();

        assert!(svg.contains(r#"width="3600" height="170""#));
        assert_eq!(svg.matches(&disc(820, 92, 36)).count(), 1);
        assert_eq!(svg.matches(&block(0, 194, 1200, 76)).count(), 3);
    }

    #[test]
    fn no_picture_has_no_path() {
        assert_eq!(scene_path(Scene::Off, &colors()), None);
    }

    #[test]
    fn a_mix_lies_between_its_colors() {
        let half = mix(AccentColor::WHITE, AccentColor::BLACK, 0.5);
        assert_eq!(half, AccentColor::new(128, 128, 128));
    }
}
