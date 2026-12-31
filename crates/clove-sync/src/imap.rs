//! The few IMAP commands the sync needs. Each one counts only if the server says `OK` to it:
//! an answer that breaks off would otherwise look like an empty inbox, and the local mails
//! would be thrown away.

use std::{future::poll_fn, pin::pin, task::Poll, time::Duration};

use async_imap::imap_proto::{
    AttributeValue, Capability, MailboxDatum, RequestId, Response, ResponseCode, Status,
};
use clove_core::mail::Flags;
use tokio::time::{self, Instant};

use crate::{
    ConnectError, Session,
    change::quoted,
    connect::{failure, says_full},
};

/// How long the content of one mail may take.
const LARGE: Duration = Duration::from_mins(5);

/// What a server can do beyond the basics.
#[derive(Debug, Clone, Copy, Default)]
// What a server can do is a set of independent yes or no.
#[allow(clippy::struct_excessive_bools)]
pub(crate) struct Abilities {
    /// It tells of new mails by itself.
    pub(crate) idle: bool,
    /// It moves a mail in one step.
    pub(crate) moves: bool,
    /// It can expunge single mails.
    pub(crate) uid_expunge: bool,
    /// It numbers changes, so that only changed flags have to be asked for.
    pub(crate) condstore: bool,
}

/// What a server says when a folder is opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Opened {
    /// The mark of its numbering.
    pub(crate) uidvalidity: u32,
    /// The mark of its last change, zero where the server keeps none.
    pub(crate) modseq: u64,
}

/// What a `FETCH` said about one mail.
#[derive(Default)]
pub(crate) struct Fetched {
    pub(crate) uid: u32,
    pub(crate) flags: Flags,
    /// When the server received it, in seconds since 1970.
    pub(crate) received: i64,
    pub(crate) size: u32,
    /// The header or the whole mail, whichever was asked for.
    pub(crate) data: Vec<u8>,
}

