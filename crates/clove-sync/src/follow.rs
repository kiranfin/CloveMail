//! The watching of one account: connect, look, wait, and start over after a failure.

use std::{
    convert::Infallible,
    rc::Rc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use clove_core::mail::Account;
use clove_store::MailStore;
use secrecy::SecretString;
use tokio::{sync::Notify, time};

use crate::{ConnectError, SyncError, SyncState, pass::pass, worker::Surroundings};

/// How often the wait after a failure doubles.
const DOUBLINGS: u32 = 4;

/// Watches one account for good, starting over after failures.
pub(crate) async fn follow(
    surroundings: Rc<Surroundings>,
    account: Account,
    password: SecretString,
    wake: Rc<Notify>,
) {
    let id = account.id;
    let mut failures = 0;
    loop {
        let looking = watch(&surroundings, &account, &password, &wake, &mut failures);
        let Err(error) = looking.await;
        tracing::warn!(account = id.0, %error, "the sync stopped");
        surroundings.report(id, SyncState::Failed(error));
        // Trying a wrong password again and again can lock the account.
        if error == SyncError::Connect(ConnectError::Rejected) {
            return;
        }
        let wait = surroundings.pace.retry * 2_u32.pow(failures.min(DOUBLINGS));
        failures += 1;
        wait_or_wake(wait, &wake).await;
    }
}

async fn wait_or_wake(at_most: Duration, wake: &Notify) {
    // Running out of time is as good as being woken.
    let _ = time::timeout(at_most, wake.notified()).await;
}

fn now() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |age| i64::try_from(age.as_secs()).unwrap_or(i64::MAX))
}

/// One connection, used until it fails.
async fn watch(
    surroundings: &Surroundings,
    account: &Account,
    password: &SecretString,
    wake: &Notify,
    failures: &mut u32,
) -> Result<Infallible, SyncError> {
    let id = account.id;
    surroundings.report(id, SyncState::Connecting);
    let mut store = MailStore::open(surroundings.database())?;
    let mut session = surroundings.session(account, password).await?;
    let idles = session.abilities().await?.idle;
    loop {
        let mut progress = |done, total| {
            surroundings.report(id, SyncState::Fetching { done, total });
        };
        let look = pass(&mut session, &mut store, id, now(), &mut progress).await?;
        let mails = look.mails;
        surroundings.report(id, SyncState::UpToDate { mails });
        if look.refused > 0 {
            surroundings.report(id, SyncState::Refused(look.refused));
        }
        *failures = 0;
        if idles {
            session
                .idle(surroundings.pace.idle, wake.notified())
                .await?;
        } else {
            wait_or_wake(surroundings.pace.poll, wake).await;
        }
    }
}
