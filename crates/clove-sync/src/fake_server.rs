//! A small IMAP server inside the test program, on a port of this PC that Windows picks. It
//! writes down what it was told and whether that came encrypted.

use std::sync::{Arc, Mutex};

use rustls::{
    ServerConfig,
    pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject},
};
use tokio::{
    io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufStream},
    net::{TcpListener, TcpStream},
};
use tokio_rustls::TlsAcceptor;

use crate::connect::provider;

/// The only password the server takes, as it arrives: quoted and escaped.
const ACCEPTED: &str = r#""jo@example.org" "se\"cr\\et""#;

/// The same password as the user types it.
pub(crate) const PASSWORD: &str = r#"se"cr\et"#;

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

/// Starts a server for one connection and returns its port.
pub(crate) async fn start(mood: Mood) -> (u16, Heard) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let heard = Heard::default();
    let log = Arc::clone(&heard);
    tokio::spawn(async move {
        let (tcp, _) = listener.accept().await.unwrap();
        serve(mood, tcp, &log).await;
    });
    (port, heard)
}

async fn serve(mood: Mood, tcp: TcpStream, heard: &Heard) {
    match mood {
        Mood::Silent => {
            let _open = tcp;
            std::future::pending::<()>().await;
        }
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
                commands(BufStream::new(tls), heard).await;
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
            commands(stream, heard).await;
        }
    }
}

/// Answers `LOGIN` and `LOGOUT` until the client leaves.
async fn commands<S: AsyncRead + AsyncWrite + Unpin>(mut stream: BufStream<S>, heard: &Heard) {
    while let Some((tag, command)) = hear(&mut stream, true, heard).await {
        let answer = match command.strip_prefix("LOGIN ") {
            Some(who) if who == ACCEPTED => format!("{tag} OK welcome"),
            Some(_) => format!("{tag} NO [AUTHENTICATIONFAILED] wrong for jo@example.org"),
            None => format!("* BYE\r\n{tag} OK done"),
        };
        say(&mut stream, &answer).await;
    }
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
