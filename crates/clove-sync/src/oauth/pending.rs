//! A login that runs beside the window: the listener needs a runtime of its own, and the
//! window only holds the address for the browser and waits for the outcome.

use std::{future::poll_fn, pin::pin, sync::mpsc, task::Poll, thread};

use tokio::{runtime, sync::oneshot};

use super::{LOGIN_PATIENCE, Login, LoginError, Provider, Tokens};

type Outcome = Result<Tokens, LoginError>;

/// A login that waits for the browser. Dropping it gives it up and closes the port.
pub struct PendingLogin {
    url: String,
    done: oneshot::Receiver<Outcome>,
    /// Its end is what tells the listener to stop.
    cancel: oneshot::Sender<()>,
}

impl PendingLogin {
    /// A login that ends with what is sent into the second half. Whoever runs one, and a
    /// test in its place, holds that half.
    #[must_use]
    pub fn new(url: String) -> (Self, oneshot::Sender<Outcome>) {
        let (answer, done) = oneshot::channel();
        let (cancel, _) = oneshot::channel();
        (Self { url, done, cancel }, answer)
    }

    /// The address the browser has to open.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Waits until the browser came back, or nobody did in time.
    ///
    /// # Errors
    ///
    /// Says why there are no tokens, see [`LoginError`].
    pub async fn finish(self) -> Outcome {
        // Held to the end: dropped, it would stop the login.
        let _cancel = self.cancel;
        self.done.await.unwrap_or(Err(LoginError::Refused))
    }
}

/// Starts a login on a thread of its own, see [`Login::start`].
///
/// # Errors
///
/// If no port is free, or the thread cannot be started.
pub fn sign_in(provider: Provider, address: &str, page: &str) -> Result<PendingLogin, LoginError> {
    let (address, page) = (address.to_owned(), page.to_owned());
    let (opened, url) = mpsc::channel();
    let (answer, done) = oneshot::channel();
    let (cancel, mut cancelled) = oneshot::channel::<()>();
    let run = move || {
        let runtime = runtime::Builder::new_current_thread().enable_all().build();
        let Ok(runtime) = runtime else {
            return;
        };
        runtime.block_on(async {
            let login = match Login::start(provider, &address, &page).await {
                Ok(login) => login,
                Err(error) => {
                    // Nobody listens any more if the window is closing.
                    let _ = opened.send(Err(error));
                    return;
                }
            };
            let _ = opened.send(Ok(login.url().to_owned()));
            let mut finished = pin!(login.finish(LOGIN_PATIENCE));
            let outcome = poll_fn(|context| {
                if pin!(&mut cancelled).poll(context).is_ready() {
                    return Poll::Ready(None);
                }
                finished.as_mut().poll(context).map(Some)
            });
            if let Some(outcome) = outcome.await {
                let _ = answer.send(outcome);
            }
        });
    };
    let started = thread::Builder::new().name("login".to_owned()).spawn(run);
    started.map_err(|_| LoginError::Port)?;
    let url = url.recv().map_err(|_| LoginError::Port)??;
    Ok(PendingLogin { url, done, cancel })
}

#[cfg(test)]
mod tests {
    use std::{net::TcpStream, time::Duration};

    use oauth2::url::Url;

    use super::*;

    fn port(url: &str) -> u16 {
        let url = Url::parse(url).unwrap();
        let (_, redirect) = url
            .query_pairs()
            .find(|(n, _)| n == "redirect_uri")
            .unwrap();
        Url::parse(&redirect).unwrap().port().unwrap()
    }

    #[test]
    fn dropping_a_login_closes_its_port() {
        let provider = Provider::microsoft("client");
        let login = sign_in(provider, "jo@example.org", "done").unwrap();
        let port = port(login.url());
        assert!(TcpStream::connect(("127.0.0.1", port)).is_ok());

        drop(login);

        let closed = (0..50).any(|_| {
            thread::sleep(Duration::from_millis(20));
            TcpStream::connect(("127.0.0.1", port)).is_err()
        });
        assert!(closed);
    }
}
