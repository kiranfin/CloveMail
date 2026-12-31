//! The thread that keeps the mails up to date and sends what was written while the app runs. It takes orders through a
//! channel and reports through another, so that the window never waits for a server.

use std::{
    cell::Cell,
    collections::HashMap,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{Arc, atomic::AtomicBool},
    thread,
    time::Duration,
};

use clove_core::{
    compose::DraftId,
    mail::{Account, AccountId, FolderId, MessageKey},
    search::SearchQuery,
};
use clove_store::MailStore;
use tokio::{
    runtime,
    sync::{
        Notify,
        mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
        oneshot,
    },
    task::{JoinHandle, LocalSet, spawn_local},
};

use crate::{
    ConnectError, Connector, FolderEdit, Proof, Session, SyncError, folder_edit,
    follow::follow,
    judge::keep_judging,
    load, search,
    send::{DraftUpload, Senders, file, post},
    senses,
    slots::Slots,
    sweep,
};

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
    /// Up to date, but the server would not take so many of the user's changes. The mails
    /// are shown as it has them.
    Refused(usize),
    /// Up to date, but the mailbox has no room left, so that something could not be put there.
    Full,
    /// It stopped. Except after a rejected login it tries again by itself.
    Failed(SyncError),
    /// The folders or what is in one of them changed. It says nothing about the inbox, so
    /// it does not replace what was said before.
    FoldersChanged,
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
    /// Before the first quiet attempt after the PC woke up or a good line broke; it doubles
    /// from there.
    pub(crate) settle: Duration,
    /// How long a provider is given to file a sent mail by itself.
    pub(crate) filed: Duration,
    /// How often the folders that are not watched are looked through.
    pub(crate) sweep: Duration,
}

const PACE: Pace = Pace {
    poll: Duration::from_mins(5),
    idle: Duration::from_mins(10),
    retry: Duration::from_secs(30),
    settle: Duration::from_secs(3),
    filed: Duration::from_secs(10),
    sweep: Duration::from_mins(15),
};

/// Says once how the loading of one mail went.
pub type Loaded = oneshot::Receiver<Result<(), SyncError>>;
/// Brings a whole mail, or why there is none.
pub type Fetched = oneshot::Receiver<Result<Vec<u8>, SyncError>>;
/// Brings some files of a mail, or why there are none.
pub type FetchedFiles = oneshot::Receiver<Result<Vec<Vec<u8>>, SyncError>>;
/// Brings the mails a server found, or why it was not asked.
pub type Searched = oneshot::Receiver<Result<Vec<MessageKey>, SyncError>>;
/// Says once how the upload of a draft went.
pub type Uploading = oneshot::Receiver<Result<DraftUpload, SyncError>>;

enum Order {
    Watch(Box<Account>, Proof),
    Load(
        AccountId,
        MessageKey,
        oneshot::Sender<Result<(), SyncError>>,
    ),
    Files(
        AccountId,
        (MessageKey, Vec<u32>),
        oneshot::Sender<Result<Vec<Vec<u8>>, SyncError>>,
    ),
    Whole(
        AccountId,
        MessageKey,
        oneshot::Sender<Result<Vec<u8>, SyncError>>,
    ),
    Folder(AccountId, FolderId, oneshot::Sender<Result<(), SyncError>>),
    Search(
        AccountId,
        (SearchQuery, Arc<AtomicBool>),
        oneshot::Sender<Result<Vec<MessageKey>, SyncError>>,
    ),
    Push(AccountId),
    Edit(
        AccountId,
        FolderEdit,
        oneshot::Sender<Result<(), SyncError>>,
    ),
    Send,
    Upload(DraftId, oneshot::Sender<Result<DraftUpload, SyncError>>),
    Tidy,
    Forget(AccountId),
}

/// An account that is watched.
pub(crate) struct Watched {
    pub(crate) account: Account,
    pub(crate) proof: Proof,
    pub(crate) task: JoinHandle<()>,
    /// Ends its waiting, so that what the user did is sent at once.
    wake: Rc<Notify>,
    /// Why the watching ended for good, once it did.
    pub(crate) stopped: Rc<Cell<Option<ConnectError>>>,
}

/// Sends orders to the sync thread, which ends when this is dropped.
pub struct Syncer {
    orders: UnboundedSender<Order>,
    held_back: usize,
}

