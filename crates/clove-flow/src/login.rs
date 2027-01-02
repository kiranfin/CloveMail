//! The try-out of a login before an address is saved.

use clove_core::mail::{AccountSettings, Server, SignIn};
use clove_sync::{ConnectError, Proof};

use crate::servers::Servers;

/// Logs in for receiving and, where `sending` names a server, for sending. May take long, so
/// it is not for the window thread.
///
/// # Errors
///
/// Says why there is no login, and whether it was the sending one.
pub fn try_login(
    servers: &dyn Servers,
    account: &AccountSettings,
    sending: Option<&Server>,
    proof: &Proof,
) -> Result<(), (ConnectError, bool)> {
    servers.check(account, proof).map_err(|e| (e, false))?;
    let Some(server) = sending else {
        return Ok(());
    };
    match servers.check_sending(account, server, proof) {
        // Such a Microsoft address sends through Graph instead, which the outbox switches
        // to with its first mail.
        Err(ConnectError::Rejected) if account.sign_in == SignIn::Microsoft => Ok(()),
        other => other.map_err(|e| (e, true)),
    }
}
