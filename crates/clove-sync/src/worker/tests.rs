//! The thread that keeps an inbox up to date, against the fake server.

use std::sync::{Arc, Mutex};

use clove_core::mail::{Action, MessageKey, Tls};

use tokio::time;

use super::*;
use crate::{
    ConnectError, SyncError, TokenKeeper,
    fake_server::{self, Inbox, Mail, Mood, PASSWORD},
    slots::Slots,
    testing::{Scratch, account, connector},
};

const SOON: Duration = Duration::from_millis(20);
const FOR_A_TEST: Duration = Duration::from_secs(10);

struct Running {
    inbox: Arc<Mutex<Inbox>>,
    syncer: Syncer,
    news: Events,
    account: Account,
    scratch: Scratch,
    /// Told as if the PC had slept.
    disturbed: Arc<Notify>,
}

/// Starts the thread on an account of the fake server, which has one mail.
async fn running(
    idles: bool,
    hang_up_on: Option<&'static str>,
    proof: impl Into<Proof>,
) -> Running {
    let inbox = Inbox::shared();
    {
        let mut server = inbox.lock().unwrap();
        server.mails.push(Mail::new(1, "eins"));
        server.idles = idles;
        server.hang_up_on = hang_up_on;
    }
    let (port, _) = fake_server::start_with(Mood::Direct, Arc::clone(&inbox)).await;
    let scratch = Scratch::new();
    let settings = account(port, Tls::Direct);
    let id = scratch.store().add_account(&settings).unwrap();
    let account = Account { id, settings };
    let (events, news) = events();
    let disturbed = Arc::<Notify>::default();
    let syncer = Syncer::with(Surroundings {
        database: scratch.database(),
        connector: Some(Arc::new(connector(FOR_A_TEST))),
        pace: Pace {
            poll: SOON,
            idle: FOR_A_TEST,
            retry: SOON,
            settle: SOON,
            filed: SOON,
            sweep: Duration::from_mins(15),
        },
        events,
        slots: Slots::default(),
        disturbed: Arc::clone(&disturbed),
    });
    syncer.watch(account.clone(), proof);
    Running {
        inbox,
        syncer,
        news,
        account,
        scratch,
        disturbed,
    }
}

impl Running {
    /// Reads the news until `wanted` comes, and returns all that came.
    async fn until(&mut self, wanted: SyncState) -> Vec<SyncState> {
        let mut heard = Vec::new();
        loop {
            let next = time::timeout(FOR_A_TEST, self.news.recv()).await;
            let event = next.expect("news in time").expect("the thread runs");
            assert_eq!(event.account, self.account.id);
            heard.push(event.state);
            if event.state == wanted {
                return heard;
            }
        }
    }

    fn arrives(&self, uid: u32) {
        let mut server = self.inbox.lock().unwrap();
        server.mails.push(Mail::new(uid, "neu"));
    }
}

fn mails(mails: usize) -> SyncState {
    SyncState::UpToDate { mails }
}

#[tokio::test]
async fn a_new_mail_is_fetched_as_soon_as_the_server_tells_of_it() {
    let mut running = running(true, None, PASSWORD).await;
    let first = running.until(mails(1)).await;
    assert_eq!(first[0], SyncState::Connecting);
    assert!(first.contains(&SyncState::Fetching { done: 0, total: 1 }));

    running.arrives(2);

    running.until(mails(2)).await;
}

#[tokio::test]
async fn a_server_that_cannot_tell_is_asked_again_and_again() {
    let mut running = running(false, None, PASSWORD).await;
    running.until(mails(1)).await;

    running.arrives(2);

    running.until(mails(2)).await;
}

#[tokio::test]
async fn a_lost_connection_is_reported_and_made_again() {
    let mut running = running(true, Some("UID SEARCH"), PASSWORD).await;

    let heard = running.until(mails(1)).await;

    let lost = SyncState::Failed(ConnectError::Lost.into());
    assert!(heard.contains(&lost), "{heard:?}");
}

