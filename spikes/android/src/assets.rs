//! The glyphs and fonts of the desktop app.

use std::borrow::Cow;

use gpui_kit::{App, AssetSource, Result, SharedString};

#[path = "../../../crates/clove-app/src/assets/glyphs.rs"]
mod glyphs;
#[path = "../../../crates/clove-app/src/assets/scene.rs"]
mod scene;

pub use glyphs::glyph_path;
pub use scene::scene_path;

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match glyphs::draw(path).or_else(|| scene::draw(path)) {
            Some(svg) => Ok(Some(Cow::Owned(svg.into_bytes()))),
            None => gpui_kit::assets::Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        gpui_kit::assets::Assets.list(path)
    }
}

macro_rules! font {
    ($name:literal) => {
        Cow::Borrowed(
            include_bytes!(concat!("../../../crates/clove-app/assets/fonts/", $name)).as_slice(),
        )
    };
}

pub fn load_fonts(cx: &App) {
    let fonts = vec![
        font!("Figtree-Regular.ttf"),
        font!("Figtree-Medium.ttf"),
        font!("Figtree-SemiBold.ttf"),
        font!("Geist-Regular.ttf"),
        font!("Geist-Medium.ttf"),
        font!("Geist-SemiBold.ttf"),
    ];
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        log::error!("bundled fonts could not be loaded: {error}");
    }
}
