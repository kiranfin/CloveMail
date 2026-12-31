//! The IMAP commands for folders and for changing something on the server. Nothing is ever
//! expunged but the original of a mail that was just copied elsewhere, the copy of a draft
//! that was replaced or sent, what a trash holds when it is emptied, and a mail in the trash
//! whose deadline from a rule has passed.

use std::time::Duration;

use async_imap::{
    error::Error as ImapError,
    imap_proto::{
        MailboxDatum, NameAttribute, Response, ResponseCode, StatusAttribute, rfc4315::UidSetMember,
    },
};
use clove_core::mail::{ServerFolder, SpecialUse};
use clove_store::FolderStatus;

use tokio::time;

use crate::{ConnectError, Session, connect::says_full};

/// How long the upload of one mail may take.
const UPLOAD: Duration = Duration::from_mins(5);

fn special(attributes: &[NameAttribute<'_>]) -> Option<SpecialUse> {
    attributes.iter().find_map(|one| match one {
        NameAttribute::Trash => Some(SpecialUse::Trash),
        NameAttribute::Archive => Some(SpecialUse::Archive),
        NameAttribute::All => Some(SpecialUse::All),
        NameAttribute::Sent => Some(SpecialUse::Sent),
        NameAttribute::Drafts => Some(SpecialUse::Drafts),
        NameAttribute::Junk => Some(SpecialUse::Junk),
        NameAttribute::Flagged => Some(SpecialUse::View),
        NameAttribute::Extension(name) if name.eq_ignore_ascii_case("\\Important") => {
            Some(SpecialUse::View)
        }
        _ => None,
    })
}

fn folder_status(said: &[StatusAttribute]) -> FolderStatus {
    let mut status = FolderStatus {
        total: 0,
        unread: 0,
        uidnext: 0,
        uidvalidity: 0,
        modseq: 0,
    };
    for one in said {
        match *one {
            StatusAttribute::Messages(total) => status.total = total,
            StatusAttribute::Unseen(unread) => status.unread = unread,
            StatusAttribute::UidNext(uidnext) => status.uidnext = uidnext,
            StatusAttribute::UidValidity(mark) => status.uidvalidity = mark,
            StatusAttribute::HighestModSeq(modseq) => status.modseq = modseq,
            _ => {}
        }
    }
    status
}

/// The new number a `COPYUID` names for a single copied mail.
fn copied_to(line: &Response<'_>) -> Option<u32> {
    let code = match line {
        Response::Data { outcome, .. } | Response::Done { outcome, .. } => outcome.code.as_ref()?,
        _ => return None,
    };
    let ResponseCode::CopyUid(_, _, there) = code else {
        return None;
    };
    match there.first()? {
        UidSetMember::Uid(uid) => Some(*uid),
        UidSetMember::UidRange(range) => Some(*range.start()),
    }
}

/// A name or id as a command takes it. One with a line break would be a command of its own.
pub(crate) fn quoted(name: &str) -> Result<String, ConnectError> {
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
                    selectable: !list.name_attributes.contains(&NameAttribute::NoSelect),
                });
            }
        })
        .await?;
        Ok(folders)
    }

    /// What a folder holds, without opening it.
    pub(crate) async fn status(&mut self, name: &str) -> Result<FolderStatus, ConnectError> {
        let numbered = self.abilities().await?.condstore;
        let changes = if numbered { " HIGHESTMODSEQ" } else { "" };
        let command = format!(
            "STATUS {} (MESSAGES UIDNEXT UIDVALIDITY UNSEEN{changes})",
            quoted(name)?
        );
        let mut found = None;
        self.ask(&command, self.patience, |line| {
            if let Response::MailboxData(MailboxDatum::Status { status, .. }) = line {
                found = Some(folder_status(status));
            }
        })
        .await?;
        found.ok_or(ConnectError::Refused)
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

    /// Marks a mail of the open folder with a star.
    pub(crate) async fn star(&mut self, uid: u32) -> Result<(), ConnectError> {
        let command = format!("UID STORE {uid} +FLAGS.SILENT (\\Flagged)");
        self.ask(&command, self.patience, |_| {}).await
    }

    /// Moves a mail of the open folder to `folder` and returns its number there, if the
    /// server says it. A server without `MOVE` gets a copy, and only once that is confirmed
    /// the original is marked as deleted and expunged where it can be done for it alone.
    pub(crate) async fn move_mail(
        &mut self,
        uid: u32,
        folder: &str,
    ) -> Result<Option<u32>, ConnectError> {
        let abilities = self.abilities().await?;
        let folder = quoted(folder)?;
        let verb = if abilities.moves { "MOVE" } else { "COPY" };
        let command = format!("UID {verb} {uid} {folder}");
        let mut new = None;
        self.ask(&command, self.patience, |line| {
            new = new.or(copied_to(line));
        })
        .await?;
        if !abilities.moves {
            // A server with `UIDPLUS` names the copy; without the name it is not confirmed.
            if abilities.uid_expunge && new.is_none() {
                return Err(ConnectError::Refused);
            }
            self.delete(uid).await?;
        }
        Ok(new)
    }

    /// Gives a folder another name, and with it those below it.
    pub(crate) async fn rename(&mut self, old: &str, new: &str) -> Result<(), ConnectError> {
        let command = format!("RENAME {} {}", quoted(old)?, quoted(new)?);
        self.ask(&command, self.patience, |_| {}).await
    }

    /// Removes a folder.
    pub(crate) async fn delete_folder(&mut self, name: &str) -> Result<(), ConnectError> {
        let command = format!("DELETE {}", quoted(name)?);
        self.ask(&command, self.patience, |_| {}).await
    }

    /// Marks a mail of the open folder as deleted, and expunges it where that can be done
    /// for it alone.
    pub(crate) async fn delete(&mut self, uid: u32) -> Result<(), ConnectError> {
        let abilities = self.abilities().await?;
        let mark = format!("UID STORE {uid} +FLAGS.SILENT (\\Deleted)");
        self.ask(&mark, self.patience, |_| {}).await?;
        if abilities.uid_expunge {
            let expunge = format!("UID EXPUNGE {uid}");
            self.ask(&expunge, self.patience, |_| {}).await?;
        }
        Ok(())
    }

    /// Deletes these mails of the open folder for good. A server that cannot expunge single
    /// mails only gets them marked, until [`Self::expunge_marked`].
    pub(crate) async fn delete_for_good(&mut self, uids: &[u32]) -> Result<(), ConnectError> {
        let set: Vec<_> = uids.iter().map(u32::to_string).collect();
        let set = set.join(",");
        let mark = format!("UID STORE {set} +FLAGS.SILENT (\\Deleted)");
        self.ask(&mark, self.patience, |_| {}).await?;
        if self.abilities().await?.uid_expunge {
            let expunge = format!("UID EXPUNGE {set}");
            self.ask(&expunge, self.patience, |_| {}).await?;
        }
        Ok(())
    }

    /// On a server that cannot expunge single mails, removes everything of the open folder
    /// that is marked as deleted. Only right for a trash that is being emptied, where all of
    /// it is meant to go, also what an earlier try left marked.
    pub(crate) async fn expunge_marked(&mut self) -> Result<(), ConnectError> {
        if self.abilities().await?.uid_expunge {
            return Ok(());
        }
        self.ask("EXPUNGE", self.patience, |_| {}).await
    }

    /// The mails of the open folder with this `Message-ID`.
    pub(crate) async fn find(&mut self, message_id: &str) -> Result<Vec<u32>, ConnectError> {
        let id = quoted(message_id)?;
        let command = format!("UID SEARCH UNDELETED HEADER Message-ID {id}");
        let mut uids = Vec::new();
        self.ask(&command, self.patience, |line| {
            if let Response::MailboxData(MailboxDatum::Search(found)) = line {
                uids.extend_from_slice(found);
            }
        })
        .await?;
        Ok(uids)
    }

    /// Puts a finished mail into a folder, with `flags` such as `(\\Seen)`.
    pub(crate) async fn upload(
        &mut self,
        folder: &str,
        flags: &str,
        mail: &[u8],
    ) -> Result<(), ConnectError> {
        let sent = self.imap.append(folder, Some(flags), None, mail);
        let answer = time::timeout(UPLOAD, sent).await;
        answer
            .map_err(|_| ConnectError::Timeout)?
            .map_err(|error| match error {
                ImapError::No(said) if says_full(&said) => ConnectError::Full,
                ImapError::No(_) | ImapError::Bad(_) | ImapError::Append => ConnectError::Refused,
                _ => ConnectError::Lost,
            })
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