#[tokio::test]
async fn a_rejected_password_is_not_tried_again() {
    let mut running = running(true, None, "wrong").await;

    let rejected = SyncState::Failed(ConnectError::Rejected.into());
    running.until(rejected).await;
    time::sleep(SOON * 10).await;

    assert!(running.news.try_recv().is_err());
}

#[tokio::test]
async fn a_login_that_runs_out_shows_although_the_connection_stands() {
    let good = Duration::from_millis(500);
    let settings = account(993, Tls::Direct);
    let keeper = TokenKeeper::expiring(fake_server::TOKEN, good, settings);
    let mut running = running(false, None, Proof::Login(Arc::new(keeper))).await;
    running.until(mails(1)).await;

    let expired = SyncState::Failed(ConnectError::Expired.into());
    running.until(expired).await;
    time::sleep(SOON * 10).await;
    assert!(running.news.try_recv().is_err(), "it is not tried again");
    let loaded = running.syncer.load(running.account.id, MessageKey(1)).await;

    assert_eq!(loaded.unwrap(), Err(ConnectError::Expired.into()));
}

#[tokio::test]
async fn a_forgotten_account_is_left_alone() {
    let mut running = running(false, None, PASSWORD).await;
    running.until(mails(1)).await;

    running.syncer.forget(running.account.id);
    time::sleep(SOON * 10).await;
    while running.news.try_recv().is_ok() {}
    time::sleep(SOON * 10).await;

    assert!(running.news.try_recv().is_err());
}

#[tokio::test]
async fn an_old_mail_gets_its_content_when_it_is_asked_for() {
    let mut running = running(true, None, PASSWORD).await;
    running.until(mails(1)).await;
    let mut old = Mail::new(2, "alt");
    old.date = "01-Jan-2020 10:00:00 +0000".to_owned();
    running.inbox.lock().unwrap().mails.push(old);
    running.until(mails(2)).await;
    let store = running.scratch.store();
    let listed = store.inbox(i64::MAX).unwrap();
    let key = listed.last().unwrap().key;
    assert_eq!(store.body(key).unwrap(), None);

    let loaded = running.syncer.load(running.account.id, key).await;

    assert_eq!(loaded.unwrap(), Ok(()));
    let body = store.body(key).unwrap().unwrap();
    assert!(body.text.unwrap().contains("Hallo alt"));
}

#[tokio::test]
async fn nothing_is_loaded_with_a_password_that_was_rejected() {
    let mut running = running(true, None, "wrong").await;
    let rejected = SyncState::Failed(ConnectError::Rejected.into());
    running.until(rejected).await;
    time::sleep(SOON).await;

    let loaded = running.syncer.load(running.account.id, MessageKey(1)).await;

    assert_eq!(loaded.unwrap(), Err(ConnectError::Rejected.into()));
}

#[tokio::test]
async fn a_change_is_sent_without_waiting_for_news() {
    for idles in [true, false] {
        let mut running = running(idles, None, PASSWORD).await;
        running.until(mails(1)).await;
        let mut store = running.scratch.store();
        let key = store.inbox(i64::MAX).unwrap()[0].key;

        store.apply(key, Action::Trash).unwrap();
        running.syncer.push(running.account.id);

        running.until(mails(0)).await;
        assert_eq!(running.inbox.lock().unwrap().moved.len(), 1, "{idles}");
    }
}

#[tokio::test]
async fn a_file_is_fetched_from_the_server_when_it_is_saved() {
    let mut running = running(true, None, PASSWORD).await;
    running.until(mails(1)).await;
    let key = running.scratch.store().inbox(i64::MAX).unwrap()[0].key;
    let account = running.account.id;

    let body = running.syncer.files(account, key, vec![0]).await.unwrap();
    let none = running.syncer.files(account, key, vec![9]).await.unwrap();

    assert_eq!(body.unwrap(), [b"Hallo eins\r\n".to_vec()]);
    assert_eq!(none, Err(SyncError::Gone));
}

