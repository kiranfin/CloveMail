//! Hands one finished mail to Microsoft Graph, for accounts whose server for sending refuses
//! the login. Graph takes the whole mail in one request and files it in the sent folder
//! itself. As over SMTP, what matters is whether it may have the mail when the line breaks.

use std::{iter, time::Duration};

use clove_core::compose::{Event, Failure};
use secrecy::{ExposeSecret, SecretString};
use tokio::task;
use ureq::{
    Agent, Timeout,
    tls::{RootCerts, TlsConfig},
};

use super::deliver::Delivery;
use crate::connect::provider as cryptography;

/// The largest mail. Graph takes requests of 4 MB, and base64 adds a third.
pub(super) const LIMIT: u64 = 3_000_000;
/// The slowest line that is still waited for, in bytes per second.
const SLOWEST: usize = 20_000;

/// Tries once to send `mail`, which names all its recipients, through the Graph at `api`.
pub(super) async fn deliver(
    api: &str,
    token: SecretString,
    mail: Vec<u8>,
    patience: Duration,
) -> Delivery {
    let mut delivery = Delivery::from(Event::Refused(Failure::TooLarge));
    if mail.len() as u64 <= LIMIT {
        let address = format!("{api}/me/sendMail");
        let posted = task::spawn_blocking(move || post(&address, &token, &mail, patience));
        // A task that died may have sent the request.
        delivery = posted.await.unwrap_or(Event::NoAnswer).into();
    }
    delivery.limit = Some(LIMIT);
    delivery
}

fn post(address: &str, token: &SecretString, mail: &[u8], patience: Duration) -> Event {
    let slow = Duration::from_secs(u64::try_from(mail.len() / SLOWEST).unwrap_or(u64::MAX));
    let request = agent(patience.saturating_add(slow))
        .post(address)
        .header("Authorization", format!("Bearer {}", token.expose_secret()))
        // How Graph is told that this is a whole mail and not JSON.
        .header("Content-Type", "text/plain");
    match request.send(base64(mail)) {
        Ok(answer) => answered(answer.status().as_u16()),
        Err(error) => {
            tracing::info!(%error, "no answer of Graph");
            broken(&error)
        }
    }
}

fn agent(patience: Duration) -> Agent {
    let tls = TlsConfig::builder()
        .root_certs(RootCerts::PlatformVerifier)
        .unversioned_rustls_crypto_provider(cryptography())
        .build();
    Agent::config_builder()
        .tls_config(tls)
        // The fake Graph of the tests speaks plain HTTP on this PC.
        .https_only(cfg!(not(test)))
        .http_status_as_error(false)
        .max_redirects(0)
        .max_redirects_will_error(false)
        .timeout_global(Some(patience))
        .build()
        .into()
}

fn answered(status: u16) -> Event {
    match status {
        202 => Event::Accepted,
        401 => Event::Refused(Failure::Login),
        403 => Event::Refused(Failure::Permission),
        413 => Event::Refused(Failure::TooLarge),
        // Too many requests, or not there for now: nothing was taken.
        429 | 503 => Event::NotTaken,
        400..500 => Event::Refused(Failure::Refused),
        // Something broke on the way, after the mail was handed over.
        _ => Event::NoAnswer,
    }
}

/// Only an error from before a line stood says for certain that nothing went out.
fn broken(error: &ureq::Error) -> Event {
    match error {
        ureq::Error::HostNotFound
        | ureq::Error::ConnectionFailed
        | ureq::Error::Timeout(Timeout::Resolve | Timeout::Connect) => Event::NotTaken,
        ureq::Error::Io(io) if io.kind() == std::io::ErrorKind::ConnectionRefused => {
            Event::NotTaken
        }
        ureq::Error::Tls(_) | ureq::Error::Rustls(_) => Event::Refused(Failure::Insecure),
        _ => Event::NoAnswer,
    }
}

/// The standard base64 with padding.
fn base64(bytes: &[u8]) -> String {
    const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let mut three = [0; 3];
        three[..group.len()].copy_from_slice(group);
        let all = u32::from_be_bytes([0, three[0], three[1], three[2]]);
        let signs = [18, 12, 6, 0].map(|shift| SIGNS[(all >> shift) as usize & 63]);
        let used = signs.into_iter().take(group.len() + 1).map(char::from);
        out.extend(used.chain(iter::repeat_n('=', 3 - group.len())));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_is_the_usual_one() {
        for (bytes, encoded) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(bytes.as_bytes()), encoded);
        }
    }

    #[test]
    fn only_an_answer_that_says_so_means_nothing_was_taken() {
        assert_eq!(answered(202), Event::Accepted);
        assert_eq!(answered(429), Event::NotTaken);
        assert_eq!(answered(400), Event::Refused(Failure::Refused));
        for unsure in [200, 500, 502, 504] {
            assert_eq!(answered(unsure), Event::NoAnswer, "{unsure}");
        }
    }
}
