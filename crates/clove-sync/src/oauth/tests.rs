//! Login and renewal against a provider inside the test program. The tests play the browser.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use clove_core::mail::Tls;
use oauth2::url::Url;
use secrecy::{ExposeSecret, SecretString};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

use super::{
    testing::{Asked, INVALID, TOKENS, provider},
    *,
};
use crate::{Vault, testing::account};

fn parameter(url: &str, name: &str) -> String {
    let url = Url::parse(url).unwrap();
    let found = url.query_pairs().find(|(n, _)| n == name);
    found.unwrap().1.into_owned()
}

/// Asks the listener of a login for `target`, as the browser would.
async fn browse(url: &str, target: &str) -> String {
    let redirect = Url::parse(&parameter(url, "redirect_uri")).unwrap();
    let port = redirect.port().unwrap();
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let request = format!("GET {target} HTTP/1.1\r\nHost: localhost\r\n\r\n");
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).await.unwrap();
    answer
}

async fn started(answer: (&'static str, &'static str)) -> (Login, String, Asked) {
    let (provider, asked) = provider(answer).await;
    let login = Login::start(provider, "jo@example.org", "Close <me>").await;
    let login = login.unwrap();
    let url = login.url().to_owned();
    (login, url, asked)
}

fn exposed(secret: &SecretString) -> &str {
    secret.expose_secret()
}

#[tokio::test]
async fn the_browser_is_sent_with_pkce_and_a_state() {
    let (_login, url, _) = started(TOKENS).await;

    assert_eq!(parameter(&url, "response_type"), "code");
    assert_eq!(parameter(&url, "code_challenge_method"), "S256");
    assert_eq!(parameter(&url, "login_hint"), "jo@example.org");
    assert!(parameter(&url, "state").len() > 15);
    assert!(parameter(&url, "scope").contains("offline_access"));
    assert!(parameter(&url, "redirect_uri").starts_with("http://localhost:"));
}

#[tokio::test]
async fn an_allowed_login_ends_with_tokens_and_a_plain_page() {
    let (login, url, asked) = started(TOKENS).await;
    let target = format!("/?code=abc&state={}", parameter(&url, "state"));

    let (tokens, page) = tokio::join!(login.finish(LOGIN_PATIENCE), browse(&url, &target));
    let tokens = tokens.unwrap();

    assert_eq!(exposed(&tokens.access), "access-1");
    assert_eq!(exposed(&tokens.refresh), "refresh-2");
    assert!(page.contains("Close &lt;me>") && !page.contains("abc"));
    let form = asked.lock().unwrap().join("");
    assert!(form.contains("code=abc") && form.contains("code_verifier="));
}