#[tokio::test]
async fn the_other_folders_are_read_beside_the_watched_inbox() {
    let mut running = running(true, None, PASSWORD).await;
    {
        let mut server = running.inbox.lock().unwrap();
        server.folders.push(("", "Rechnungen".to_owned()));
        let bills = vec![Mail::new(1, "Strom")];
        server.boxes.insert("Rechnungen".to_owned(), bills);
    }
    running.until(mails(1)).await;

    let store = running.scratch.store();
    let read = || {
        let folders = store.folders(running.account.id).unwrap();
        let bills = folders.iter().find(|folder| folder.name == "Rechnungen");
        bills.is_some_and(|folder| store.uids(folder.id).unwrap() == [1])
    };
    let waiting = async {
        while !read() {
            time::sleep(SOON).await;
        }
    };
    time::timeout(FOR_A_TEST, waiting)
        .await
        .expect("read in time");
}

#[tokio::test]
async fn an_opened_folder_is_looked_at_without_waiting_for_the_next_round() {
    let mut running = running(true, None, PASSWORD).await;
    {
        let mut server = running.inbox.lock().unwrap();
        server.folders.push(("", "Rechnungen".to_owned()));
    }
    running.until(mails(1)).await;
    // The list first, then what is in the folders.
    running.until(SyncState::FoldersChanged).await;
    running.until(SyncState::FoldersChanged).await;
    let store = running.scratch.store();
    let folders = store.folders(running.account.id).unwrap();
    let bills = folders.iter().find(|folder| folder.name == "Rechnungen");
    let bills = bills.expect("listed").id;
    {
        let mut server = running.inbox.lock().unwrap();
        let new = vec![Mail::new(1, "Strom")];
        server.boxes.insert("Rechnungen".to_owned(), new);
    }

    let answer = running.syncer.check_folder(running.account.id, bills);

    let answer = time::timeout(FOR_A_TEST, answer).await.expect("in time");
    assert_eq!(answer.expect("answered"), Ok(()));
    assert_eq!(store.uids(bills).unwrap(), [1]);
}

/// Whether anything was said that the user would read as an error.
fn failed(heard: &[SyncState]) -> bool {
    heard.iter().any(|s| matches!(s, SyncState::Failed(_)))
}

#[tokio::test]
async fn after_a_sleep_the_inbox_is_fetched_anew_without_an_error() {
    let mut running = running(true, None, PASSWORD).await;
    running.until(mails(1)).await;

    running.disturbed.notify_waiters();

    let mut heard = running.until(SyncState::Connecting).await;
    heard.extend(running.until(mails(1)).await);
    assert!(!failed(&heard), "{heard:?}");
}

#[tokio::test]
async fn a_good_line_that_breaks_is_made_anew_without_an_error() {
    let mut running = running(true, None, PASSWORD).await;
    running.until(mails(1)).await;
    // The list of folders and what is in them, so that only the watching is left.
    running.until(SyncState::FoldersChanged).await;
    running.until(SyncState::FoldersChanged).await;
    running.inbox.lock().unwrap().hang_up_on = Some("UID SEARCH");

    running.arrives(2);

    let heard = running.until(mails(2)).await;
    assert!(!failed(&heard), "{heard:?}");
    assert!(heard.contains(&SyncState::Connecting), "{heard:?}");
}

#[tokio::test]
async fn a_server_that_says_nothing_does_not_hold_up_another_address() {
    let mut running = running(true, None, PASSWORD).await;
    let (port, _) = fake_server::start(Mood::Silent).await;
    let settings = account(port, Tls::Direct);
    let id = running.scratch.store().add_account(&settings).unwrap();
    running.syncer.watch(Account { id, settings }, PASSWORD);

    running.arrives(2);

    let waiting = async {
        while let Some(event) = running.news.recv().await {
            if event.account == running.account.id && event.state == mails(2) {
                return true;
            }
        }
        false
    };
    assert_eq!(time::timeout(FOR_A_TEST / 2, waiting).await, Ok(true));
}
