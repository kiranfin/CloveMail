//! Clove Mail, a calm mail client for Windows.

pub mod accounts;
pub mod app;
pub mod assets;
mod autoloading;
mod clock;
pub mod comfort;
pub mod components;
pub mod data;
mod glancing;
mod instance;
mod notifications;
mod removal;
pub mod services;
mod shortcuts;
pub mod strings;
mod text_size;
pub mod theme;
mod updates;
pub mod views;
mod window_place;

pub use removal::remove_data;
