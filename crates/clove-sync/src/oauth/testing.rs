//! A provider inside the test program: a token address on a port of this PC that answers
//! what the test says and writes down what it was asked.

use std::sync::{Arc, Mutex};

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

use super::Provider;

/// The forms that were sent to the token address.
pub(super) type Asked = Arc<Mutex<Vec<String>>>;

/// A token answer with a refresh token.
pub(super) const TOKENS: (&str, &str) = (
    "200 OK",
    r#"{"access_token":"access-1","refresh_token":"refresh-2","token_type":"Bearer","expires_in":3600}"#,
);

/// The answer to a refresh token or code that is no longer good.
pub(super) const INVALID: (&str, &str) = ("400 Bad Request", r#"{"error":"invalid_grant"}"#);

/// A provider whose token address answers every request with `answer`.
pub(super) async fn provider(answer: (&'static str, &'static str)) -> (Provider, Asked) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let asked = Asked::default();
    let log = Arc::clone(&asked);
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut request = Vec::new();
            let form = loop {
                let mut piece = [0; 4096];
                let read = stream.read(&mut piece).await.unwrap();
                request.extend_from_slice(&piece[..read]);
                if let Some(form) = whole(&request) {
                    break form;
                }
                assert!(read > 0, "the request broke off");
            };
            log.lock().unwrap().push(form);
            let (status, body) = answer;
            let reply = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\n\
                 Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(reply.as_bytes()).await.unwrap();
        }
    });
    let mut provider = Provider::microsoft("client-1");
    provider.authorize = format!("{address}/authorize");
    provider.token = format!("{address}/token");
    (provider, asked)
}

/// The body of a request, once all of it is there.
fn whole(request: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(request);
    let (head, body) = text.split_once("\r\n\r\n")?;
    let head = head.to_ascii_lowercase();
    let length = head
        .lines()
        .find_map(|l| l.strip_prefix("content-length:"))?;
    let length: usize = length.trim().parse().ok()?;
    (body.len() >= length).then(|| body.to_owned())
}
