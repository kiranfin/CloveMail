//! Keeps one account logged in: hands out its access token and renews it in time. The access
//! token only lives in memory, the refresh token in the Credential Manager.

use std::time::{Duration, Instant};

use clove_core::mail::AccountSettings;
use secrecy::SecretString;
use tokio::{sync::Mutex, task};

use super::{
    GRAPH_SEND, Provider, TokenError, Tokens,
    exchange::{self, Failure, Given},
};
use crate::{Vault, VaultError};

/// How long before its end an access token is replaced.
const AHEAD: Duration = Duration::from_mins(5);

/// An access token in memory.
struct Held {
    token: SecretString,
    renew: Instant,
    ends: Instant,
}

impl Held {
    fn new(token: SecretString, lasts: Duration, now: Instant) -> Self {
        Self {
            token,
            renew: now + lasts.saturating_sub(AHEAD),
            ends: now + lasts,
        }
    }
}

/// The login of one account. There is one per account and every connection asks it, so that
/// two never renew at the same time.
pub struct TokenKeeper {
    pub(super) provider: Provider,
    vault: Vault,
    account: AccountSettings,
    /// Both behind one lock, since both renewals replace the same refresh token.
    held: Mutex<Both>,
}

/// The access tokens for the mail servers and for Graph.
#[derive(Default)]
struct Both {
    mail: Option<Held>,
    graph: Option<Held>,
}

impl TokenKeeper {
    /// For an account that logged in before.
    #[must_use]
    pub fn new(provider: Provider, vault: Vault, account: AccountSettings) -> Self {
        Self {
            provider,
            vault,
            account,
            held: Mutex::default(),
        }
    }

    /// For a login that just finished, which is saved.
    ///
    /// # Errors
    ///
    /// If Windows cannot save it.
    pub fn after_login(
        provider: Provider,
        vault: Vault,
        account: AccountSettings,
        tokens: Tokens,
    ) -> Result<Self, VaultError> {
        vault.save_token(&account, &tokens.refresh)?;
        let held = Held::new(tokens.access, tokens.lasts, Instant::now());
        let mut keeper = Self::new(provider, vault, account);
        keeper.held = Mutex::new(Both {
            mail: Some(held),
            graph: None,
        });
        Ok(keeper)
    }

    /// Holds a token that does not run out during a test, so nothing is renewed.
    #[cfg(test)]
    pub(crate) fn holding(token: &str, account: AccountSettings) -> Self {
        Self::holding_both(token, None, Provider::microsoft("unused"), account)
    }

    /// The same with a token for Graph, at a provider of the test.
    #[cfg(test)]
    pub(crate) fn holding_both(
        token: &str,
        graph: Option<&str>,
        provider: Provider,
        account: AccountSettings,
    ) -> Self {
        let held = |token: &str| Held::new(token.into(), Duration::from_secs(3600), Instant::now());
        let vault = Vault::named("CloveMail-test-unused");
        let mut keeper = Self::new(provider, vault, account);
        keeper.held = Mutex::new(Both {
            mail: Some(held(token)),
            graph: graph.map(held),
        });
        keeper
    }

    /// Holds a token that is due for renewal after `good`. The test has no saved login, so
    /// the renewal finds that the login expired.
    #[cfg(test)]
    pub(crate) fn expiring(token: &str, good: Duration, account: AccountSettings) -> Self {
        let held = Held::new(token.into(), AHEAD + good, Instant::now());
        let vault = Vault::named("CloveMail-test-unused");
        let mut keeper = Self::new(Provider::microsoft("unused"), vault, account);
        keeper.held = Mutex::new(Both {
            mail: Some(held),
            graph: None,
        });
        keeper
    }

    /// Where Graph is for this account.
    pub(crate) fn graph_api(&self) -> &str {
        &self.provider.graph
    }

    /// The access token to log in with now.
    ///
    /// # Errors
    ///
    /// Says why there is none, see [`TokenError`].
    pub async fn access(&self) -> Result<SecretString, TokenError> {
        self.access_at(Instant::now()).await
    }

    pub(super) async fn access_at(&self, now: Instant) -> Result<SecretString, TokenError> {
        let mut held = self.held.lock().await;
        self.current(&mut held.mail, self.provider.scopes, now)
            .await
    }

    /// The access token to send through Graph with.
    ///
    /// # Errors
    ///
    /// Says why there is none. [`TokenError::NotAllowed`] if a login has to ask for it.
    pub async fn graph_access(&self) -> Result<SecretString, TokenError> {
        let mut held = self.held.lock().await;
        let scopes = &[GRAPH_SEND, "offline_access"];
        let token = self.current(&mut held.graph, scopes, Instant::now()).await;
        // Microsoft calls a missing agreement an invalid grant. A login that is gone
        // altogether shows with the mail servers.
        token.map_err(|error| match error {
            TokenError::Expired => TokenError::NotAllowed,
            other => other,
        })
    }

    /// The token in `held`, renewed for `scopes` if its end is near.
    async fn current(
        &self,
        held: &mut Option<Held>,
        scopes: &'static [&'static str],
        now: Instant,
    ) -> Result<SecretString, TokenError> {
        if let Some(held) = held.as_ref().filter(|held| now < held.renew) {
            return Ok(held.token.clone());
        }
        match self.renewed(scopes).await {
            Ok(given) => {
                let token = given.access.clone();
                *held = Some(Held::new(given.access, given.lasts, now));
                Ok(token)
            }
            // The old one still works for a few minutes, the next call tries again.
            Err(TokenError::Offline) => match held.as_ref().filter(|held| now < held.ends) {
                Some(held) => Ok(held.token.clone()),
                None => Err(TokenError::Offline),
            },
            Err(error) => Err(error),
        }
    }

    /// Asks the provider, and saves a new refresh token before anyone uses the access token.
    async fn renewed(&self, scopes: &'static [&'static str]) -> Result<Given, TokenError> {
        let saved = self.vault.load_token(&self.account);
        let refresh = saved.map_err(|_| TokenError::Vault)?;
        let refresh = refresh.ok_or(TokenError::Expired)?;
        let provider = self.provider.clone();
        let asked =
            task::spawn_blocking(move || exchange::renew(&provider, &refresh, scopes)).await;
        let given = asked
            .map_err(|_| TokenError::Refused)?
            .map_err(|failure| match failure {
                Failure::Expired => TokenError::Expired,
                Failure::Offline => TokenError::Offline,
                Failure::Refused => TokenError::Refused,
            })?;
        if let Some(new) = &given.refresh {
            let kept = self.vault.save_token(&self.account, new);
            kept.map_err(|_| TokenError::Vault)?;
        }
        Ok(given)
    }
}
