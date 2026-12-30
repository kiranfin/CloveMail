//! A secured and logged in SMTP connection. As with IMAP, nothing is said about the user
//! before the line is encrypted and the server has proven who it is.

use std::{error::Error as StdError, io, net::Ipv4Addr, time::Duration};

use clove_core::mail::{AccountError, AccountSettings, Server, Tls};
use lettre::transport::smtp::{
    Error,
    authentication::{Credentials, DEFAULT_MECHANISMS, Mechanism},
    client::AsyncSmtpConnection,
    commands::Auth,
    extension::ClientId,
};
use secrecy::ExposeSecret;
use tokio::time;

use crate::{ConnectError, Connector, Proof, proof::Secret};

/// The name the app greets servers with. It says nothing about this PC.
pub(super) const fn hello() -> ClientId {
    ClientId::Ipv4(Ipv4Addr::LOCALHOST)
}

/// Connects to `server` and logs in as the user of the account.
///
/// # Errors
///
/// Says which step failed, see [`ConnectError`].
pub(super) async fn connect(
    connector: &Connector,
    account: &AccountSettings,
    server: &Server,
    proof: &Proof,
) -> Result<AsyncSmtpConnection, ConnectError> {
    checked(account, server)?;
    let patience = connector.patience();
    let attempt = async {
        let secret = proof.secret().await?;
        let mut line = open(connector, server, patience).await?;
        log_in(&mut line, &account.user, secret).await?;
        Ok(line)
    };
    let done = time::timeout(patience, attempt).await;
    done.map_err(|_| ConnectError::Timeout)?
}

async fn log_in(
    line: &mut AsyncSmtpConnection,
    user: &str,
    secret: Secret,
) -> Result<(), ConnectError> {
    let failed = |error: Error| login_failure(&error);
    let login = |secret: &str| Credentials::new(user.to_owned(), secret.to_owned());
    match secret {
        Secret::Password(password) => {
            let login = login(password.expose_secret());
            line.auth(DEFAULT_MECHANISMS, &login)
                .await
                .map_err(failed)?;
        }
        // By hand: lettre gives up with the wrong error when the server says why it refuses.
        Secret::Token(token) => {
            let login = login(token.expose_secret());
            let message = Auth::new(Mechanism::Xoauth2, login, None).map_err(failed)?;
            let answer = line.command(message).await.map_err(failed)?;
            if answer.has_code(334) {
                // The no only comes after an empty line.
                line.command("\r\n").await.map_err(failed)?;
                return Err(ConnectError::Rejected);
            }
        }
    }
    Ok(())
}

/// The same rules about names and ports as for IMAP, before anything is opened.
fn checked(account: &AccountSettings, server: &Server) -> Result<(), ConnectError> {
    let mut outgoing = account.clone();
    outgoing.server = server.clone();
    outgoing.check().map_err(ConnectError::Settings)
}

async fn open(
    connector: &Connector,
    server: &Server,
    patience: Duration,
) -> Result<AsyncSmtpConnection, ConnectError> {
    let tls = connector.sending_tls(&server.host)?;
    let at_once = (server.tls == Tls::Direct).then(|| tls.clone());
    let address = (server.host.as_str(), server.port);
    let name = hello();
    let opened = AsyncSmtpConnection::connect_tokio1(address, Some(patience), &name, at_once, None);
    let mut line = opened.await.map_err(|error| failure(&error))?;
    if server.tls == Tls::StartTls {
        if !line.can_starttls() {
            return Err(ConnectError::NoStartTls);
        }
        let secured = line.starttls(tls, &name).await;
        secured.map_err(|error| failure(&error))?;
    }
    Ok(line)
}

/// What a rejected `AUTH` means. Only a clear no is about the password.
fn login_failure(error: &Error) -> ConnectError {
    if error.is_permanent() {
        ConnectError::Rejected
    } else if error.is_client() {
        // No way to log in that both sides know.
        ConnectError::Settings(AccountError::User)
    } else {
        failure(error)
    }
}

/// What went wrong on the line. The text of the error is what the server said and is
/// dropped here.
fn failure(error: &Error) -> ConnectError {
    if error.status().is_some() {
        return ConnectError::Refused;
    }
    let mut cause: Option<&(dyn StdError + 'static)> = error.source();
    let mut kind = None;
    while let Some(one) = cause {
        let io = one.downcast_ref::<io::Error>();
        kind = kind.or(io.map(io::Error::kind));
        let tls = one.downcast_ref::<rustls::Error>().or_else(|| {
            io.and_then(io::Error::get_ref)
                .and_then(|inner| inner.downcast_ref())
        });
        match tls {
            Some(rustls::Error::InvalidCertificate(_)) => return ConnectError::Certificate,
            Some(_) => return ConnectError::Tls,
            None => cause = one.source(),
        }
    }
    match kind {
        Some(kind) if error.to_string().starts_with("Connection") => {
            ConnectError::Unreachable(kind)
        }
        _ => ConnectError::Lost,
    }
}
