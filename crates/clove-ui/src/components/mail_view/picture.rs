//! Pictures. Those the mail brought along, and those from the web once they were fetched.
//! Nothing is fetched here.

use std::sync::Arc;

use clove_core::{
    AccentColor,
    mail::{decoded_pixels, may_be_see_through},
    mail_html::{Picture, PictureSource},
};
use gpui_kit::{
    AnyElement, Image, ImageFormat, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, div, img,
    prelude::FluentBuilder as _, px,
};

use super::{
    Painter, link_hint, rgba,
    touch::{Enlarge, fitted},
};
use crate::{components::icon::hint, strings};

/// The largest file that is decoded, in bytes.
const LIMIT: usize = 8 * 1024 * 1024;
/// The most pixels of one picture, all frames of a moving one together. A camera photo fits,
/// a tiny file made to fill the memory does not.
const PIXELS: u64 = 24_000_000;
/// The most pixels of all pictures of one mail that are shown.
const MAIL_PIXELS: u64 = 64_000_000;

/// How many pixels of pictures one mail may still show.
pub(super) struct Room(u64);

impl Default for Room {
    fn default() -> Self {
        Self(MAIL_PIXELS)
    }
}

impl Room {
    /// Takes the room for a picture, or says that there is not enough left.
    fn take(&mut self, picture: &[u8]) -> bool {
        let needed = decoded_pixels(picture).unwrap_or(u64::MAX);
        let fits = needed <= self.0;
        if fits {
            self.0 -= needed;
        }
        fits
    }
}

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
    let small = bytes.len() <= LIMIT && decoded_pixels(bytes).is_some_and(|all| all <= PIXELS);
    small.then(|| Arc::new(Image::from_bytes(format, bytes.to_vec())))
}

/// What a placeholder says. Only what comes from the web is blocked, a missing part is just
/// missing.
fn placeholder_words(picture: &Picture, small: bool) -> SharedString {
    let blocked = matches!(picture.source, PictureSource::Remote(_));
    if small || !blocked && !picture.alt.is_empty() {
        picture.alt.clone().into()
    } else if picture.alt.is_empty() {
        strings::PICTURE_BLOCKED.get().into()
    } else {
        format!("{}: {}", strings::PICTURE_BLOCKED.get(), picture.alt).into()
    }
}

/// A small picture, such as an icon, has room for its own words at most.
fn is_small(picture: &Picture) -> bool {
    picture.width.is_some_and(|w| w < 100) || picture.height.is_some_and(|h| h < 24)
}

/// The size of the quiet box a small picture that is not there leaves.
pub(super) fn small_box(picture: &Picture) -> Option<(f32, f32)> {
    let side = |own: Option<u16>, other: Option<u16>| f32::from(own.or(other).unwrap_or(16));
    is_small(picture).then(|| {
        (
            side(picture.width, picture.height).min(99.),
            side(picture.height, picture.width).min(99.),
        )
    })
}

/// What a screen reader says for a picture: its description, or the words that stand for it.
fn told_of(picture: &Picture, drawn: bool) -> Option<SharedString> {
    let words = if drawn {
        picture.alt.clone().into()
    } else {
        placeholder_words(picture, is_small(picture))
    };
    (!words.is_empty()).then_some(words)
}

impl Painter {
    pub(super) fn picture(&mut self, picture: &Picture) -> AnyElement {
        // Where nothing can be followed, no picture is shown either.
        let source = (!self.inert).then_some(&picture.source);
        let image = source.and_then(|source| match source {
            PictureSource::Attached(key) | PictureSource::Remote(key) => {
                self.attached.get(key).cloned()
            }
            PictureSource::Inline(bytes) => picture_of(bytes),
        });
        let image = image.filter(|image| self.room.take(&image.bytes));
        let drawn = image.is_some();
        let see_through = self.shade.is_some()
            && image
                .as_ref()
                .is_some_and(|image| may_be_see_through(&image.bytes));
        let quiet = !drawn && small_box(picture).is_some();
        // Two taps enlarge a picture that a finger reads.
        let enlarge = self.touch.as_ref().zip(image.as_ref());
        let enlarge = enlarge.map(|(touch, image)| (touch.enlarge.clone(), image.clone()));
        let shown = match image {
            Some(image) => {
                let room = self.touch.as_ref().map_or(f32::MAX, |_| self.across);
                let (wide, high) = fitted(picture.width, picture.height, room);
                let mut shown = img(image).max_w_full();
                if let Some(wide) = wide {
                    shown = shown.w(px(wide));
                }
                if let Some(high) = high {
                    shown = shown.h(px(high));
                }
                shown.into_any_element()
            }
            None => self.placeholder(picture),
        };
        // A black logo would be lost on a dark ground.
        let shown = match &see_through {
            true => div()
                .bg(rgba(AccentColor::WHITE))
                .rounded(px(self.radius))
                .child(shown)
                .into_any_element(),
            false => shown,
        };
        let told = told_of(picture, drawn);
        match picture.link.clone().filter(|_| !self.inert) {
            Some(link) => self.linked(shown, link, told),
            None => self.unlinked(shown, told, quiet, enlarge),
        }
    }

