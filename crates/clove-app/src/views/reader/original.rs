//! "Open the original in the browser": the cleaned HTML of a mail in a file of the data
//! folder, which is emptied at the next start.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use clove_core::{
    mail::{InlinePicture, MessageKey},
    mail_html,
};

/// Where the files are, beside the database.
fn folder(database: &Path) -> PathBuf {
    database.with_file_name("originals")
}

/// Where an opened file of a mail is put, beside the database.
pub(super) fn opened_folder(database: &Path) -> PathBuf {
    database.with_file_name("opened")
}

/// Removes the files of the run before, which hold mails and their files in readable form.
pub(crate) fn forget_opened(database: &Path) {
    for folder in [folder(database), opened_folder(database)] {
        if let Err(error) = fs::remove_dir_all(folder)
            && error.kind() != io::ErrorKind::NotFound
        {
            tracing::warn!(kind = ?error.kind(), "files of mails stay");
        }
    }
}

/// Writes the file of one mail and returns where it is.
pub(super) fn write_original(
    database: &Path,
    key: MessageKey,
    html: &str,
    pictures: &[InlinePicture],
) -> io::Result<PathBuf> {
    let folder = folder(database);
    fs::create_dir_all(&folder)?;
    let file = folder.join(format!("mail-{}.html", key.0));
    fs::write(&file, mail_html::original(html, pictures))?;
    Ok(file)
}
