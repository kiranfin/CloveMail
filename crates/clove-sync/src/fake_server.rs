//! A small IMAP server inside the test program, on a port of this PC that Windows picks. It
//! writes down what it was told and whether that came encrypted.

pub(crate) mod graph;
mod mailbox;
pub(crate) mod smtp;
mod status;

use std::sync::{Arc, Mutex};

pub(crate) use mailbox::{Inbox, Mail};

use rustls::{
    ServerConfig,
    pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject},
};
use tokio::{
    io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufStream},
    net::{TcpListener, TcpStream},
};
use tokio_rustls::TlsAcceptor;

use crate::connect::provider;

/// The only password the server takes, as it arrives: quoted and escaped.
const ACCEPTED: &str = r#""jo@example.org" "se\"cr\\et""#;

/// The same password as the user types it.
pub(crate) const PASSWORD: &str = r#"se"cr\et"#;

/// The only access token the servers take, and its XOAUTH2 message as it arrives.
pub(crate) const TOKEN: &str = "access-1";
pub(crate) const BEARER: &str = "dXNlcj1qb0BleGFtcGxlLm9yZwFhdXRoPUJlYXJlciBhY2Nlc3MtMQEB";
/// The reason a server gives before its no.
pub(crate) const REASON: &str = "eyJzdGF0dXMiOiI0MDAifQ==";

/// How the server behaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mood {
    /// Encrypted from the first byte.
    Direct,
    /// Plain until `STARTTLS`.
    StartTls,
    /// Plain, and knows no `STARTTLS`.
    NoStartTls,
    /// Encrypted, and sends everyone away.
    Goodbye,
    /// Takes the connection and never says a word.
    Silent,
    /// Answers with a web page, as the login of a hotel network does.
    Portal,
}

/// What the server heard: each line, and whether it was encrypted.
pub(crate) type Heard = Arc<Mutex<Vec<(bool, String)>>>;

/// The root the test certificate is signed by.
pub(crate) fn test_root() -> CertificateDer<'static> {
    CertificateDer::from_pem_slice(include_bytes!("../testdata/ca.pem")).unwrap()
}

fn acceptor() -> TlsAcceptor {
    let cert = CertificateDer::from_pem_slice(include_bytes!("../testdata/server.pem")).unwrap();
    let key = PrivateKeyDer::from_pem_slice(include_bytes!("../testdata/server.key")).unwrap();
    let config = ServerConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![cert], key)
        .unwrap();
    TlsAcceptor::from(Arc::new(config))
}

/// Starts a server with an empty inbox and returns its port.
pub(crate) async fn start(mood: Mood) -> (u16, Heard) {
    start_with(mood, Inbox::shared()).await
}

/// Starts a server on `inbox`, which the test can change while the server runs.
pub(crate) async fn start_with(mood: Mood, inbox: Arc<Mutex<Inbox>>) -> (u16, Heard) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let heard = Heard::default();
    let log = Arc::clone(&heard);
    tokio::spawn(async move {
        while let Ok((tcp, _)) = listener.accept().await {
            let (log, inbox) = (Arc::clone(&log), Arc::clone(&inbox));
            tokio::spawn(async move { serve(mood, tcp, &log, &inbox).await });
        }
    });
    (port, heard)
}

async fn serve(mood: Mood, tcp: TcpStream, heard: &Heard, inbox: &Mutex<Inbox>) {
    match mood {
        Mood::Silent => {
            let _open = tcp;
            std::future::pending::<()>().await;
        }
        Mood::Portal => portal(tcp, heard).await,
        Mood::StartTls | Mood::NoStartTls => {
            let mut plain = BufStream::new(tcp);
            say(&mut plain, "* OK ready").await;
            let Some((tag, _)) = hear(&mut plain, false, heard).await else {
                return;
            };
            if mood == Mood::NoStartTls {
                say(&mut plain, &format!("{tag} BAD unknown command")).await;
                hear(&mut plain, false, heard).await;
                return;
            }
            say(&mut plain, &format!("{tag} OK go ahead")).await;
            if let Ok(tls) = acceptor().accept(plain.into_inner()).await {
                commands(BufStream::new(tls), heard, inbox).await;
            }
        }
        Mood::Direct | Mood::Goodbye => {
            // A client that does not trust the certificate hangs up here.
            let Ok(tls) = acceptor().accept(tcp).await else {
                return;
            };
            let mut stream = BufStream::new(tls);
            if mood == Mood::Goodbye {
                say(&mut stream, "* BYE too busy").await;
                return;
            }
            say(&mut stream, "* OK ready").await;
            commands(stream, heard, inbox).await;
        }
    }
}

/// Sends its page at once and writes down whatever it is told.
async fn portal(mut tcp: TcpStream, heard: &Heard) {
    let page = b"HTTP/1.1 302 Found\r\nLocation: http://login.example.net/\r\n\r\n";
    if tcp.write_all(page).await.is_err() {
        return;
    }
    let mut told = [0; 4096];
    while let Ok(length @ 1..) = tcp.read(&mut told).await {
        let told = String::from_utf8_lossy(&told[..length]).into_owned();
        heard.lock().unwrap().push((false, told));
    }
}