fn flags(named: &[std::borrow::Cow<'_, str>]) -> Flags {
    let has = |flag: &str| named.iter().any(|one| one.eq_ignore_ascii_case(flag));
    Flags {
        seen: has("\\Seen"),
        flagged: has("\\Flagged"),
        answered: has("\\Answered"),
    }
}

fn seconds(date: &str) -> i64 {
    let parsed = jiff::Timestamp::strptime("%d-%b-%Y %H:%M:%S %z", date.trim_start());
    parsed.map_or(0, jiff::Timestamp::as_second)
}

fn fetched(response: &Response<'_>) -> Option<Fetched> {
    let Response::Fetch(_, attributes) = response else {
        return None;
    };
    let mut mail = Fetched::default();
    for attribute in attributes {
        match attribute {
            AttributeValue::Uid(uid) => mail.uid = *uid,
            AttributeValue::Flags(named) => mail.flags = flags(named),
            AttributeValue::InternalDate(date) => mail.received = seconds(date),
            AttributeValue::Rfc822Size(size) => mail.size = *size,
            AttributeValue::BodySection {
                data: Some(data), ..
            } => mail.data = data.to_vec(),
            _ => {}
        }
    }
    // Without a number it is only a note about a mail, sent unasked.
    (mail.uid != 0).then_some(mail)
}

/// Whether the server tells of a change.
fn is_news(response: &Response<'_>) -> bool {
    matches!(
        response,
        Response::MailboxData(MailboxDatum::Exists(_)) | Response::Expunge(_) | Response::Fetch(..)
    )
}

impl Session {
    /// Runs a command and hands every line of the answer to `heard`.
    pub(crate) async fn ask(
        &mut self,
        command: &str,
        patience: Duration,
        heard: impl FnMut(&Response<'_>),
    ) -> Result<(), ConnectError> {
        let tag = self.sent(command, patience).await?;
        self.answer(&tag, patience, heard).await
    }

    /// Sends a command and returns the mark its answer will end with.
    async fn sent(&mut self, command: &str, patience: Duration) -> Result<RequestId, ConnectError> {
        let sent = time::timeout(patience, self.imap.run_command(command)).await;
        sent.map_err(|_| ConnectError::Timeout)?
            .map_err(|error| failure(&error))
    }

    /// Hands every line of an answer to `heard`, up to the one that says how it went.
    async fn answer(
        &mut self,
        tag: &RequestId,
        patience: Duration,
        mut heard: impl FnMut(&Response<'_>),
    ) -> Result<(), ConnectError> {
        loop {
            let end = self.line(patience, |line| match line {
                Response::Done {
                    tag: done,
                    status,
                    outcome,
                } if done == tag => {
                    // The last line may name numbers too.
                    heard(line);
                    let full = || {
                        let said = outcome.information.as_deref();
                        said.is_some_and(says_full)
                    };
                    Some(match status {
                        Status::Ok => Ok(()),
                        _ if full() => Err(ConnectError::Full),
                        _ => Err(ConnectError::Refused),
                    })
                }
                other => {
                    heard(other);
                    None
                }
            });
            if let Some(end) = end.await? {
                return end;
            }
        }
    }

    /// Sends a line that belongs to a command already under way.
    async fn tell(&mut self, line: &str) -> Result<(), ConnectError> {
        let sent = time::timeout(self.patience, self.imap.run_command_untagged(line)).await;
        sent.map_err(|_| ConnectError::Timeout)?
            .map_err(|error| failure(&error))
    }

    /// The next line of the server, given to `take`.
    async fn line<T>(
        &mut self,
        patience: Duration,
        take: impl FnOnce(&Response<'_>) -> T,
    ) -> Result<T, ConnectError> {
        let read = time::timeout(patience, self.imap.read_response()).await;
        let line = read.map_err(|_| ConnectError::Timeout)?;
        let line = line.map_err(|_| ConnectError::Lost)?;
        let line = line.ok_or(ConnectError::Lost)?;
        Ok(take(line.parsed()))
    }

    /// What the server can do beyond the basics. Asked once for a connection.
    pub(crate) async fn abilities(&mut self) -> Result<Abilities, ConnectError> {
        if let Some(known) = self.abilities {
            return Ok(known);
        }
        let mut can = Abilities::default();
        self.ask("CAPABILITY", self.patience, |line| {
            if let Response::Capabilities(all) = line {
                for one in all {
                    if let Capability::Atom(name) = one {
                        can.idle |= name.eq_ignore_ascii_case("IDLE");
                        can.moves |= name.eq_ignore_ascii_case("MOVE");
                        can.uid_expunge |= name.eq_ignore_ascii_case("UIDPLUS");
                        can.condstore |= name.eq_ignore_ascii_case("CONDSTORE");
                    }
                }
            }
        })
        .await?;
        self.abilities = Some(can);
        Ok(can)
    }

    /// Opens a folder. Only to change something is it opened for writing.
    pub(crate) async fn open(
        &mut self,
        name: &str,
        to_change: bool,
    ) -> Result<Opened, ConnectError> {
        let numbered = self.abilities().await?.condstore;
        let (mut mark, mut modseq) = (None, 0);
        let verb = if to_change { "SELECT" } else { "EXAMINE" };
        // The inbox is the one name every server takes as it is.
        let name = if name == "INBOX" {
            name.to_owned()
        } else {
            quoted(name)?
        };
        let asking = if numbered { " (CONDSTORE)" } else { "" };
        let command = format!("{verb} {name}{asking}");
        self.ask(&command, self.patience, |line| {
            if let Response::Data { outcome, .. } = line {
                match &outcome.code {
                    Some(ResponseCode::UidValidity(value)) => mark = Some(*value),
                    Some(ResponseCode::HighestModSeq(value)) => modseq = *value,
                    _ => {}
                }
            }
        })
        .await?;
        let uidvalidity = mark.ok_or(ConnectError::Refused)?;
        Ok(Opened {
            uidvalidity,
            modseq,
        })
    }

    /// The numbers of all mails of the open folder. One that is marked as deleted is on its
    /// way out and does not count.
    pub(crate) async fn all_uids(&mut self) -> Result<Vec<u32>, ConnectError> {
        let mut uids = Vec::new();
        self.ask("UID SEARCH UNDELETED", self.patience, |line| {
            if let Response::MailboxData(MailboxDatum::Search(found)) = line {
                uids.extend_from_slice(found);
            }
        })
        .await?;
        Ok(uids)
    }

    async fn fetch(
        &mut self,
        set: &str,
        items: &str,
        patience: Duration,
    ) -> Result<Vec<Fetched>, ConnectError> {
        let mut mails = Vec::new();
        let command = format!("UID FETCH {set} ({items})");
        self.ask(&command, patience, |line| mails.extend(fetched(line)))
            .await?;
        Ok(mails)
    }

    /// Headers, flags, date and size of the mails with these numbers.
    pub(crate) async fn headers(&mut self, uids: &[u32]) -> Result<Vec<Fetched>, ConnectError> {
        let set: Vec<_> = uids.iter().map(u32::to_string).collect();
        let items = "UID FLAGS INTERNALDATE RFC822.SIZE BODY.PEEK[HEADER]";
        self.fetch(&set.join(","), items, self.patience).await
    }

    /// The flags of every mail of the open folder, which must not be empty.
    pub(crate) async fn all_flags(&mut self) -> Result<Vec<Fetched>, ConnectError> {
        self.fetch("1:*", "UID FLAGS", self.patience).await
    }

    /// The flags of the mails of the open folder that changed after `since`, on a server
    /// that numbers changes.
    pub(crate) async fn changed_flags(&mut self, since: u64) -> Result<Vec<Fetched>, ConnectError> {
        let mut mails = Vec::new();
        let command = format!("UID FETCH 1:* (UID FLAGS) (CHANGEDSINCE {since})");
        self.ask(&command, self.patience, |line| mails.extend(fetched(line)))
            .await?;
        Ok(mails)
    }

    /// The whole mail, without marking it as read. `None` if it is gone.
    pub(crate) async fn whole(&mut self, uid: u32) -> Result<Option<Vec<u8>>, ConnectError> {
        let mails = self
            .fetch(&uid.to_string(), "UID BODY.PEEK[]", LARGE)
            .await?;
        let found = mails.into_iter().find(|mail| mail.uid == uid);
        Ok(found.map(|mail| mail.data))
    }

    /// The numbers of the mails of the open folder that a search finds. `parts` is the
    /// command, cut where the server has to be asked before the next word is sent.
    pub(crate) async fn found(&mut self, parts: &[String]) -> Result<Vec<u32>, ConnectError> {
        let Some((first, more)) = parts.split_first() else {
            return Ok(Vec::new());
        };
        let tag = self.sent(first, self.patience).await?;
        for part in more {
            self.go_ahead().await?;
            self.tell(part).await?;
        }
        let mut uids = Vec::new();
        self.answer(&tag, self.patience, |line| {
            if let Response::MailboxData(MailboxDatum::Search(found)) = line {
                uids.extend_from_slice(found);
            }
        })
        .await?;
        Ok(uids)
    }

    /// Waits until the server tells of a change, until `woken` is done or for `at_most`.
    pub(crate) async fn idle(
        &mut self,
        at_most: Duration,
        woken: impl Future<Output = ()>,
    ) -> Result<(), ConnectError> {
        let tag = self.sent("IDLE", self.patience).await?;
        self.go_ahead().await?;
        let end = Instant::now() + at_most;
        {
            let mut news = pin!(async {
                while !self.line(at_most, is_news).await? {}
                Ok::<_, ConnectError>(())
            });
            let mut woken = pin!(woken);
            let either = poll_fn(|cx| match woken.as_mut().poll(cx) {
                Poll::Ready(()) => Poll::Ready(Ok(())),
                Poll::Pending => news.as_mut().poll(cx),
            });
            // Running into the end is as good a reason to look as any news.
            if let Ok(news) = time::timeout_at(end, either).await {
                news?;
            }
        }
        self.tell("DONE").await?;
        let answered =
            |line: &Response<'_>| matches!(line, Response::Done { tag: done, .. } if *done == tag);
        while !self.line(self.patience, answered).await? {}
        Ok(())
    }

    /// Waits for the server to agree to a command that goes on.
    async fn go_ahead(&mut self) -> Result<(), ConnectError> {
        loop {
            let answer = self.line(self.patience, |line| match line {
                Response::Continue { .. } => Some(true),
                Response::Done { .. } => Some(false),
                _ => None,
            });
            match answer.await? {
                Some(true) => return Ok(()),
                Some(false) => return Err(ConnectError::Refused),
                None => {}
            }
        }
    }
}
