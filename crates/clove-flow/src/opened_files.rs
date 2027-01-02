//! The files of mails that are written out to be shown by another program. They lie beside
//! the database in readable form, so they are removed at the next start.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use clove_core::{
    mail::{InlinePicture, MessageKey},
    mail_html,
};

/// Where the cleaned originals are.
fn originals(database: &Path) -> PathBuf {
    database.with_file_name("originals")
}

/// Where an opened file of a mail is put.
#[must_use]
pub fn opened_folder(database: &Path) -> PathBuf {
    database.with_file_name("opened")
}

/// Removes the files of the run before.
pub fn forget_opened(database: &Path) {
    for folder in [originals(database), opened_folder(database)] {
        if let Err(error) = fs::remove_dir_all(folder)
            && error.kind() != io::ErrorKind::NotFound
        {
            tracing::warn!(kind = ?error.kind(), "files of mails stay");
        }
    }
}

/// Writes the cleaned original of one mail and returns where it is.
///
/// # Errors
///
/// If it cannot be written.
pub fn write_original(
    database: &Path,
    key: MessageKey,
    html: &str,
    pictures: &[InlinePicture],
) -> io::Result<PathBuf> {
    let folder = originals(database);
    fs::create_dir_all(&folder)?;
    let file = folder.join(format!("mail-{}.html", key.0));
    fs::write(&file, mail_html::original(html, pictures))?;
    Ok(file)
}
