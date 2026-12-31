//! One login through the browser, from the address to open to the tokens that come of it.

use std::time::Duration;

use oauth2::{CsrfToken, PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, Scope};
use secrecy::SecretString;
use tokio::{task, time};

use super::{
    GRAPH_SEND, LoginError, Provider,
    exchange::{self, Failure},
    listener::Door,
};

/// How long a user has to finish the login in the browser.
pub const LOGIN_PATIENCE: Duration = Duration::from_mins(5);

/// What a finished login yields.
#[derive(Clone)]
pub struct Tokens {
    pub(super) access: SecretString,
    pub(super) refresh: SecretString,
    pub(super) lasts: Duration,
    account: Option<String>,
}

impl Tokens {
    /// Tokens as a login yields them.
    #[must_use]
    pub fn new(access: SecretString, refresh: SecretString, lasts: Duration) -> Self {
        Self {
            access,
            refresh,
            lasts,
            account: None,
        }
    }

    /// The same, saying who signed in.
    #[must_use]
    pub fn signed_in_as(mut self, account: &str) -> Self {
        self.account = Some(account.to_owned());
        self
    }

    /// Who signed in, as the provider says. Untrusted text, only to be shown.
    #[must_use]
    pub fn account(&self) -> Option<&str> {
        self.account.as_deref()
    }

    /// The token to try the account with before it is saved.
    #[must_use]
    pub fn access(&self) -> &SecretString {
        &self.access
    }
}

/// A login that waits for the browser. Dropping it gives it up and closes the port.
pub struct Login {
    provider: Provider,
    door: Door,
    url: String,
    redirect: String,
    state: String,
    verifier: PkceCodeVerifier,
    page: String,
}

impl Login {
    /// Opens the port and makes the address for the browser, with `address` filled in for
    /// the user. `page` is the sentence the browser shows afterwards.
    ///
    /// # Errors
    ///
    /// If no port is free, or an address of the provider cannot be used.
    pub async fn start(provider: Provider, address: &str, page: &str) -> Result<Self, LoginError> {
        let door = Door::open().await.map_err(|_| LoginError::Port)?;
        // The name Microsoft knows from the registration, with any port.
        let redirect = format!("http://localhost:{}", door.port);
        let back = RedirectUrl::new(redirect.clone()).map_err(|_| LoginError::Refused)?;
        let client = exchange::client(&provider).ok_or(LoginError::Refused)?;
        let client = client.set_redirect_uri(back);
        let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
        let scopes = provider.scopes.iter().map(|s| Scope::new((*s).to_owned()));
        let asked = client
            .authorize_url(CsrfToken::new_random)
            .add_scopes(scopes)
            // To be told who signed in, when it was not the address typed.
            .add_scopes(["openid", "email", "profile"].map(|s| Scope::new(s.to_owned())))
            .set_pkce_challenge(challenge)
            .add_extra_param("login_hint", address)
            // Or the browser takes whoever is signed in there.
            .add_extra_param("prompt", "select_account");
        let graph = provider.with_graph.then_some(GRAPH_SEND);
        let graph = graph.map(|scope| Scope::new(scope.to_owned()));
        let (url, state) = asked.add_scopes(graph).url();
        Ok(Self {
            url: url.into(),
            state: state.into_secret(),
            page: page.to_owned(),
            provider,
            door,
            redirect,
            verifier,
        })
    }

    /// The address the browser has to open.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Waits for the browser and trades its answer for tokens.
    ///
    /// # Errors
    ///
    /// Says why there are none, see [`LoginError`].
    pub async fn finish(self, patience: Duration) -> Result<Tokens, LoginError> {
        let waiting = self.door.wait(&self.state, &self.page);
        let code = time::timeout(patience, waiting).await;
        let code = code.map_err(|_| LoginError::TimedOut)??;
        let (provider, verifier, redirect) = (self.provider, self.verifier, self.redirect);
        let trade = move || exchange::code(&provider, code, verifier, redirect);
        let given = task::spawn_blocking(trade).await;
        let given = given
            .map_err(|_| LoginError::Refused)?
            .map_err(|failure| match failure {
                Failure::Offline => LoginError::Offline,
                Failure::Expired | Failure::Refused => LoginError::Refused,
            })?;
        Ok(Tokens {
            access: given.access,
            // Without one the login would be over within the hour.
            refresh: given.refresh.ok_or(LoginError::Refused)?,
            lasts: given.lasts,
            account: given.account,
        })
    }
}