#[tokio::test]
async fn a_no_of_the_user_is_a_denial_and_nothing_is_asked() {
    let (login, url, asked) = started(TOKENS).await;
    let target = format!("/?error=access_denied&state={}", parameter(&url, "state"));

    let (tokens, _) = tokio::join!(login.finish(LOGIN_PATIENCE), browse(&url, &target));

    assert_eq!(tokens.err(), Some(LoginError::Denied));
    assert!(asked.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_wrong_state_or_path_is_turned_away_and_the_login_waits_on() {
    let (login, url, asked) = started(TOKENS).await;
    let state = parameter(&url, "state");
    let browser = async {
        let wrong = browse(&url, "/?code=evil&state=guessed").await;
        let path = browse(&url, &format!("/favicon.ico?state={state}&code=x")).await;
        let right = browse(&url, &format!("/?code=abc&state={state}")).await;
        [wrong, path, right]
    };

    let (tokens, answers) = tokio::join!(login.finish(LOGIN_PATIENCE), browser);

    assert!(tokens.is_ok());
    assert!(answers[0].starts_with("HTTP/1.1 404"));
    assert!(answers[1].starts_with("HTTP/1.1 404"));
    assert!(answers[2].starts_with("HTTP/1.1 200"));
    assert!(!asked.lock().unwrap().join("").contains("evil"));
}

#[tokio::test]
async fn the_port_closes_after_the_answer() {
    let (login, url, _) = started(TOKENS).await;
    let target = format!("/?code=abc&state={}", parameter(&url, "state"));
    let (tokens, _) = tokio::join!(login.finish(LOGIN_PATIENCE), browse(&url, &target));
    tokens.unwrap();

    let redirect = Url::parse(&parameter(&url, "redirect_uri")).unwrap();
    let second = TcpStream::connect(("127.0.0.1", redirect.port().unwrap())).await;

    assert!(second.is_err());
}

#[tokio::test]
async fn a_login_nobody_finishes_times_out() {
    let (login, _, _) = started(TOKENS).await;

    let tokens = login.finish(Duration::from_millis(50)).await;

    assert_eq!(tokens.err(), Some(LoginError::TimedOut));
}

/// A keeper with a saved refresh token, under a name of its own in the Credential Manager.
struct Saved {
    keeper: Arc<TokenKeeper>,
    vault: Vault,
    asked: Asked,
}

impl Saved {
    async fn new(name: &str, answer: (&'static str, &'static str)) -> Self {
        let (provider, asked) = provider(answer).await;
        let vault = Vault::named(&format!("CloveMail-test-{name}-{}", std::process::id()));
        let jo = account(993, Tls::Direct);
        vault.save_token(&jo, &"refresh-1".into()).unwrap();
        let keeper = Arc::new(TokenKeeper::new(provider, vault.clone(), jo));
        Self {
            keeper,
            vault,
            asked,
        }
    }

    fn saved(&self) -> String {
        let token = self.vault.load_token(&account(993, Tls::Direct)).unwrap();
        exposed(&token.unwrap()).to_owned()
    }

    fn times(&self) -> usize {
        self.asked.lock().unwrap().len()
    }
}

impl Drop for Saved {
    fn drop(&mut self) {
        let _ = self.vault.delete_token(&account(993, Tls::Direct));
    }
}

fn minutes(n: u64) -> Duration {
    Duration::from_secs(n * 60)
}

#[tokio::test]
async fn a_token_is_renewed_five_minutes_before_its_end_and_not_sooner() {
    let test = Saved::new("in-time", TOKENS).await;
    let start = Instant::now();

    test.keeper.access_at(start).await.unwrap();
    test.keeper.access_at(start + minutes(54)).await.unwrap();
    assert_eq!(test.times(), 1);
    assert_eq!(test.saved(), "refresh-2");

    test.keeper.access_at(start + minutes(56)).await.unwrap();
    assert_eq!(test.times(), 2);
    assert!(test.asked.lock().unwrap()[1].contains("refresh_token=refresh-2"));
}

#[tokio::test]
async fn connections_at_the_same_time_renew_once() {
    let test = Saved::new("at-once", TOKENS).await;

    let (one, two) = tokio::join!(test.keeper.access(), test.keeper.access());

    assert_eq!(exposed(&one.unwrap()), exposed(&two.unwrap()));
    assert_eq!(test.times(), 1);
}

#[tokio::test]
async fn a_refused_refresh_token_means_logging_in_again() {
    let test = Saved::new("refused", INVALID).await;

    let answer = test.keeper.access().await;

    assert_eq!(answer.err(), Some(TokenError::Expired));
    assert_eq!(test.saved(), "refresh-1");
}

#[tokio::test]
async fn without_a_network_the_login_stays() {
    let mut test = Saved::new("offline", TOKENS).await;
    let keeper = Arc::get_mut(&mut test.keeper).unwrap();
    // Nothing listens on the first port.
    keeper.provider.token = "http://127.0.0.1:1/token".to_owned();

    let answer = test.keeper.access().await;

    assert_eq!(answer.err(), Some(TokenError::Offline));
    assert_eq!(test.saved(), "refresh-1");
}

#[tokio::test]
async fn graph_that_was_never_agreed_to_is_not_an_expired_login() {
    let test = Saved::new("graph", INVALID).await;

    let answer = test.keeper.graph_access().await;

    assert_eq!(answer.err(), Some(TokenError::NotAllowed));
    assert!(test.asked.lock().unwrap()[0].contains("Mail.Send"));
}

#[tokio::test]
async fn a_request_without_end_to_the_login_port_is_turned_away() {
    let (login, url, _) = started(TOKENS).await;
    let state = parameter(&url, "state");
    let redirect = Url::parse(&parameter(&url, "redirect_uri")).unwrap();
    let browser = async {
        let port = redirect.port().unwrap();
        let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        let endless = format!("GET /?code={} HTTP/1.1\r\n", "x".repeat(20_000));
        // The listener may hang up before all of it is sent.
        let _ = stream.write_all(endless.as_bytes()).await;
        let mut answer = String::new();
        let _ = stream.read_to_string(&mut answer).await;
        let right = browse(&url, &format!("/?code=abc&state={state}")).await;
        [answer, right]
    };

    let (tokens, answers) = tokio::join!(login.finish(LOGIN_PATIENCE), browser);

    assert!(tokens.is_ok());
    assert!(!answers[0].contains("200 OK"));
    assert!(answers[1].starts_with("HTTP/1.1 200"));
}

#[tokio::test]
async fn an_answer_of_the_provider_without_end_is_not_taken() {
    let body = format!(
        r#"{{"access_token":"{}","token_type":"Bearer"}}"#,
        "a".repeat(100_000)
    );
    let (login, url, _) = started(("200 OK", body.leak())).await;
    let target = format!("/?code=abc&state={}", parameter(&url, "state"));

    let (tokens, _) = tokio::join!(login.finish(LOGIN_PATIENCE), browse(&url, &target));

    assert!(tokens.is_err());
}