/// What every account's task works with.
pub(crate) struct Surroundings {
    pub(crate) database: PathBuf,
    /// `None` trusts what Windows trusts.
    pub(crate) connector: Option<Arc<Connector>>,
    pub(crate) pace: Pace,
    pub(crate) events: EventSender,
    pub(crate) slots: Slots,
    /// Told when the PC slept or changed its network.
    pub(crate) disturbed: Arc<Notify>,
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
            slots: Slots::default(),
            disturbed: Arc::default(),
        })
    }

    pub(crate) fn with(surroundings: Surroundings) -> Self {
        let (orders, taken) = unbounded_channel();
        // Here and not on the thread: what an earlier run left in the outbox has to be seen
        // to before the window can put anything new into it.
        let recovered =
            MailStore::open(surroundings.database()).and_then(|mut s| s.recover_outbox());
        let held_back = recovered
            .inspect_err(|error| tracing::warn!(%error, "nothing is sent: no outbox"))
            .ok();
        let sends = held_back.is_some();
        let started = thread::Builder::new()
            .name("sync".to_owned())
            .spawn(move || run(surroundings, taken, sends));
        if let Err(error) = started {
            tracing::warn!(%error, "no thread for the sync");
        }
        Self {
            orders,
            held_back: held_back.unwrap_or(0),
        }
    }

    /// How many mails waited when the app was closed, and are drafts again.
    #[must_use]
    pub fn held_back(&self) -> usize {
        self.held_back
    }

    /// Keeps the inbox of an account up to date from now on, replacing what was watched
    /// for it before.
    pub fn watch(&self, account: Account, proof: impl Into<Proof>) {
        self.order(Order::Watch(Box::new(account), proof.into()));
    }

    /// Fetches the content of one mail that was not loaded with the others, such as an old
    /// one. The answer says when it is in the database.
    #[must_use]
    pub fn load(&self, account: AccountId, key: MessageKey) -> Loaded {
        let (done, answer) = oneshot::channel();
        self.order(Order::Load(account, key, done));
        answer
    }

    /// Fetches the files in some parts of a mail.
    #[must_use]
    pub fn files(&self, account: AccountId, key: MessageKey, parts: Vec<u32>) -> FetchedFiles {
        let (done, answer) = oneshot::channel();
        self.order(Order::Files(account, (key, parts), done));
        answer
    }

    /// Fetches a mail as the server has it, to pass it on or to write on in it.
    #[must_use]
    pub fn whole(&self, account: AccountId, key: MessageKey) -> Fetched {
        let (done, answer) = oneshot::channel();
        self.order(Order::Whole(account, key, done));
        answer
    }

    /// Looks at one folder now: what waits for it is sent, and what is new there is
    /// loaded. For a folder that is opened, as only the inbox is watched.
    #[must_use]
    pub fn check_folder(&self, account: AccountId, folder: FolderId) -> Loaded {
        let (done, answer) = oneshot::channel();
        self.order(Order::Folder(account, folder, done));
        answer
    }

    /// Has the server of an account look for the words of `query`, also in the mails whose
    /// content is not on this PC. Setting `stop` says that the answer is not wanted any more.
    #[must_use]
    pub fn search(
        &self,
        account: AccountId,
        query: SearchQuery,
        stop: Arc<AtomicBool>,
    ) -> Searched {
        let (done, answer) = oneshot::channel();
        self.order(Order::Search(account, (query, stop), done));
        answer
    }

    /// Makes, renames or removes a folder. The answer says how it went.
    #[must_use]
    pub fn edit_folder(&self, account: AccountId, edit: FolderEdit) -> Loaded {
        let (done, answer) = oneshot::channel();
        self.order(Order::Edit(account, edit, done));
        answer
    }

    /// Says that changes wait in the database for the server of an account.
    pub fn push(&self, account: AccountId) {
        self.order(Order::Push(account));
    }

    /// Says that a mail was put into the outbox.
    pub fn send(&self) {
        self.order(Order::Send);
    }

    /// Replaces the server's copy of a draft with what is saved of it now.
    #[must_use]
    pub fn upload_draft(&self, draft: DraftId) -> Uploading {
        let (done, answer) = oneshot::channel();
        self.order(Order::Upload(draft, done));
        answer
    }

    /// Says that server copies of drafts wait in the database to be removed.
    pub fn tidy(&self) {
        self.order(Order::Tidy);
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

fn run(surroundings: Surroundings, orders: UnboundedReceiver<Order>, sends: bool) {
    let runtime = runtime::Builder::new_current_thread().enable_all().build();
    match runtime {
        // One thread for all accounts: they mostly wait, and the database needs no sharing.
        Ok(runtime) => {
            LocalSet::new().block_on(&runtime, obey(Rc::new(surroundings), orders, sends));
        }
        Err(error) => tracing::warn!(%error, "no runtime for the sync"),
    }
}

async fn obey(surroundings: Rc<Surroundings>, mut orders: UnboundedReceiver<Order>, sends: bool) {
    let mut watched: HashMap<AccountId, Watched> = HashMap::new();
    let senders = Rc::new(Senders::default());
    spawn_local(keep_judging(Rc::clone(&surroundings)));
    spawn_local(senses::feel(Arc::clone(&surroundings.disturbed)));
    if sends {
        spawn_local(post(Rc::clone(&surroundings), Rc::clone(&senders)));
        spawn_local(file(Rc::clone(&surroundings), Rc::clone(&senders)));
    }
    while let Some(order) = orders.recv().await {
        match order {
            Order::Watch(account, proof) => {
                watch(&surroundings, &senders, &mut watched, *account, proof);
            }
            // A change made before the watching started is sent by its first look.
            Order::Push(id) => {
                if let Some(one) = watched.get(&id) {
                    one.wake.notify_one();
                }
            }
            Order::Send => senders.wake(),
            Order::Upload(draft, done) => senders.upload(draft, done),
            Order::Tidy => senders.file(),
            Order::Forget(id) => {
                senders.forget(id);
                if let Some(old) = watched.remove(&id) {
                    old.task.abort();
                }
            }
            asked => beside_watching(&surroundings, &watched, asked),
        }
    }
}

/// Does what was asked of one account on a connection beside the one that watches it.
fn beside_watching(
    surroundings: &Rc<Surroundings>,
    watched: &HashMap<AccountId, Watched>,
    order: Order,
) {
    let around = Rc::clone(surroundings);
    match order {
        Order::Load(id, key, done) => {
            load::beside(watched.get(&id), done, |account, proof| {
                load::content(around, account, proof, key)
            });
        }
        Order::Files(id, which, done) => {
            load::beside(watched.get(&id), done, |account, proof| {
                load::files(around, account, proof, which)
            });
        }
        Order::Whole(id, key, done) => {
            load::beside(watched.get(&id), done, |account, proof| {
                load::whole(around, account, proof, key)
            });
        }
        Order::Folder(id, folder, done) => {
            load::beside(watched.get(&id), done, |account, proof| {
                sweep::check(around, account, proof, folder)
            });
        }
        Order::Search(id, wanted, done) => {
            load::beside(watched.get(&id), done, |account, proof| {
                search::run(around, account, proof, wanted)
            });
        }
        Order::Edit(id, edit, done) => {
            load::beside(watched.get(&id), done, |account, proof| {
                folder_edit::run(around, account, proof, edit)
            });
        }
        // The others are done where they arrive.
        _ => {}
    }
}

/// Follows the inbox of an account, in place of what was followed for it before.
fn watch(
    surroundings: &Rc<Surroundings>,
    senders: &Senders,
    watched: &mut HashMap<AccountId, Watched>,
    account: Account,
    proof: Proof,
) {
    senders.know(account.clone(), proof.clone());
    let wake = Rc::default();
    let stopped = Rc::default();
    let task = follow(
        Rc::clone(surroundings),
        account.clone(),
        proof.clone(),
        Rc::clone(&wake),
        Rc::clone(&stopped),
    );
    let new = Watched {
        task: spawn_local(task),
        account,
        proof,
        wake,
        stopped,
    };
    if let Some(old) = watched.insert(new.account.id, new) {
        old.task.abort();
    }
}

impl Surroundings {
    /// A logged in connection to the server of an account.
    pub(crate) async fn session(
        &self,
        account: &Account,
        proof: &Proof,
    ) -> Result<Session, ConnectError> {
        let connector = self.connector()?;
        let slot = self.slots.take(account.id).await?;
        let mut session = connector.connect(&account.settings, proof).await?;
        session.slot = Some(slot);
        Ok(session)
    }

    /// What connections are made with.
    pub(crate) fn connector(&self) -> Result<Arc<Connector>, ConnectError> {
        match &self.connector {
            Some(connector) => Ok(Arc::clone(connector)),
            None => Connector::new().map(Arc::new),
        }
    }

    pub(crate) fn database(&self) -> &Path {
        &self.database
    }

    pub(crate) fn report(&self, account: AccountId, state: SyncState) {
        // Nobody listens any more once the window is closed.
        let _ = self.events.send(SyncEvent { account, state });
    }
}

#[cfg(test)]
mod tests;
