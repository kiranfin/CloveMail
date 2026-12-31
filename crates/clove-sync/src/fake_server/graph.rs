//! Microsoft Graph inside the test: it answers every request with one status, or breaks the
//! line, and keeps what it was sent.

use std::sync::{Arc, Mutex};

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

/// Each request, head and body.
pub(crate) type Requests = Arc<Mutex<Vec<(String, String)>>>;

/// Starts one. Without a status it hangs up after the request. Returns its address.
pub(crate) async fn start(status: Option<&'static str>) -> (String, Requests) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let requests = Requests::default();
    let kept = Arc::clone(&requests);
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut request = Vec::new();
            let whole = loop {
                let mut piece = [0; 4096];
                let read = stream.read(&mut piece).await.unwrap();
                request.extend_from_slice(&piece[..read]);
                if let Some(whole) = whole(&request) {
                    break whole;
                }
                assert!(read > 0, "the request broke off");
            };
            kept.lock().unwrap().push(whole);
            if let Some(status) = status {
                let reply =
                    format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                stream.write_all(reply.as_bytes()).await.unwrap();
            }
        }
    });
    (address, requests)
}

/// Head and body of a request, once all of it is there.
fn whole(request: &[u8]) -> Option<(String, String)> {
    let text = String::from_utf8_lossy(request);
    let (head, body) = text.split_once("\r\n\r\n")?;
    let length = head.to_ascii_lowercase();
    let length = length
        .lines()
        .find_map(|line| line.strip_prefix("content-length:"))?;
    let length: usize = length.trim().parse().ok()?;
    (body.len() >= length).then(|| (head.to_owned(), body.to_owned()))
}
