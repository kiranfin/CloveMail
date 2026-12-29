//! The thread that keeps an inbox up to date, against the fake server.

use std::sync::{Arc, Mutex};

use clove_core::mail::Tls;

use super::*;
use crate::{
    fake_server::{self, Inbox, Mail, Mood, PASSWORD},
    testing::{Scratch, account, connector},
};

const SOON: Duration = Duration::from_millis(20);
const FOR_A_TEST: Duration = Duration::from_secs(10);

struct Running {
    inbox: Arc<Mutex<Inbox>>,
    syncer: Syncer,
    news: Events,
    account: Account,
    _scratch: Scratch,
}

/// Starts the thread on an account of the fake server, which has one mail.
async fn running(idles: bool, hang_up_on: Option<&'static str>, password: &str) -> Running {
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
    let syncer = Syncer::with(Surroundings {
        database: scratch.database(),
        connector: Some(connector(FOR_A_TEST)),
        pace: Pace {
            poll: SOON,
            idle: FOR_A_TEST,
            retry: SOON,
        },
        events,
    });
    syncer.watch(account.clone(), password.into());
    Running {
        inbox,
        syncer,
        news,
        account,
        _scratch: scratch,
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
async fn a_forgotten_account_is_left_alone() {
    let mut running = running(false, None, PASSWORD).await;
    running.until(mails(1)).await;

    running.syncer.forget(running.account.id);
    time::sleep(SOON * 10).await;
    while running.news.try_recv().is_ok() {}
    time::sleep(SOON * 10).await;

    assert!(running.news.try_recv().is_err());
}
