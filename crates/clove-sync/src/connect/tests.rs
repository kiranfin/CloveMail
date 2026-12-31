//! Connecting and logging in, against the fake server.

use std::time::Instant;

use super::*;
use crate::{
    fake_server::{self, Mood, PASSWORD},
    testing::{self, account},
};

fn connector() -> Connector {
    testing::connector(Duration::from_secs(10))
}

async fn attempt(
    connector: &Connector,
    account: &AccountSettings,
    password: &str,
) -> Result<Session, ConnectError> {
    connector.connect(account, &password.into()).await
}

async fn failure_of(connector: &Connector, account: &AccountSettings) -> ConnectError {
    let result = attempt(connector, account, PASSWORD).await;
    result.err().expect("the attempt should fail")
}

#[tokio::test]
async fn the_right_password_logs_in_and_out() {
    let (port, heard) = fake_server::start(Mood::Direct).await;

    let session = attempt(&connector(), &account(port, Tls::Direct), PASSWORD).await;
    session.unwrap().logout().await.unwrap();

    let heard = heard.lock().unwrap();
    assert!(heard[0].1.starts_with("LOGIN "));
    assert_eq!(heard[1].1, "LOGOUT");
}

#[tokio::test]
async fn a_wrong_password_is_rejected_without_repeating_the_server() {
    let (port, _) = fake_server::start(Mood::Direct).await;

    let result = attempt(&connector(), &account(port, Tls::Direct), "wrong").await;
    let error = result.err().unwrap();

    assert_eq!(error, ConnectError::Rejected);
    assert!(!format!("{error} {error:?}").contains("example"));
}

#[tokio::test]
async fn a_password_with_a_line_break_sends_no_command() {
    let (port, heard) = fake_server::start(Mood::Direct).await;
    let account = account(port, Tls::Direct);

    let result = attempt(&connector(), &account, "a\r\nb LOGOUT").await;

    assert_eq!(result.err(), Some(ConnectError::Rejected));
    assert!(heard.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_certificate_windows_does_not_trust_gets_no_password() {
    let (port, heard) = fake_server::start(Mood::Direct).await;
    let windows = Connector::new().unwrap();

    let error = failure_of(&windows, &account(port, Tls::Direct)).await;

    assert_eq!(error, ConnectError::Certificate);
    assert!(heard.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_certificate_for_another_name_is_not_trusted() {
    let (port, heard) = fake_server::start(Mood::Direct).await;
    let mut account = account(port, Tls::Direct);
    account.server.host = "localhost".to_owned();

    let error = failure_of(&connector(), &account).await;

    assert_eq!(error, ConnectError::Certificate);
    assert!(heard.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_silent_server_runs_into_the_timeout() {
    let (port, _) = fake_server::start(Mood::Silent).await;
    let impatient = testing::connector(Duration::from_millis(200));
    let started = Instant::now();

    let error = failure_of(&impatient, &account(port, Tls::Direct)).await;

    assert_eq!(error, ConnectError::Timeout);
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[tokio::test]
async fn starttls_encrypts_before_the_password_is_sent() {
    let (port, heard) = fake_server::start(Mood::StartTls).await;

    let session = attempt(&connector(), &account(port, Tls::StartTls), PASSWORD).await;
    session.unwrap().logout().await.unwrap();

    let heard = heard.lock().unwrap();
    assert_eq!(heard[0], (false, "STARTTLS".to_owned()));
    assert!(heard[1].0 && heard[1].1.starts_with("LOGIN "));
}

#[tokio::test]
async fn without_starttls_nothing_is_told_to_the_server() {
    let (port, heard) = fake_server::start(Mood::NoStartTls).await;

    let error = failure_of(&connector(), &account(port, Tls::StartTls)).await;

    assert_eq!(error, ConnectError::NoStartTls);
    assert_eq!(*heard.lock().unwrap(), [(false, "STARTTLS".to_owned())]);
}

#[tokio::test]
async fn a_server_that_turns_the_client_away_is_named_as_such() {
    let (port, _) = fake_server::start(Mood::Goodbye).await;

    let error = failure_of(&connector(), &account(port, Tls::Direct)).await;

    assert_eq!(error, ConnectError::Refused);
}

#[tokio::test]
async fn a_port_without_encryption_is_not_spoken_to_in_plain_text() {
    let (port, heard) = fake_server::start(Mood::StartTls).await;

    let error = failure_of(&connector(), &account(port, Tls::Direct)).await;

    assert_eq!(error, ConnectError::Tls);
    assert!(
        !heard
            .lock()
            .unwrap()
            .iter()
            .any(|(_, c)| c.contains("LOGIN"))
    );
}

#[tokio::test]
async fn a_closed_port_cannot_be_reached() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);

    let error = failure_of(&connector(), &account(port, Tls::Direct)).await;

    assert!(matches!(error, ConnectError::Unreachable(_)), "{error:?}");
}

#[tokio::test]
async fn settings_that_cannot_connect_open_no_connection() {
    let error = failure_of(&connector(), &account(0, Tls::Direct)).await;

    assert_eq!(error, ConnectError::Settings(AccountError::Port));
}

/// Not a `tokio` test: `check` brings a runtime of its own, as the app has none.
#[test]
fn a_check_without_a_runtime_logs_in_and_out() {
    let (ready, port) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let runtime = runtime::Builder::new_current_thread().enable_all().build();
        runtime.unwrap().block_on(async {
            let (port, heard) = fake_server::start(Mood::Direct).await;
            ready.send((port, heard)).unwrap();
            std::future::pending::<()>().await;
        });
    });
    let (port, heard) = port.recv().unwrap();

    let checked = connector().check(&account(port, Tls::Direct), &PASSWORD.into());

    assert_eq!(checked, Ok(()));
    assert_eq!(heard.lock().unwrap()[1].1, "LOGOUT");
}

#[tokio::test]
async fn a_login_token_logs_in_with_xoauth2() {
    let (port, heard) = fake_server::start(Mood::Direct).await;
    let account = account(port, Tls::Direct);
    let proof = testing::login(fake_server::TOKEN);

    let session = connector().connect(&account, &proof).await;
    session.unwrap().logout().await.unwrap();

    let heard = heard.lock().unwrap();
    assert_eq!(heard[0].1, "AUTHENTICATE XOAUTH2");
    assert_eq!(heard[1].1, fake_server::BEARER);
}

#[tokio::test]
async fn a_refused_token_gets_the_empty_line_and_is_rejected_without_hanging() {
    let (port, heard) = fake_server::start(Mood::Direct).await;
    let account = account(port, Tls::Direct);

    let result = connector().connect(&account, &testing::login("old")).await;

    assert_eq!(result.err(), Some(ConnectError::Rejected));
    assert_eq!(heard.lock().unwrap().last().unwrap().1, "");
}

#[tokio::test]
async fn the_login_page_of_a_hotel_network_gets_no_password() {
    for tls in [Tls::Direct, Tls::StartTls] {
        let (port, heard) = fake_server::start(Mood::Portal).await;

        let error = failure_of(&connector(), &account(port, tls)).await;

        assert_eq!(error, ConnectError::Tls, "{tls:?}");
        let heard = heard.lock().unwrap();
        let secret = |told: &str| told.contains("LOGIN") || told.contains(PASSWORD);
        assert!(!heard.iter().any(|(_, told)| secret(told)), "{tls:?}");
    }
}
