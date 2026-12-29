//! The inbox of the fake server, and its answers about it.

use std::{
    fmt::Write as _,
    sync::{Arc, Mutex},
    time::Duration,
};

use tokio::{
    io::{AsyncBufReadExt, AsyncRead, AsyncWrite, BufStream},
    time,
};

use super::say;

/// A mail on the server.
#[derive(Debug, Clone)]
pub(crate) struct Mail {
    pub(crate) uid: u32,
    pub(crate) seen: bool,
    /// As `INTERNALDATE` writes it.
    pub(crate) date: String,
    pub(crate) raw: String,
}

impl Mail {
    /// A short plain mail, received now as far as the sync is concerned.
    pub(crate) fn new(uid: u32, subject: &str) -> Self {
        let date = jiff::Timestamp::now().strftime("%d-%b-%Y %H:%M:%S +0000");
        Self {
            uid,
            seen: false,
            date: date.to_string(),
            raw: format!(
                "From: Max <max@example.org>\r\nSubject: {subject}\r\n\r\nHallo {subject}\r\n"
            ),
        }
    }
}

/// What the server has, and how it misbehaves.
#[derive(Debug)]
pub(crate) struct Inbox {
    pub(crate) uidvalidity: u32,
    pub(crate) mails: Vec<Mail>,
    pub(crate) idles: bool,
    /// Drops the line, once, instead of answering a command that starts like this.
    pub(crate) hang_up_on: Option<&'static str>,
    /// How many mails the client was told of last.
    told: usize,
}

impl Inbox {
    pub(crate) fn shared() -> Arc<Mutex<Self>> {
        Arc::new(Mutex::new(Self {
            uidvalidity: 1,
            mails: Vec::new(),
            idles: true,
            hang_up_on: None,
            told: 0,
        }))
    }

    pub(super) fn hangs_up_on(&mut self, command: &str) -> bool {
        let hangs = self
            .hang_up_on
            .is_some_and(|start| command.starts_with(start));
        if hangs {
            self.hang_up_on = None;
        }
        hangs
    }

    /// The whole answer to `CAPABILITY`, `EXAMINE`, `UID SEARCH` or `UID FETCH`.
    pub(super) fn answer(&mut self, tag: &str, command: &str) -> Vec<u8> {
        let mut answer = Vec::new();
        if command == "CAPABILITY" {
            let idle = if self.idles { " IDLE" } else { "" };
            answer.extend(format!("* CAPABILITY IMAP4rev1{idle}\r\n").bytes());
        } else if command == "EXAMINE INBOX" {
            let mark = self.uidvalidity;
            answer.extend(format!("* {} EXISTS\r\n", self.mails.len()).bytes());
            answer.extend(format!("* OK [UIDVALIDITY {mark}] valid\r\n").bytes());
        } else if command == "UID SEARCH ALL" {
            self.told = self.mails.len();
            let uids: Vec<_> = self.mails.iter().map(|m| format!(" {}", m.uid)).collect();
            answer.extend(format!("* SEARCH{}\r\n", uids.concat()).bytes());
        } else if let Some(asked) = command.strip_prefix("UID FETCH ") {
            let (set, items) = asked.split_once(' ').unwrap();
            self.fetch(set, items, &mut answer);
        } else {
            answer.extend(format!("{tag} BAD unknown command\r\n").bytes());
            return answer;
        }
        answer.extend(format!("{tag} OK done\r\n").bytes());
        answer
    }

    fn fetch(&self, set: &str, items: &str, answer: &mut Vec<u8>) {
        let wanted = |uid: u32| set == "1:*" || set.split(',').any(|one| one == uid.to_string());
        for (number, mail) in self.mails.iter().enumerate() {
            if !wanted(mail.uid) {
                continue;
            }
            let flags = if mail.seen { "\\Seen" } else { "" };
            let mut line = format!("* {} FETCH (UID {} FLAGS ({flags})", number + 1, mail.uid);
            if items.contains("INTERNALDATE") {
                let size = mail.raw.len();
                let _ = write!(line, " INTERNALDATE \"{}\" RFC822.SIZE {size}", mail.date);
            }
            let header_end = mail
                .raw
                .find("\r\n\r\n")
                .map_or(mail.raw.len(), |at| at + 4);
            let part = if items.contains("[HEADER]") {
                Some(("BODY[HEADER]", &mail.raw[..header_end]))
            } else if items.contains("[]") {
                Some(("BODY[]", mail.raw.as_str()))
            } else {
                None
            };
            if let Some((name, data)) = part {
                let _ = write!(line, " {name} {{{}}}\r\n{data}", data.len());
            }
            line += ")\r\n";
            answer.extend(line.bytes());
        }
    }
}

/// Waits for `DONE` and tells of mails that arrive or go meanwhile. `None` once the client
/// is gone.
pub(super) async fn idle<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut BufStream<S>,
    tag: &str,
    inbox: &Mutex<Inbox>,
) -> Option<()> {
    // Not what is there now: a mail may have arrived since the client looked.
    let mut known = inbox.lock().unwrap().told;
    say(stream, "+ idling").await;
    let mut line = String::new();
    loop {
        let read = time::timeout(Duration::from_millis(20), stream.read_line(&mut line));
        if let Ok(read) = read.await {
            if read.ok()? == 0 {
                return None;
            }
            break;
        }
        let now = inbox.lock().unwrap().mails.len();
        if now != known {
            known = now;
            say(stream, &format!("* {now} EXISTS")).await;
        }
    }
    say(stream, &format!("{tag} OK done")).await;
    Some(())
}
