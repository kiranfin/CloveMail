//! Clove Mail, a calm mail client for Windows.

pub mod app;
pub mod comfort;
pub mod data;
mod instance;
mod notifications;
mod removal;
pub mod services;
mod shortcuts;
mod updates;
pub mod views;
mod window_place;

pub use clove_flow::accounts;
pub use clove_ui::{assets, components, strings, theme};
pub(crate) use clove_ui::{autoloading, clock, glancing, text_size};
pub use removal::remove_data;
