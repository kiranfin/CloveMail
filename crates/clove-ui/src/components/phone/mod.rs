//! The parts that only the phone has, drawn at a frame of 360 by 780. Texts are measured in
//! rem, so that the size set in Android enlarges them.

mod buttons;
mod chip_strip;
mod day_heading;
mod dock;
mod field;
mod find_bar;
mod folder_tiles;
mod gestures;
mod mail_row;
mod pull_to_fetch;
mod search_bar;
mod sheet;
mod side_page;
mod swipe_row;
mod toast;

pub use buttons::{Tap, pill, round_button, wide_button};
pub use chip_strip::{Chip, chip_strip};
pub use day_heading::day_heading;
pub use dock::{DOCK_HEIGHT, DockSwitch, dock, dock_area};
pub use field::asked_field;
pub use find_bar::{FindTaps, find_bar};
pub use folder_tiles::{FolderTile, folder_tiles};
pub use gestures::on_long_press;
pub use mail_row::{PhoneMail, PhoneMailRow};
pub use pull_to_fetch::{PullToFetch, fetching_line};
pub use search_bar::search_bar;
pub use sheet::{sheet, sheet_entry, sheet_line};
pub use side_page::{SIDE_WIDTH, side_page};
pub use swipe_row::{SwipeRow, SwipeSide};
pub use toast::undo_toast;

use gpui_kit::{Rems, rems};

/// A size of text that follows the size set in Android.
#[must_use]
pub fn sp(size: f32) -> Rems {
    rems(size / 16.)
}
