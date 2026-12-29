//! The IMAP commands that change something on the server. Nothing is ever expunged but the
//! original of a mail that was just copied elsewhere.

use async_imap::imap_proto::{MailboxDatum, NameAttribute, Response};
use clove_core::mail::{ServerFolder, SpecialUse};

use crate::{ConnectError, Session};

fn special(attributes: &[NameAttribute<'_>]) -> Option<SpecialUse> {
    attributes.iter().find_map(|one| match one {
        NameAttribute::Trash => Some(SpecialUse::Trash),
        NameAttribute::Archive => Some(SpecialUse::Archive),
        NameAttribute::All => Some(SpecialUse::All),
        _ => None,
    })
}

/// A folder name as a command takes it. One with a line break would be a command of its own.
fn quoted(name: &str) -> Result<String, ConnectError> {
    if name.contains(['\r', '\n', '\0']) {
        return Err(ConnectError::Refused);
    }
    let escaped = name.replace('\\', "\\\\").replace('"', "\\\"");
    Ok(format!("\"{escaped}\""))
}

impl Session {
    /// Every folder of the account.
    pub(crate) async fn folders(&mut self) -> Result<Vec<ServerFolder>, ConnectError> {
        let mut folders = Vec::new();
        self.ask("LIST \"\" \"*\"", self.patience, |line| {
            if let Response::MailboxData(MailboxDatum::List(list)) = line {
                folders.push(ServerFolder {
                    name: list.name.to_string(),
                    delimiter: list.delimiter.as_ref().map(ToString::to_string),
                    special: special(&list.name_attributes),
                });
            }
        })
        .await?;
        Ok(folders)
    }

    /// Makes a folder.
    pub(crate) async fn create(&mut self, name: &str) -> Result<(), ConnectError> {
        let command = format!("CREATE {}", quoted(name)?);
        self.ask(&command, self.patience, |_| {}).await
    }

    /// Marks a mail of the open inbox as read or unread.
    pub(crate) async fn set_seen(&mut self, uid: u32, seen: bool) -> Result<(), ConnectError> {
        let sign = if seen { '+' } else { '-' };
        let command = format!("UID STORE {uid} {sign}FLAGS.SILENT (\\Seen)");
        self.ask(&command, self.patience, |_| {}).await
    }

    /// Moves a mail of the open inbox to `folder`. A server without `MOVE` gets a copy, and
    /// the original is marked as deleted and expunged where it can be done for it alone.
    pub(crate) async fn move_mail(&mut self, uid: u32, folder: &str) -> Result<(), ConnectError> {
        let abilities = self.abilities().await?;
        let folder = quoted(folder)?;
        if abilities.moves {
            let command = format!("UID MOVE {uid} {folder}");
            return self.ask(&command, self.patience, |_| {}).await;
        }
        let copy = format!("UID COPY {uid} {folder}");
        self.ask(&copy, self.patience, |_| {}).await?;
        let mark = format!("UID STORE {uid} +FLAGS.SILENT (\\Deleted)");
        self.ask(&mark, self.patience, |_| {}).await?;
        if abilities.uid_expunge {
            let expunge = format!("UID EXPUNGE {uid}");
            self.ask(&expunge, self.patience, |_| {}).await?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_name_cannot_end_its_command() {
        assert_eq!(quoted(r#"a "b" \c"#).unwrap(), r#""a \"b\" \\c""#);
        assert!(quoted("a\r\nx LOGOUT").is_err());
    }
}
