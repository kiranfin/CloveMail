//! The door the browser comes back through: a port of this PC, open only while a login runs.
//! It takes one answer that knows the secret of this login and turns everything else away.
//! The page it shows holds nothing from the request.

use std::{
    future::poll_fn,
    io,
    net::{Ipv4Addr, Ipv6Addr},
    task::Poll,
    time::Duration,
};

use oauth2::url::Url;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    task::JoinSet,
    time,
};

use super::LoginError;

/// The longest request that is read.
const LARGEST: usize = 8 * 1024;
/// How long a connection may take to say what it wants.
const PATIENCE: Duration = Duration::from_secs(10);
/// Ports tried until one is free for both kinds of address.
const TRIES: usize = 10;

/// What an answer of the browser means: the code of the login, or a no.
type Answer = Result<String, LoginError>;

/// The open port, for `127.0.0.1` and for `::1` where this PC has it.
pub(super) struct Door {
    listeners: Vec<TcpListener>,
    pub(super) port: u16,
}

impl Door {
    pub(super) async fn open() -> io::Result<Self> {
        let mut tries = 0;
        loop {
            let v4 = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
            let port = v4.local_addr()?.port();
            let listeners = match TcpListener::bind((Ipv6Addr::LOCALHOST, port)).await {
                Ok(v6) => vec![v4, v6],
                // Taken by someone else: the browser could end up there, so another port.
                Err(error) if error.kind() == io::ErrorKind::AddrInUse && tries < TRIES => {
                    tries += 1;
                    continue;
                }
                Err(_) => vec![v4],
            };
            return Ok(Self { listeners, port });
        }
    }

    /// Waits for the answer to the login with this `state`, then closes. Connections are
    /// heard side by side, so that one that says nothing holds up no other.
    pub(super) async fn wait(self, state: &str, page: &str) -> Answer {
        let mut heard = JoinSet::new();
        loop {
            let next = poll_fn(|context| {
                for listener in &self.listeners {
                    if let Poll::Ready(Ok((stream, _))) = listener.poll_accept(context) {
                        return Poll::Ready(Next::Came(stream));
                    }
                }
                match heard.poll_join_next(context) {
                    Poll::Ready(Some(done)) => Poll::Ready(Next::Said(done.ok().flatten())),
                    _ => Poll::Pending,
                }
            });
            match next.await {
                Next::Came(stream) => {
                    heard.spawn(hear(stream, state.to_owned(), page.to_owned()));
                }
                Next::Said(Some(answer)) => return answer,
                Next::Said(None) => {}
            }
        }
    }
}

enum Next {
    Came(TcpStream),
    Said(Option<Answer>),
}

/// Reads one request and answers it. `None` for everything but the answer to this login.
async fn hear(mut stream: TcpStream, state: String, page: String) -> Option<Answer> {
    let request = time::timeout(PATIENCE, request(&mut stream)).await.ok()??;
    let answer = meaning(&request, &state);
    let (status, text) = match answer {
        Some(_) => ("200 OK", page.as_str()),
        None => ("404 Not Found", ""),
    };
    // What the browser makes of it changes nothing about the login.
    let _ = stream.write_all(reply(status, text).as_bytes()).await;
    let _ = stream.shutdown().await;
    answer
}

/// The head of a request, `None` if it is too long or breaks off.
async fn request(stream: &mut TcpStream) -> Option<String> {
    let mut head = Vec::new();
    let mut piece = [0; 1024];
    while !head.windows(4).any(|w| w == b"\r\n\r\n") {
        let read = stream.read(&mut piece).await.ok()?;
        if read == 0 || head.len() + read > LARGEST {
            return None;
        }
        head.extend_from_slice(&piece[..read]);
    }
    String::from_utf8(head).ok()
}

fn meaning(request: &str, state: &str) -> Option<Answer> {
    let mut words = request.lines().next()?.split(' ');
    let (method, target) = (words.next()?, words.next()?);
    let url = Url::parse(&format!("http://localhost{target}")).ok()?;
    if method != "GET" || url.path() != "/" {
        return None;
    }
    let value = |name: &str| url.query_pairs().find(|(n, _)| n == name).map(|(_, v)| v);
    if value("state")? != state {
        return None;
    }
    match value("code") {
        Some(code) => Some(Ok(code.into_owned())),
        None => value("error").map(|_| Err(LoginError::Denied)),
    }
}

fn reply(status: &str, text: &str) -> String {
    let text = text.replace('&', "&amp;").replace('<', "&lt;");
    let page = format!(
        "<!doctype html><meta charset=\"utf-8\"><title>Clove Mail</title>\
         <body style=\"font-family: sans-serif; margin: 3em\"><p>{text}</p>"
    );
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\n\
         Content-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{page}",
        page.len()
    )
}
