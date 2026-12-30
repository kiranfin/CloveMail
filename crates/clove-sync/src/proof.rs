//! What an account logs in with. The rest of the sync passes this along and does not know
//! whether there is a password or a login through the browser behind it.

use std::{io, sync::Arc};

use secrecy::{ExposeSecret, SecretString};

use crate::{ConnectError, TokenError, TokenKeeper};

/// The proof of identity of one account.
#[derive(Clone)]
pub enum Proof {
    /// A password or app password.
    Password(SecretString),
    /// A login through the browser, shared by every connection of the account.
    Login(Arc<TokenKeeper>),
    /// The access token of a login that is only being tried and not saved yet.
    Token(SecretString),
}

impl From<SecretString> for Proof {
    fn from(password: SecretString) -> Self {
        Self::Password(password)
    }
}

#[cfg(test)]
impl From<&str> for Proof {
    fn from(password: &str) -> Self {
        Self::Password(password.into())
    }
}

/// What is said to a server, for one login.
pub(crate) enum Secret {
    Password(SecretString),
    Token(SecretString),
}

impl Proof {
    /// The secret for a login now. A token that runs out soon is renewed first.
    pub(crate) async fn secret(&self) -> Result<Secret, ConnectError> {
        match self {
            Self::Password(password) => Ok(Secret::Password(password.clone())),
            Self::Token(token) => Ok(Secret::Token(token.clone())),
            Self::Login(keeper) => match keeper.access().await {
                Ok(token) => Ok(Secret::Token(token)),
                Err(TokenError::Offline) => {
                    Err(ConnectError::Unreachable(io::ErrorKind::NetworkUnreachable))
                }
                Err(
                    TokenError::Expired
                    | TokenError::NotAllowed
                    | TokenError::Refused
                    | TokenError::Vault,
                ) => Err(ConnectError::Rejected),
            },
        }
    }
}

/// The one message of XOAUTH2, before it is encoded.
pub(crate) fn xoauth2(user: &str, token: &SecretString) -> String {
    format!(
        "user={user}\x01auth=Bearer {}\x01\x01",
        token.expose_secret()
    )
}
