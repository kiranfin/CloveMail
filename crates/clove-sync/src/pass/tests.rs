//! One look at the inbox, against the fake server.

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use clove_core::mail::{Message, Tls};

use super::*;
use crate::{
    ConnectError,
    fake_server::{self, Inbox, Mail, PASSWORD},
    testing::{Scratch, account, connector},
};

/// A server, a database and the account that joins them.
struct Setup {
    inbox: Arc<Mutex<Inbox>>,
    store: MailStore,
    account: AccountId,
    port: u16,
    _scratch: Scratch,
}

impl Setup {
    async fn new(mails: impl IntoIterator<Item = Mail>) -> Self {
        let inbox = Inbox::shared();
        inbox.lock().unwrap().mails.extend(mails);
        let (port, _) =
            fake_server::start_with(fake_server::Mood::Direct, Arc::clone(&inbox)).await;
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let account = store.add_account(&account(port, Tls::Direct)).unwrap();
        Self {
            inbox,
            store,
            account,
            port,
            _scratch: scratch,
        }
    }

    fn server(&self) -> std::sync::MutexGuard<'_, Inbox> {
        self.inbox.lock().unwrap()
    }

    /// Connects anew and looks once.
    async fn look(&mut self) -> Result<usize, SyncError> {
        let connector = connector(Duration::from_secs(10));
        let settings = account(self.port, Tls::Direct);
        let mut session = connector.connect(&settings, &PASSWORD.into()).await?;
        let now = jiff::Timestamp::now().as_second();
        pass(
            &mut session,
            &mut self.store,
            self.account,
            now,
            &mut |_, _| {},
        )
        .await
    }

    fn local(&self) -> Vec<Message> {
        let mails = self.store.inbox().unwrap().into_iter();
        let whole = mails.map(|mail| self.store.message(mail.key).unwrap());
        whole.map(Option::unwrap).collect()
    }

    fn subjects(&self) -> Vec<String> {
        let mails = self.local().into_iter();
        mails.map(|mail| mail.envelope.subject).collect()
    }
}

#[tokio::test]
async fn the_first_look_takes_all_headers_and_the_recent_contents() {
    let mut old = Mail::new(3, "alt");
    old.date = " 1-Jan-2020 10:00:00 +0100".to_owned();
    let mut read = Mail::new(5, "neu");
    read.seen = true;
    let mut setup = Setup::new([old, read]).await;

    assert_eq!(setup.look().await, Ok(2));

    let mails = setup.local();
    assert_eq!(setup.subjects(), ["neu", "alt"]);
    assert!(mails[0].flags.seen && !mails[1].flags.seen);
    assert_eq!(mails[0].preview, "Hallo neu");
    assert_eq!(mails[1].envelope.received, 1_577_869_200);
    assert!(setup.store.body(mails[0].key).unwrap().is_some());
    assert_eq!(setup.store.body(mails[1].key).unwrap(), None, "too old");
}

#[tokio::test]
async fn more_mails_than_one_batch_all_arrive() {
    let mails = (1..=450).map(|uid| {
        let mut mail = Mail::new(uid, "x");
        mail.date = "1-Jan-2020 10:00:00 +0000".to_owned();
        mail
    });
    let mut setup = Setup::new(mails).await;

    assert_eq!(setup.look().await, Ok(450));

    assert_eq!(setup.local().len(), 450);
}

#[tokio::test]
async fn new_changed_and_deleted_mails_are_taken_over() {
    let mut setup = Setup::new([Mail::new(1, "eins"), Mail::new(2, "zwei")]).await;
    setup.look().await.unwrap();

    {
        let mut server = setup.server();
        server.mails.remove(0);
        server.mails[0].seen = true;
        server.mails.push(Mail::new(3, "drei"));
    }
    assert_eq!(setup.look().await, Ok(2));

    assert_eq!(setup.subjects(), ["drei", "zwei"]);
    assert!(setup.local()[1].flags.seen);
}

#[tokio::test]
async fn an_emptied_inbox_empties_the_local_one() {
    let mut setup = Setup::new([Mail::new(1, "eins")]).await;
    setup.look().await.unwrap();

    setup.server().mails.clear();

    assert_eq!(setup.look().await, Ok(0));
    assert_eq!(setup.local().len(), 0);
}

#[tokio::test]
async fn a_new_numbering_on_the_server_starts_over() {
    let mut setup = Setup::new([Mail::new(1, "vorher")]).await;
    setup.look().await.unwrap();

    {
        let mut server = setup.server();
        server.uidvalidity = 2;
        server.mails = vec![Mail::new(1, "nachher")];
    }
    setup.look().await.unwrap();

    assert_eq!(setup.subjects(), ["nachher"]);
}

#[tokio::test]
async fn a_line_that_drops_never_costs_local_mails() {
    let mut setup = Setup::new([Mail::new(1, "eins")]).await;
    setup.look().await.unwrap();

    for command in ["UID SEARCH", "UID FETCH 1:*", "EXAMINE"] {
        setup.server().hang_up_on = Some(command);

        let looked = setup.look().await;

        assert_eq!(looked, Err(ConnectError::Lost.into()), "{command}");
        assert_eq!(setup.subjects(), ["eins"], "{command}");
    }
}

#[tokio::test]
async fn what_broke_off_is_loaded_the_next_time() {
    let mut setup = Setup::new([Mail::new(1, "eins")]).await;
    setup.server().hang_up_on = Some("UID FETCH 1 (UID BODY");
    assert!(setup.look().await.is_err());
    assert_eq!(setup.local()[0].preview, "");

    setup.look().await.unwrap();

    assert_eq!(setup.local()[0].preview, "Hallo eins");
}
