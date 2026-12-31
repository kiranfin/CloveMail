//! Only one Clove Mail works on a data folder: two would both fetch and send, and a mail
//! could go out twice.

use std::{
    fs::{self, File, TryLockError},
    io,
    path::Path,
};

/// Whether this is the one that works on the folder.
pub(crate) enum Start {
    /// It is. The folder is taken for as long as this is kept; `None` where no lock could be
    /// made, which does not keep the app from starting.
    First { _lock: Option<File> },
    /// Another one is running.
    Second,
}

/// Takes the folder of `database`. Windows gives it free again when the process ends, however
/// it ends.
pub(crate) fn claim(database: &Path) -> Start {
    match lock(database) {
        Ok(file) => Start::First { _lock: Some(file) },
        Err(TryLockError::WouldBlock) => Start::Second,
        Err(TryLockError::Error(error)) => {
            tracing::warn!(%error, "no lock on the data folder");
            Start::First { _lock: None }
        }
    }
}

fn lock(database: &Path) -> Result<File, TryLockError> {
    let file = database.with_file_name("running.lock");
    let made = || -> io::Result<File> {
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder)?;
        }
        // Not `append`: Windows locks no file that was opened only for that.
        File::options()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&file)
    };
    let file = made().map_err(TryLockError::Error)?;
    file.try_lock()?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_start_on_the_same_folder_is_told_and_a_later_one_is_first_again() {
        let folder = std::env::temp_dir().join(format!("clove-lock-{}", std::process::id()));
        let database = folder.join("mail.db");

        let first = claim(&database);
        assert!(matches!(first, Start::First { _lock: Some(_) }));
        assert!(matches!(claim(&database), Start::Second));
        drop(first);
        assert!(matches!(claim(&database), Start::First { _lock: Some(_) }));

        fs::remove_dir_all(&folder).unwrap();
    }
}
