//! Takes away what Clove Mail keeps on this PC, for the uninstaller: only the app knows which
//! entries of the Credential Manager are its own, so it has to do this while it is still there.

use std::{fs, io, path::Path};

use clove_store::MailStore;
use clove_sync::Vault;

use crate::{
    data::{data_folder, database_file, password_service},
    instance::{self, Start},
};

/// Why something of Clove Mail is still there.
#[derive(Debug, thiserror::Error)]
pub enum RemovalError {
    /// A running Clove Mail would write everything anew.
    #[error("Clove Mail is running")]
    Running,
    /// The folders were named by a variable and may hold other things.
    #[error("the data folder was chosen by hand")]
    OwnFolder,
    /// The addresses could not be read or a password not removed.
    #[error("passwords are left in the Credential Manager")]
    Secrets,
    /// A file could not be removed.
    #[error("files are left: {0}")]
    Files(#[from] io::Error),
}

/// Removes the passwords, mails, settings and logs of the installed Clove Mail. Nothing on any
/// server changes.
///
/// # Errors
///
/// Says what is left. Without its passwords the files are removed all the same.
pub fn remove_data() -> Result<(), RemovalError> {
    if std::env::var_os("CLOVE_DATA_DIR").is_some() {
        return Err(RemovalError::OwnFolder);
    }
    let vault = Vault::named(password_service());
    remove(&data_folder(), &database_file(), &vault)
}

fn remove(data: &Path, database: &Path, vault: &Vault) -> Result<(), RemovalError> {
    let secrets = {
        // Held until the passwords are gone, so that no Clove Mail starts meanwhile.
        let _lock = match instance::claim(database) {
            Start::First { _lock: lock } => lock,
            Start::Second => return Err(RemovalError::Running),
        };
        remove_secrets(database, vault)
    };
    for folder in [database.parent(), Some(data)].into_iter().flatten() {
        match fs::remove_dir_all(folder) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error.into()),
            _ => {}
        }
    }
    secrets
}

fn remove_secrets(database: &Path, vault: &Vault) -> Result<(), RemovalError> {
    if !database.exists() {
        return Ok(());
    }
    let accounts = MailStore::open(database).and_then(|store| store.accounts());
    let accounts = accounts.map_err(|_| RemovalError::Secrets)?;
    let mut left = false;
    // Every one is tried, also after one that stays.
    for account in accounts {
        left |= vault.delete(&account.settings).is_err();
        left |= vault.delete_token(&account.settings).is_err();
    }
    if left {
        return Err(RemovalError::Secrets);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