/// Answers what it is asked until the client leaves.
async fn commands<S: AsyncRead + AsyncWrite + Unpin>(
    mut stream: BufStream<S>,
    heard: &Heard,
    inbox: &Mutex<Inbox>,
) {
    let mut open = String::new();
    while let Some((tag, command)) = hear(&mut stream, true, heard).await {
        if inbox.lock().unwrap().hangs_up_on(&command) {
            return;
        }
        if let Some(who) = command.strip_prefix("LOGIN ") {
            let answer = if who == ACCEPTED {
                format!("{tag} OK welcome")
            } else {
                format!("{tag} NO [AUTHENTICATIONFAILED] wrong for jo@example.org")
            };
            say(&mut stream, &answer).await;
        } else if command == "AUTHENTICATE XOAUTH2" {
            if xoauth2(&mut stream, &tag, heard).await.is_none() {
                return;
            }
        } else if command == "LOGOUT" {
            say(&mut stream, &format!("* BYE\r\n{tag} OK done")).await;
        } else if command == "IDLE" {
            if mailbox::idle(&mut stream, &tag, inbox).await.is_none() {
                return;
            }
        } else if command.starts_with("UID SEARCH ") && command.ends_with('}') {
            let Some(command) = literals(&mut stream, command, heard).await else {
                return;
            };
            let answer = inbox.lock().unwrap().answer(&tag, &command, &mut open);
            if stream.write_all(&answer).await.is_err() || stream.flush().await.is_err() {
                return;
            }
        } else if let Some(asked) = command.strip_prefix("APPEND ") {
            if take(&mut stream, &tag, asked, inbox).await.is_none() {
                return;
            }
        } else {
            let answer = inbox.lock().unwrap().answer(&tag, &command, &mut open);
            if stream.write_all(&answer).await.is_err() || stream.flush().await.is_err() {
                return;
            }
        }
    }
}

/// Asks for each word that is announced by its length, and puts it in its place in quotes.
async fn literals<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut BufStream<S>,
    mut command: String,
    heard: &Heard,
) -> Option<String> {
    while command.ends_with('}') {
        let at = command.rfind('{')?;
        say(stream, "+ go ahead").await;
        let line = raw(stream, heard).await?;
        let length: usize = command[at + 1..command.len() - 1].parse().ok()?;
        let (word, rest) = line.split_at_checked(length)?;
        command = format!("{}\"{word}\"{rest}", &command[..at]);
    }
    Some(command)
}

/// Takes the token, or says why not and waits for the empty line before the no.
async fn xoauth2<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut BufStream<S>,
    tag: &str,
    heard: &Heard,
) -> Option<()> {
    say(stream, "+ ").await;
    if raw(stream, heard).await? == BEARER {
        say(stream, &format!("{tag} OK welcome")).await;
    } else {
        say(stream, &format!("+ {REASON}")).await;
        raw(stream, heard).await?;
        say(stream, &format!("{tag} NO [AUTHENTICATIONFAILED] wrong")).await;
    }
    Some(())
}

/// A line that is no command, `None` once the client is gone.
async fn raw<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut BufStream<S>,
    heard: &Heard,
) -> Option<String> {
    let mut line = String::new();
    if stream.read_line(&mut line).await.ok()? == 0 {
        return None;
    }
    let line = line.trim_end().to_owned();
    heard.lock().unwrap().push((true, line.clone()));
    Some(line)
}

/// Takes the mail of an `APPEND`, whose length the command ends with.
async fn take<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut BufStream<S>,
    tag: &str,
    asked: &str,
    inbox: &Mutex<Inbox>,
) -> Option<()> {
    if inbox.lock().unwrap().refuses("APPEND") {
        say(stream, &format!("{tag} NO not allowed")).await;
        return Some(());
    }
    let (folder, rest) = asked.strip_prefix('"')?.split_once('"')?;
    let length: usize = rest
        .rsplit_once('{')?
        .1
        .trim_end_matches('}')
        .parse()
        .ok()?;
    say(stream, "+ go ahead").await;
    let mut mail = vec![0; length + 2];
    stream.read_exact(&mut mail).await.ok()?;
    let mail = String::from_utf8_lossy(&mail[..length]).into_owned();
    let full = inbox.lock().unwrap().full;
    if full {
        say(stream, &format!("{tag} NO [OVERQUOTA] no room")).await;
    } else {
        inbox.lock().unwrap().append(folder, mail);
        say(stream, &format!("{tag} OK done")).await;
    }
    Some(())
}

async fn say<S: AsyncRead + AsyncWrite + Unpin>(stream: &mut BufStream<S>, line: &str) {
    let line = format!("{line}\r\n");
    if stream.write_all(line.as_bytes()).await.is_ok() {
        let _ = stream.flush().await;
    }
}

/// The next command as tag and rest, `None` once the client is gone.
async fn hear<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut BufStream<S>,
    encrypted: bool,
    heard: &Heard,
) -> Option<(String, String)> {
    let mut line = String::new();
    if stream.read_line(&mut line).await.ok()? == 0 {
        return None;
    }
    let (tag, command) = line.trim_end().split_once(' ')?;
    let mut log = heard.lock().unwrap();
    log.push((encrypted, command.to_owned()));
    Some((tag.to_owned(), command.to_owned()))
}
