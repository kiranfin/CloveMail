//! Entry point of the Clove Mail app.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

fn main() -> ExitCode {
    // The uninstaller asks for this, see `installer/clove-mail.iss`.
    if std::env::args_os().any(|argument| argument == "--remove-data") {
        return match clove_app::remove_data() {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        };
    }
    clove_app::app::run();
    ExitCode::SUCCESS
}
