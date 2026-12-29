//! Fonts, glyphs, pictures and the app icon, built into the program.

mod glyphs;
mod scene;

use std::borrow::Cow;

use gpui_kit::{App, AssetSource, Result, SharedString};

pub use glyphs::{GLYPHS, glyph_path};
pub use scene::scene_path;

macro_rules! embedded {
    ($folder:literal, $($name:literal),+) => {
        &[$((
            concat!($folder, "/", $name),
            include_bytes!(concat!("../assets/", $folder, "/", $name)).as_slice(),
        )),+]
    };
}

const IMAGES: &[(&str, &[u8])] = embedded!("images", "color-wheel.png");
const APP_ICON: &[(&str, &[u8])] = embedded!("app-icon", "clove-mail-small.svg");

const FONTS: &[(&str, &[u8])] = embedded!(
    "fonts",
    "Figtree-Medium.ttf",
    "Figtree-Regular.ttf",
    "Figtree-SemiBold.ttf",
    "Geist-Medium.ttf",
    "Geist-Regular.ttf",
    "Geist-SemiBold.ttf"
);

/// The app's own drawings and images, then whatever the UI kit ships.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let drawn = glyphs::draw(path).or_else(|| scene::draw(path));
        if let Some(svg) = drawn {
            return Ok(Some(Cow::Owned(svg.into_bytes())));
        }
        let mut own = IMAGES.iter().chain(APP_ICON);
        match own.find(|(name, _)| *name == path) {
            Some((_, bytes)) => Ok(Some(Cow::Borrowed(bytes))),
            None => gpui_kit::assets::Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        gpui_kit::assets::Assets.list(path)
    }
}

/// Registers the bundled fonts. Without them Windows substitutes its own.
pub(crate) fn load_fonts(cx: &App) {
    let fonts = FONTS.iter().map(|(_, bytes)| Cow::Borrowed(*bytes));
    if let Err(error) = cx.text_system().add_fonts(fonts.collect()) {
        tracing::error!(%error, "bundled fonts could not be loaded");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ICO: &[u8] = include_bytes!("../assets/app-icon/clove-mail.ico");

    #[test]
    fn the_app_icon_has_every_size_windows_asks_for() {
        let count = usize::from(u16::from_le_bytes([ICO[4], ICO[5]]));
        // After the header one entry of 16 bytes per picture, its first byte the width.
        let sizes: Vec<u16> = ICO[6..]
            .chunks(16)
            .take(count)
            .map(|entry| match entry[0] {
                0 => 256,
                width => u16::from(width),
            })
            .collect();

        assert_eq!(sizes, [16, 20, 24, 32, 40, 48, 64, 256]);
    }

    #[test]
    fn the_images_and_the_logo_are_built_in() {
        for name in ["images/color-wheel.png", "app-icon/clove-mail-small.svg"] {
            let found = Assets.load(name);

            assert!(found.is_ok_and(|found| found.is_some()), "{name}");
        }
    }
}
