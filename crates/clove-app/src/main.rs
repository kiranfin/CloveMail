//! Entry point of the Clove Mail app.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    clove_app::app::run();
}
