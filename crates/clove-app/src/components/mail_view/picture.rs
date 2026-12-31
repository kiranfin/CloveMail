//! Pictures. Only those the mail brought along are shown, nothing is ever fetched.

use std::sync::Arc;

use clove_core::mail_html::{Picture, PictureSource};
use gpui_kit::{
    AnyElement, Image, ImageFormat, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, div, img, px,
};

use super::Painter;
use crate::{components::icon::hint, strings};

/// The largest picture that is decoded, so that a mail cannot fill the memory.
const LIMIT: usize = 8 * 1024 * 1024;

/// A picture of a kind that can be shown, told by its first bytes.
#[must_use]
pub fn picture_of(bytes: &[u8]) -> Option<Arc<Image>> {
    let format = match bytes {
        [0x89, b'P', b'N', b'G', ..] => ImageFormat::Png,
        [0xff, 0xd8, 0xff, ..] => ImageFormat::Jpeg,
        [b'G', b'I', b'F', b'8', ..] => ImageFormat::Gif,
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => ImageFormat::Webp,
        _ => return None,
    };
    (bytes.len() <= LIMIT).then(|| Arc::new(Image::from_bytes(format, bytes.to_vec())))
}

impl Painter {
    pub(super) fn picture(&mut self, picture: &Picture) -> AnyElement {
        // Where nothing can be followed, no picture is shown either.
        let source = (!self.inert).then_some(&picture.source);
        let image = source.and_then(|source| match source {
            PictureSource::Attached(id) => self.attached.get(id).cloned(),
            PictureSource::Inline(bytes) => picture_of(bytes),
            PictureSource::Remote(_) => None,
        });
        let shown = match image {
            Some(image) => {
                let mut shown = img(image).max_w_full();
                if let Some(wide) = picture.width {
                    shown = shown.w(px(f32::from(wide)));
                }
                if let Some(high) = picture.height {
                    shown = shown.h(px(f32::from(high)));
                }
                shown.into_any_element()
            }
            None => self.placeholder(picture),
        };
        let Some(link) = picture.link.clone().filter(|_| !self.inert) else {
            return div()
                .flex()
                .justify_center()
                .child(shown)
                .into_any_element();
        };
        div()
            .id(("mail-picture", self.id()))
            .flex()
            .justify_center()
            .cursor_pointer()
            .tooltip(hint(link.clone().into()))
            .on_click(move |_, _, cx| cx.open_url(&link))
            .child(shown)
            .into_any_element()
    }

    /// The words of a picture that is not there, in a box of about its size.
    fn placeholder(&self, picture: &Picture) -> AnyElement {
        // A small picture, such as an icon, has room for its own words at most.
        let small =
            picture.width.is_some_and(|w| w < 100) || picture.height.is_some_and(|h| h < 24);
        // Only what comes from the web is blocked, a missing part is just missing.
        let blocked = matches!(picture.source, PictureSource::Remote(_));
        let words: SharedString = if small || !blocked && !picture.alt.is_empty() {
            picture.alt.clone().into()
        } else if picture.alt.is_empty() {
            strings::PICTURE_BLOCKED.get().into()
        } else {
            format!("{}: {}", strings::PICTURE_BLOCKED.get(), picture.alt).into()
        };
        let wide = f32::from(picture.width.unwrap_or(240).min(600));
        let high = f32::from(picture.height.unwrap_or(40).clamp(24, 240));
        let sized = if small {
            div().max_w_full()
        } else {
            div().w(px(wide)).max_w_full()
        };
        sized
            .min_h(px(high))
            .flex()
            .items_center()
            .justify_center()
            .p(px(4.))
            .border_1()
            .border_color(self.paper.line)
            .rounded(px(self.radius))
            .text_size(px(11.))
            .text_color(self.paper.muted)
            .bg(self.paper.bg)
            .text_center()
            .child(div().w_full().child(words))
            .into_any_element()
    }
}
