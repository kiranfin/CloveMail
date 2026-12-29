//! The thread that keeps the inboxes up to date while the app runs. It takes orders through a
//! channel and reports through another, so that the window never waits for a server.

use std::{
    collections::HashMap,
    convert::Infallible,
    path::{Path, PathBuf},
    rc::Rc,
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use clove_core::mail::{Account, AccountId, MessageKey};
use clove_store::MailStore;
use secrecy::SecretString;
use tokio::{
    runtime,
    sync::{
        mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
        oneshot,
    },
    task::{JoinHandle, LocalSet, spawn_local},
    time,
};

use crate::{ConnectError, Connector, Session, SyncError, load::fetch_one, pass::pass};

/// What the sync of an account is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncState {
    /// On the way to the server.
    Connecting,
    /// Loading mails: so many of so many.
    Fetching {
        /// Loaded already.
        done: usize,
        /// In all.
        total: usize,
    },
    /// The local inbox is like the server's.
    UpToDate {
        /// How many mails it has.
        mails: usize,
    },
    /// It stopped. Except after a rejected login it tries again by itself.
    Failed(SyncError),
}

/// News about one account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncEvent {
    /// Which account.
    pub account: AccountId,
    /// What is going on with it.
    pub state: SyncState,
}

/// Where the news arrive.
pub type Events = UnboundedReceiver<SyncEvent>;
/// Where the news are put in.
pub type EventSender = UnboundedSender<SyncEvent>;

/// The channel for the news.
#[must_use]
pub fn events() -> (EventSender, Events) {
    unbounded_channel()
}

/// How long to wait between looks.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Pace {
    /// Where the server cannot tell of news.
    pub(crate) poll: Duration,
    /// Where it can, the longest to rely on that.
    pub(crate) idle: Duration,
    /// Before the first new attempt after a failure; it doubles from there.
    pub(crate) retry: Duration,
}

const PACE: Pace = Pace {
    poll: Duration::from_mins(5),
    idle: Duration::from_mins(10),
    retry: Duration::from_secs(30),
};

/// How often the wait after a failure doubles.
const DOUBLINGS: u32 = 4;

/// Says once how the loading of one mail went.
pub type Loaded = oneshot::Receiver<Result<(), SyncError>>;

enum Order {
    Watch(Box<Account>, SecretString),
    Load(
        AccountId,
        MessageKey,
        oneshot::Sender<Result<(), SyncError>>,
    ),
    Forget(AccountId),
}

/// An account that is watched.
pub(crate) struct Watched {
    pub(crate) account: Account,
    pub(crate) password: SecretString,
    pub(crate) task: JoinHandle<()>,
}

/// Sends orders to the sync thread, which ends when this is dropped.
pub struct Syncer {
    orders: UnboundedSender<Order>,
}

/// What every account's task works with.
pub(crate) struct Surroundings {
    database: PathBuf,
    /// `None` trusts what Windows trusts.
    connector: Option<Connector>,
    pace: Pace,
    events: EventSender,
}

impl Syncer {
    /// Starts the thread on the database, which reports to `events`.
    #[must_use]
    pub fn start(database: PathBuf, events: EventSender) -> Self {
        Self::with(Surroundings {
            database,
            connector: None,
            pace: PACE,
            events,
        })
    }

    fn with(surroundings: Surroundings) -> Self {
        let (orders, taken) = unbounded_channel();
        let started = thread::Builder::new()
            .name("sync".to_owned())
            .spawn(move || run(surroundings, taken));
        if let Err(error) = started {
            tracing::warn!(%error, "no thread for the sync");
        }
        Self { orders }
    }

    /// Keeps the inbox of an account up to date from now on, replacing what was watched
    /// for it before.
    pub fn watch(&self, account: Account, password: SecretString) {
        self.order(Order::Watch(Box::new(account), password));
    }

