//! What a mail does under a finger: it fits a narrow page, and links, pictures and
//! paragraphs answer to taps and rests.

use std::{rc::Rc, sync::Arc};

use gpui_kit::{App, Image, SharedString, Window};

/// Follows a link of the mail.
pub type Follow = Rc<dyn Fn(&str, &mut Window, &mut App)>;
/// Takes the words of a paragraph.
pub type Hold = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
/// Takes a picture.
pub type Enlarge = Rc<dyn Fn(Arc<Image>, &mut Window, &mut App)>;

/// How a mail is read on a phone.
#[derive(Clone)]
pub struct Touch {
    /// The room from left to right that the mail has, in pixels. Nothing is drawn wider,
    /// except a table of data, which moves sideways in a box of its own.
    pub width: f32,
    /// What every size of text is multiplied by, on top of the setting of the app.
    pub larger: f32,
    /// Called for a tap on a link, which is not opened by the mail itself.
    pub follow: Follow,
    /// Called for a finger that rests on a paragraph, with its words.
    pub hold: Hold,
    /// Called for two taps on a picture.
    pub enlarge: Enlarge,
}

/// A size no wider than `room`, with its height shrunk alike.
pub(super) fn fitted(
    wide: Option<u16>,
    high: Option<u16>,
    room: f32,
) -> (Option<f32>, Option<f32>) {
    let (wide, high) = (wide.map(f32::from), high.map(f32::from));
    match wide {
        Some(wide) if wide > room => (Some(room), high.map(|high| high * room / wide)),
        _ => (wide, high),
    }
}

#[cfg(test)]
mod tests {
    use super::fitted;

    #[test]
    fn a_wide_picture_shrinks_in_both_directions() {
        assert_eq!(fitted(Some(600), Some(300), 300.), (Some(300.), Some(150.)));
        assert_eq!(fitted(Some(100), Some(50), 300.), (Some(100.), Some(50.)));
        assert_eq!(fitted(None, Some(50), 300.), (None, Some(50.)));
    }
}
