//! The same kind of small server for sending. It keeps the mails it took, and can be told
//! to fail at each step of the way.

use std::sync::{Arc, Mutex};

use tokio::{
    io::{AsyncBufReadExt, AsyncRead, AsyncWrite, BufStream},
    net::{TcpListener, TcpStream},
};

use super::{BEARER, Mood, REASON, acceptor, say};

/// `AUTH PLAIN` of `jo@example.org` with [`PASSWORD`](super::PASSWORD).
const ACCEPTED: &str = "AUTH PLAIN AGpvQGV4YW1wbGUub3JnAHNlImNyXGV0";

/// What goes wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fault {
    Nothing,
    /// This recipient is unknown.
    NoSuchUser(&'static str),
    /// Mails up to this many bytes.
    SizeLimit(usize),
    /// Try again later, says `MAIL`.
    Busy,
    /// The finished text is turned down.
    RejectText,
    /// The line breaks before the text.
    HangUpOnData,
    /// The line breaks while the text arrives.
    HangUpInText,
    /// The text arrives, then the line breaks without an answer.
    HangUpAfterText,
    /// The text arrives, and no answer ever does.
    SilentAfterText,
}

/// A mail the server has all of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Received {
    pub(crate) envelope: Vec<String>,
    pub(crate) data: Vec<u8>,
}

/// What the server saw.
#[derive(Default)]
pub(crate) struct Mailroom {
    /// Each command, and whether it came encrypted.
    pub(crate) heard: Vec<(bool, String)>,
    pub(crate) mails: Vec<Received>,
}

impl Mailroom {
    pub(crate) fn heard(&self, start: &str) -> bool {
        self.heard.iter().any(|(_, line)| line.starts_with(start))
    }
}

/// Starts a server and returns its port.
pub(crate) async fn start(mood: Mood, fault: Fault) -> (u16, Arc<Mutex<Mailroom>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let room = Arc::new(Mutex::new(Mailroom::default()));
    let kept = Arc::clone(&room);
    tokio::spawn(async move {
        while let Ok((tcp, _)) = listener.accept().await {
            let room = Arc::clone(&kept);
            tokio::spawn(async move { serve(mood, fault, tcp, &room).await });
        }
    });
    (port, room)
}

async fn serve(mood: Mood, fault: Fault, tcp: TcpStream, room: &Mutex<Mailroom>) {
    if mood == Mood::Direct {
        // A client that does not trust the certificate hangs up here.
        if let Ok(tls) = acceptor().accept(tcp).await {
            let mut line = BufStream::new(tls);
            say(&mut line, "220 ready").await;
            talk(line, fault, room).await;
        }
        return;
    }
    let mut plain = BufStream::new(tcp);
    say(&mut plain, "220 ready").await;
    while let Some(command) = hear(&mut plain, false, room).await {
        if command.starts_with("EHLO") {
            let offer = if mood == Mood::StartTls {
                "250-local\r\n250 STARTTLS"
            } else {
                "250 local"
            };
            say(&mut plain, offer).await;
        } else if command == "STARTTLS" {
            say(&mut plain, "220 go ahead").await;
            if let Ok(tls) = acceptor().accept(plain.into_inner()).await {
                talk(BufStream::new(tls), fault, room).await;
            }
            return;
        } else {
            say(&mut plain, "221 bye").await;
            return;
        }
    }
}

/// Answers on the secured line until the client leaves or the fault strikes.
async fn talk<S: AsyncRead + AsyncWrite + Unpin>(
    mut line: BufStream<S>,
    fault: Fault,
    room: &Mutex<Mailroom>,
) {
    let mut envelope = Vec::new();
    while let Some(command) = hear(&mut line, true, room).await {
        let answer = match command.split([' ', ':']).next().unwrap_or_default() {
            "EHLO" => {
                let size = match fault {
                    Fault::SizeLimit(limit) => limit,
                    _ => 0,
                };
                format!("250-local\r\n250-SIZE {size}\r\n250-8BITMIME\r\n250 AUTH PLAIN XOAUTH2")
            }
            "AUTH" if command == ACCEPTED => "235 welcome".to_owned(),
            "AUTH" if command == format!("AUTH XOAUTH2 {BEARER}") => "235 welcome".to_owned(),
            // As Google and Microsoft do: first the reason, the no after an empty line.
            "AUTH" if command.starts_with("AUTH XOAUTH2 ") => format!("334 {REASON}"),
            "" => "535 wrong".to_owned(),
            "AUTH" => "535 wrong for jo@example.org".to_owned(),
            "MAIL" if fault == Fault::Busy => "451 later".to_owned(),
            "RCPT" if matches!(fault, Fault::NoSuchUser(who) if command.contains(who)) => {
                "550 no such user".to_owned()
            }
            "MAIL" | "RCPT" => {
                envelope.push(command.clone());
                "250 fine".to_owned()
            }
            "DATA" if fault == Fault::HangUpOnData => return,
            "DATA" => {
                say(&mut line, "354 go on").await;
                match take_text(&mut line, fault).await {
                    Some(data) => {
                        let envelope = std::mem::take(&mut envelope);
                        let mail = Received { envelope, data };
                        room.lock().unwrap().mails.push(mail);
                    }
                    None => return,
                }
                match fault {
                    Fault::HangUpAfterText => return,
                    Fault::SilentAfterText => std::future::pending().await,
                    Fault::RejectText => "554 not this one".to_owned(),
                    _ => "250 taken".to_owned(),
                }
            }
            _ => "221 bye".to_owned(),
        };
        say(&mut line, &answer).await;
    }
}

/// The text up to the line with a single dot, without the dots that were stuffed in.
async fn take_text<S: AsyncRead + AsyncWrite + Unpin>(
    line: &mut BufStream<S>,
    fault: Fault,
) -> Option<Vec<u8>> {
    let mut data = Vec::new();
    loop {
        let mut next = Vec::new();
        if line.read_until(b'\n', &mut next).await.ok()? == 0 {
            return None;
        }
        if fault == Fault::HangUpInText {
            return None;
        }
        if next == b".\r\n" {
            return Some(data);
        }
        data.extend_from_slice(next.strip_prefix(b".").unwrap_or(&next));
    }
}

async fn hear<S: AsyncRead + AsyncWrite + Unpin>(
    line: &mut BufStream<S>,
    encrypted: bool,
    room: &Mutex<Mailroom>,
) -> Option<String> {
    let mut command = String::new();
    if line.read_line(&mut command).await.ok()? == 0 {
        return None;
    }
    let command = command.trim_end().to_owned();
    let heard = (encrypted, command.clone());
    room.lock().unwrap().heard.push(heard);
    Some(command)
}