    /// A picture that leads somewhere.
    fn linked(
        &mut self,
        shown: AnyElement,
        link: String,
        told: Option<SharedString>,
    ) -> AnyElement {
        let follow = self.follow.clone();
        div()
            .id(("mail-picture", self.id()))
            .role(Role::Link)
            .aria_label(told.unwrap_or_else(|| strings::PICTURE.get().into()))
            .aria_description(link_hint(&link))
            .flex()
            .justify_center()
            .cursor_pointer()
            .tooltip(hint(link_hint(&link)))
            .on_click(move |_, window, cx| follow(&link, window, cx))
            .child(shown)
            .into_any_element()
    }

    /// A picture that only shows itself, which `enlarge` does larger on two taps.
    fn unlinked(
        &mut self,
        shown: AnyElement,
        told: Option<SharedString>,
        quiet: bool,
        enlarge: Option<(Enlarge, Arc<Image>)>,
    ) -> AnyElement {
        let frame = div().flex().justify_center().child(shown);
        if let Some((enlarge, image)) = enlarge {
            return frame
                .id(("mail-picture", self.id()))
                .role(Role::Image)
                .aria_label(told.unwrap_or_else(|| strings::PICTURE.get().into()))
                .on_click(move |event, window, cx| {
                    if event.click_count() == 2 {
                        enlarge(image.clone(), window, cx);
                    }
                })
                .into_any_element();
        }
        // A picture without words says nothing, so it is left out.
        match told {
            Some(words) => frame
                .id(("mail-picture", self.id()))
                .role(Role::Image)
                .aria_label(words.clone())
                .when(quiet, |this| this.tooltip(hint(words)))
                .into_any_element(),
            None => frame.into_any_element(),
        }
    }

    /// The words of a picture that is not there, in a box of about its size.
    fn placeholder(&self, picture: &Picture) -> AnyElement {
        if let Some((wide, high)) = small_box(picture) {
            return div()
                .w(px(wide))
                .h(px(high))
                .flex_shrink_0()
                .border_1()
                .border_color(self.paper.line)
                .rounded(px(self.radius.min(4.)))
                .bg(self.paper.bg)
                .into_any_element();
        }
        let words = placeholder_words(picture, false);
        let wide = f32::from(picture.width.unwrap_or(240).min(600));
        let high = f32::from(picture.height.unwrap_or(40).clamp(24, 240));
        div()
            .w(px(wide))
            .max_w_full()
            .min_h(px(high))
            .flex()
            .items_center()
            .justify_center()
            .p(px(4.))
            .border_1()
            .border_color(self.paper.line)
            .rounded(px(self.radius))
            .text_size(px(11. * self.zoom))
            .text_color(self.paper.muted)
            .bg(self.paper.bg)
            .text_center()
            .child(div().w_full().child(words))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(wide: u32, high: u32) -> Vec<u8> {
        let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        bytes.extend(wide.to_be_bytes());
        bytes.extend(high.to_be_bytes());
        bytes
    }

    #[test]
    fn a_tiny_file_of_a_huge_picture_is_not_decoded() {
        assert!(picture_of(&png(4000, 3000)).is_some());
        assert!(picture_of(&png(100_000, 100_000)).is_none());
        assert!(picture_of(b"\x89PNG").is_none());
    }

    #[test]
    fn all_pictures_of_a_mail_share_one_room() {
        let mut room = Room::default();
        let photo = png(6000, 4000);

        assert!(room.take(&photo) && room.take(&photo));
        assert!(!room.take(&photo));
        assert!(room.take(&png(100, 100)), "a small one still fits");
    }
}
