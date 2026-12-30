//! Logging in through the browser, for Microsoft, which wants no password: authorization code
//! flow with PKCE and a listener on this PC, and the renewal of what it yields.

mod exchange;
mod identity;
mod keeper;
mod listener;
mod login;
mod pending;

use thiserror::Error;

pub use keeper::TokenKeeper;
pub use login::{LOGIN_PATIENCE, Login, Tokens};
pub use pending::{PendingLogin, sign_in};

/// The provider of a login, and how this app is known to it.
#[derive(Clone)]
pub struct Provider {
    authorize: String,
    token: String,
    client_id: String,
    scopes: &'static [&'static str],
    /// Where Microsoft Graph is.
    pub(crate) graph: String,
    /// The login also asks to be allowed to send through Graph.
    with_graph: bool,
}

impl Provider {
    /// Outlook, Hotmail and Microsoft 365, for reading over IMAP and sending over SMTP.
    #[must_use]
    pub fn microsoft(client_id: &str) -> Self {
        const BASE: &str = "https://login.microsoftonline.com/common/oauth2/v2.0";
        Self {
            authorize: format!("{BASE}/authorize"),
            token: format!("{BASE}/token"),
            client_id: client_id.to_owned(),
            scopes: &[
                "https://outlook.office.com/IMAP.AccessAsUser.All",
                "https://outlook.office.com/SMTP.Send",
                "offline_access",
            ],
            graph: "https://graph.microsoft.com/v1.0".to_owned(),
            with_graph: false,
        }
    }

    /// The same, with a login that also asks to send through Graph. Only an account that
    /// needs it is asked for that.
    #[must_use]
    pub fn allowing_graph(mut self) -> Self {
        self.with_graph = true;
        self
    }
}

/// The right to send through Graph.
const GRAPH_SEND: &str = "https://graph.microsoft.com/Mail.Send";

/// Why a login through the browser did not end with one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum LoginError {
    /// No port of this PC could be listened on.
    #[error("no port of this PC could be listened on")]
    Port,
    /// Nobody finished the login in the browser.
    #[error("the login was not finished in time")]
    TimedOut,
    /// The user or the provider said no.
    #[error("the login was not allowed")]
    Denied,
    /// The provider could not be reached.
    #[error("the provider cannot be reached")]
    Offline,
    /// The provider did not give what was asked for.
    #[error("the provider refused the login")]
    Refused,
}

/// Why there is no token to log in with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum TokenError {
    /// The saved login is gone or no longer valid. Only a new login helps.
    #[error("the login has expired")]
    Expired,
    /// The provider could not be reached; trying again later can work.
    #[error("the provider cannot be reached")]
    Offline,
    /// The provider answered with something else than a token.
    #[error("the provider refused to renew the login")]
    Refused,
    /// The user has not allowed what was asked for.
    #[error("this was not allowed yet")]
    NotAllowed,
    /// Windows could not read or save the login.
    #[error("the Credential Manager failed")]
    Vault,
}

#[cfg(test)]
mod testing;
#[cfg(test)]
mod tests;
