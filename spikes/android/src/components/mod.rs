//! The real component files of the desktop app, compiled here without changes.

#[path = "../../../../crates/clove-app/src/components/avatar.rs"]
mod avatar;
#[path = "../../../../crates/clove-app/src/components/drag_chip.rs"]
mod drag_chip;
#[path = "../../../../crates/clove-app/src/components/icon.rs"]
mod icon;
#[path = "../../../../crates/clove-app/src/components/mail_row.rs"]
mod mail_row;
#[path = "../../../../crates/clove-app/src/components/marked.rs"]
mod marked;
#[path = "../../../../crates/clove-app/src/components/said.rs"]
mod said;
#[path = "../../../../crates/clove-app/src/components/shown.rs"]
mod shown;
#[path = "../../../../crates/clove-app/src/components/spoken.rs"]
mod spoken;
#[path = "../../../../crates/clove-app/src/components/surfaces.rs"]
mod surfaces;
#[path = "../../../../crates/clove-app/src/components/text_field.rs"]
mod text_field;
#[path = "../../../../crates/clove-app/src/components/text_menu.rs"]
mod text_menu;
#[path = "../../../../crates/clove-app/src/components/tick_box.rs"]
mod tick_box;

pub use drag_chip::DragChip;
pub use icon::icon;
pub(crate) use icon::set_icon_style;
pub use mail_row::{MailLines, MailRow};
pub use marked::Finding;
pub use surfaces::floating;
pub use text_field::{FieldEvent, FieldState, TextField, field_state};
