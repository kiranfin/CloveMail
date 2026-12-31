//! The watching of one account: connect, look, wait, and start over after a failure.

use std::{
    cell::Cell,
    convert::Infallible,
    rc::Rc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use clove_core::mail::{Account, AccountId};
use clove_store::MailStore;
use tokio::{
    sync::Notify,
    task::{JoinHandle, spawn_local},
    time,
};

use crate::{
    ConnectError, Proof, Session, SyncError, SyncState,
    pass::{others, pass},
    sweep::keep_sweeping,
    worker::Surroundings,
};

/// How often the wait after a failure doubles.
const DOUBLINGS: u32 = 4;

/// Watches one account for good, starting over after failures. Where only the user can help,
/// it ends and leaves the reason in `stopped`.
pub(crate) async fn follow(
    surroundings: Rc<Surroundings>,
    account: Account,
    proof: Proof,
    wake: Rc<Notify>,
    stopped: Rc<Cell<Option<ConnectError>>>,
) {
    let id = account.id;
    let mut failures = 0;
    loop {
        let looking = watch(&surroundings, &account, &proof, &wake, &mut failures);
        let Err(error) = looking.await;
        tracing::warn!(account = id.0, %error, "the sync stopped");
        surroundings.report(id, SyncState::Failed(error));
        if let SyncError::Connect(error) = error
            && error.needs_user()
        {
            stopped.set(Some(error));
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

/// Looks at the inbox and says how it went, `refused` changes elsewhere included.
async fn look(
    surroundings: &Surroundings,
    session: &mut Session,
    store: &mut MailStore,
    id: AccountId,
    refused: usize,
) -> Result<(), SyncError> {
    let mut progress = |done, total| {
        surroundings.report(id, SyncState::Fetching { done, total });
    };
    let found = pass(session, store, id, now(), &mut progress).await?;
    let mails = found.mails;
    surroundings.report(id, SyncState::UpToDate { mails });
    let refused = refused + found.refused;
    if refused > 0 {
        surroundings.report(id, SyncState::Refused(refused));
    }
    Ok(())
}

/// A task that ends with the watching it runs beside.
struct Beside(JoinHandle<()>);

impl Drop for Beside {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// One connection, used until it fails.
async fn watch(
    surroundings: &Rc<Surroundings>,
    account: &Account,
    proof: &Proof,
    wake: &Notify,
    failures: &mut u32,
) -> Result<Infallible, SyncError> {
    let id = account.id;
    surroundings.report(id, SyncState::Connecting);
    let mut store = MailStore::open(surroundings.database())?;
    let mut session = surroundings.session(account, proof).await?;
    let idles = session.abilities().await?.idle;
    // The inbox first, so that it does not wait for the other folders.
    look(surroundings, &mut session, &mut store, id, 0).await?;
    // The other folders on a connection of their own, so that news of the inbox do not wait
    // for them. Only now, when the login is known to work.
    let sweeping = keep_sweeping(Rc::clone(surroundings), account.clone(), proof.clone());
    let _sweep = Beside(spawn_local(sweeping));
    loop {
        // A connection outlives its login. Asked here, so that a login that ran out shows
        // without waiting for the line to break. A good token is only handed out again.
        proof.secret().await?;
        let refused = others(&mut session, &mut store, id, now()).await?;
        // The inbox last: it stays open for the waiting, and nothing arrives unseen.
        look(surroundings, &mut session, &mut store, id, refused).await?;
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