    /// Fetches the content of one mail that was not loaded with the others, such as an old
    /// one. The answer says when it is in the database.
    #[must_use]
    pub fn load(&self, account: AccountId, key: MessageKey) -> Loaded {
        let (done, answer) = oneshot::channel();
        self.order(Order::Load(account, key, done));
        answer
    }

    /// Stops watching an account.
    pub fn forget(&self, account: AccountId) {
        self.order(Order::Forget(account));
    }

    fn order(&self, order: Order) {
        if self.orders.send(order).is_err() {
            tracing::warn!("the sync thread is gone");
        }
    }
}

fn run(surroundings: Surroundings, orders: UnboundedReceiver<Order>) {
    let runtime = runtime::Builder::new_current_thread().enable_all().build();
    match runtime {
        // One thread for all accounts: they mostly wait, and the database needs no sharing.
        Ok(runtime) => LocalSet::new().block_on(&runtime, obey(Rc::new(surroundings), orders)),
        Err(error) => tracing::warn!(%error, "no runtime for the sync"),
    }
}

async fn obey(surroundings: Rc<Surroundings>, mut orders: UnboundedReceiver<Order>) {
    let mut watched: HashMap<AccountId, Watched> = HashMap::new();
    while let Some(order) = orders.recv().await {
        match order {
            Order::Watch(account, password) => {
                let task = follow(
                    Rc::clone(&surroundings),
                    (*account).clone(),
                    password.clone(),
                );
                let new = Watched {
                    task: spawn_local(task),
                    account: *account,
                    password,
                };
                if let Some(old) = watched.insert(new.account.id, new) {
                    old.task.abort();
                }
            }
            Order::Load(id, key, done) => fetch_one(&surroundings, watched.get(&id), key, done),
            Order::Forget(id) => {
                if let Some(old) = watched.remove(&id) {
                    old.task.abort();
                }
            }
        }
    }
}

impl Surroundings {
    /// A logged in connection to the server of an account.
    pub(crate) async fn session(
        &self,
        account: &Account,
        password: &SecretString,
    ) -> Result<Session, ConnectError> {
        let windows;
        let connector = if let Some(connector) = &self.connector {
            connector
        } else {
            windows = Connector::new()?;
            &windows
        };
        connector.connect(&account.settings, password).await
    }

    pub(crate) fn database(&self) -> &Path {
        &self.database
    }

    fn report(&self, account: AccountId, state: SyncState) {
        // Nobody listens any more once the window is closed.
        let _ = self.events.send(SyncEvent { account, state });
    }
}

/// Watches one account for good, starting over after failures.
async fn follow(surroundings: Rc<Surroundings>, account: Account, password: SecretString) {
    let id = account.id;
    let mut failures = 0;
    loop {
        let Err(error) = watch(&surroundings, &account, &password, &mut failures).await;
        tracing::warn!(account = id.0, %error, "the sync stopped");
        surroundings.report(id, SyncState::Failed(error));
        // Trying a wrong password again and again can lock the account.
        if error == SyncError::Connect(ConnectError::Rejected) {
            return;
        }
        let wait = surroundings.pace.retry * 2_u32.pow(failures.min(DOUBLINGS));
        failures += 1;
        time::sleep(wait).await;
    }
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
    failures: &mut u32,
) -> Result<Infallible, SyncError> {
    let id = account.id;
    surroundings.report(id, SyncState::Connecting);
    let mut store = MailStore::open(&surroundings.database)?;
    let mut session = surroundings.session(account, password).await?;
    let idles = session.can_idle().await?;
    loop {
        let mut progress = |done, total| {
            surroundings.report(id, SyncState::Fetching { done, total });
        };
        let mails = pass(&mut session, &mut store, id, now(), &mut progress).await?;
        surroundings.report(id, SyncState::UpToDate { mails });
        *failures = 0;
        if idles {
            session.idle(surroundings.pace.idle).await?;
        } else {
            time::sleep(surroundings.pace.poll).await;
        }
    }
}

#[cfg(test)]
mod tests;
