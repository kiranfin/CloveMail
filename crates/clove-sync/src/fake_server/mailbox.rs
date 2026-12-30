//! The folders of the fake server, and its answers about them.

use std::{
    collections::HashMap,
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
    /// The mark of its last change, for a server that numbers changes.
    pub(crate) modseq: u64,
    /// Marked as deleted but not expunged yet.
    pub(crate) deleted: bool,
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
            modseq: 1,
            deleted: false,
            date: date.to_string(),
            raw: format!(
                "From: Max <max@example.org>\r\nSubject: {subject}\r\n\r\nHallo {subject}\r\n"
            ),
        }
    }
}

/// What the server has, and how it misbehaves.
#[derive(Debug)]
// Each one is a switch of its own for how the server behaves.
#[allow(clippy::struct_excessive_bools)]
pub(crate) struct Inbox {
    pub(crate) uidvalidity: u32,
    pub(crate) mails: Vec<Mail>,
    /// The mails of the other folders, by the name of the folder.
    pub(crate) boxes: HashMap<String, Vec<Mail>>,
    pub(crate) idles: bool,
    /// Whether it knows `MOVE` and `UIDPLUS`.
    pub(crate) moves: bool,
    pub(crate) uidplus: bool,
    /// Whether it knows `CONDSTORE`.
    pub(crate) condstore: bool,
    /// Its other folders, each with its attributes.
    pub(crate) folders: Vec<(&'static str, String)>,
    /// What was moved or copied, with the folder it went to.
    pub(crate) moved: Vec<(String, Mail)>,
    /// Says no to a command that starts like this.
    pub(crate) refuses: Option<&'static str>,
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
            boxes: HashMap::new(),
            idles: true,
            moves: true,
            uidplus: true,
            condstore: false,
            folders: vec![
                ("\\Trash", "Papierkorb".to_owned()),
                ("\\Archive", "Archiv".to_owned()),
            ],
            moved: Vec::new(),
            refuses: None,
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

    /// The mails of a folder that is not the inbox.
    pub(crate) fn in_folder(&self, name: &str) -> &[Mail] {
        self.boxes.get(name).map_or(&[], Vec::as_slice)
    }

    /// Takes an uploaded mail.
    pub(super) fn append(&mut self, folder: &str, raw: String) {
        let mails = self.boxes.entry(folder.to_owned()).or_default();
        let uid = mails.iter().map(|mail| mail.uid).max().unwrap_or(0) + 1;
        let mut mail = Mail::new(uid, "");
        mail.raw = raw;
        mails.push(mail);
    }

    pub(super) fn refuses(&self, command: &str) -> bool {
        self.refuses.is_some_and(|start| command.starts_with(start))
    }

    /// The whole answer to a command, about the folder that is open on its connection.
    pub(super) fn answer(&mut self, tag: &str, command: &str, open: &mut String) -> Vec<u8> {
        let opening = command
            .strip_prefix("EXAMINE ")
            .or_else(|| command.strip_prefix("SELECT "));
        if let Some(name) = opening {
            let name = name.trim_end_matches(" (CONDSTORE)");
            name.trim_matches('"').clone_into(open);
        }
        if command.starts_with("STATUS ") && !self.refuses(command) {
            return self.status(tag, command);
        }
        let told = self.told;
        self.swap(open);
        let answer = self.about_open(tag, command);
        self.swap(open);
        if open != "INBOX" {
            self.told = told;
        }
        answer
    }

    /// Puts the mails of a folder where the commands look for them, and back.
    fn swap(&mut self, folder: &str) {
        if !folder.is_empty() && folder != "INBOX" {
            let other = self.boxes.entry(folder.to_owned()).or_default();
            std::mem::swap(&mut self.mails, other);
        }
    }

    fn about_open(&mut self, tag: &str, command: &str) -> Vec<u8> {
        let mut answer = Vec::new();
        if self.refuses(command) {
            answer.extend(format!("{tag} NO not allowed\r\n").bytes());
            return answer;
        }
        if command == "CAPABILITY" {
            let known = [
                (self.idles, " IDLE"),
                (self.moves, " MOVE"),
                (self.uidplus, " UIDPLUS"),
                (self.condstore, " CONDSTORE"),
            ];
            let known: String = known
                .iter()
                .filter_map(|&(has, name)| has.then_some(name))
                .collect();
            answer.extend(format!("* CAPABILITY IMAP4rev1{known}\r\n").bytes());
        } else if command.starts_with("EXAMINE ") || command.starts_with("SELECT ") {
            let mark = self.uidvalidity;
            answer.extend(format!("* {} EXISTS\r\n", self.mails.len()).bytes());
            answer.extend(format!("* OK [UIDVALIDITY {mark}] valid\r\n").bytes());
            if self.condstore {
                let highest = Self::highest(&self.mails);
                answer.extend(format!("* OK [HIGHESTMODSEQ {highest}] valid\r\n").bytes());
            }
        } else if command == "UID SEARCH UNDELETED" {
            self.told = self.mails.len();
            let there = self.mails.iter().filter(|m| !m.deleted);
            let uids: Vec<_> = there.map(|m| format!(" {}", m.uid)).collect();
            answer.extend(format!("* SEARCH{}\r\n", uids.concat()).bytes());
        } else if let Some(id) = command.strip_prefix("UID SEARCH UNDELETED HEADER Message-ID ") {
            let id = id.trim_matches('"');
            let found = self
                .mails
                .iter()
                .filter(|m| !m.deleted && m.raw.contains(id));
            let uids: Vec<_> = found.map(|m| format!(" {}", m.uid)).collect();
            answer.extend(format!("* SEARCH{}\r\n", uids.concat()).bytes());
        } else if let Some(asked) = command.strip_prefix("UID FETCH ") {
            let (set, items) = asked.split_once(' ').unwrap();
            self.fetch(set, items, &mut answer);
        } else if !self.change(command, &mut answer) {
            answer.extend(format!("{tag} BAD unknown command\r\n").bytes());
            return answer;
        }
        answer.extend(format!("{tag} OK done\r\n").bytes());
        answer
    }

    /// The commands that change something. `false` for any other.
    fn change(&mut self, command: &str, answer: &mut Vec<u8>) -> bool {
        let words: Vec<&str> = command.splitn(4, ' ').collect();
        match words.as_slice() {
            ["LIST", ..] => {
                for (attributes, name) in &self.folders {
                    let line = format!("* LIST ({attributes}) \"/\" \"{name}\"\r\n");
                    answer.extend(line.bytes());
                }
            }
            ["CREATE", name] => {
                let name = name.trim_matches('"').to_owned();
                self.folders.push(("", name));
            }
            ["UID", "STORE", uid, change] => {
                let on = change.starts_with('+');
                for mail in self.mails.iter_mut().filter(|m| m.uid.to_string() == *uid) {
                    if change.contains("Seen") {
                        mail.seen = on;
                    } else {
                        mail.deleted = on;
                    }
                }
            }
            ["UID", "MOVE" | "COPY", uid, folder] => {
                let folder = folder.trim_matches('"').to_owned();
                if let Some(at) = self.mails.iter().position(|m| m.uid.to_string() == *uid) {
                    let mail = self.mails[at].clone();
                    self.moved.push((folder, mail));
                    if words[1] == "MOVE" {
                        self.mails.remove(at);
                    }
                }
            }
            ["UID", "EXPUNGE", uid] => {
                self.mails
                    .retain(|m| !(m.deleted && m.uid.to_string() == *uid));
            }
            _ => return false,
        }
        true
    }

    fn fetch(&self, set: &str, items: &str, answer: &mut Vec<u8>) {
        let wanted = |uid: u32| set == "1:*" || set.split(',').any(|one| one == uid.to_string());
        let since = items
            .split_once("(CHANGEDSINCE ")
            .and_then(|(_, rest)| rest.trim_end_matches(')').parse().ok())
            .unwrap_or(0);
        for (number, mail) in self.mails.iter().enumerate() {
            if !wanted(mail.uid) || mail.modseq <= since {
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
