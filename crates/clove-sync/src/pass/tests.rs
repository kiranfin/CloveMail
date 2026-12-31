//! One look at the inbox, against the fake server.

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use clove_core::mail::{Action, Message, Tls};

use clove_core::mail::FolderRole;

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
        self.take_look().await.map(|look| look.mails)
    }

    async fn take_look(&mut self) -> Result<Look, SyncError> {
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
        let mails = self.store.inbox(i64::MAX).unwrap().into_iter();
        let whole = mails.map(|mail| self.store.message(mail.key).unwrap());
        whole.map(Option::unwrap).collect()
    }

    /// Does with the mail of this subject what the user would.
    fn does(&mut self, subject: &str, action: Action) {
        let mut mails = self.local().into_iter();
        let mail = mails.find(|mail| mail.envelope.subject == subject).unwrap();
        self.store.apply(mail.key, action).unwrap();
    }

    fn waiting(&mut self) -> usize {
        let folder = self.store.folder(self.account, FolderRole::Inbox, "INBOX");
        let folder = folder.unwrap().id;
        self.store.pending_actions(folder).unwrap().len()
    }

    fn moved(&self) -> Vec<(String, u32)> {
        let server = self.server();
        let moved = server.moved.iter();
        moved
            .map(|(folder, mail)| (folder.clone(), mail.uid))
            .collect()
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

#[tokio::test]
async fn what_the_user_did_reaches_the_server() {
    let mails = [
        Mail::new(1, "eins"),
        Mail::new(2, "zwei"),
        Mail::new(3, "drei"),
    ];
    let mut setup = Setup::new(mails).await;
    setup.look().await.unwrap();

    setup.does("eins", Action::Trash);
    setup.does("zwei", Action::Archive);
    setup.does("drei", Action::SetSeen(true));
    assert_eq!(setup.look().await, Ok(1));

    let moved = setup.moved();
    assert_eq!(
        moved,
        [("Papierkorb".to_owned(), 1), ("Archiv".to_owned(), 2)]
    );
    assert!(setup.server().mails[0].seen);
    assert_eq!(setup.subjects(), ["drei"]);
    assert_eq!(setup.waiting(), 0);
}

#[tokio::test]
async fn a_change_waits_while_the_line_is_down() {
    let mut setup = Setup::new([Mail::new(1, "eins")]).await;
    setup.look().await.unwrap();
    setup.does("eins", Action::Trash);

    setup.server().hang_up_on = Some("UID MOVE");
    assert_eq!(setup.look().await, Err(ConnectError::Lost.into()));
    assert_eq!(setup.waiting(), 1);
    assert_eq!(setup.local().len(), 0);

    assert_eq!(setup.look().await, Ok(0));
    assert_eq!(setup.moved().len(), 1);
    assert_eq!(setup.waiting(), 0);
}

#[tokio::test]
async fn a_refused_change_is_dropped_and_the_mail_comes_back() {
    let mut setup = Setup::new([Mail::new(1, "eins")]).await;
    setup.look().await.unwrap();
    setup.does("eins", Action::Trash);
    setup.server().refuses = Some("UID MOVE");

    let look = setup.take_look().await.unwrap();

    assert_eq!((look.mails, look.turned.refused), (1, 1));
    assert_eq!(setup.subjects(), ["eins"]);
    assert_eq!(setup.waiting(), 0);
}

#[tokio::test]
async fn a_server_without_move_gets_a_copy_and_loses_only_that_original() {
    for uidplus in [true, false] {
        let mut left = Mail::new(2, "zwei");
        left.deleted = true;
        let mut setup = Setup::new([Mail::new(1, "eins"), left]).await;
        {
            let mut server = setup.server();
            server.moves = false;
            server.uidplus = uidplus;
        }
        setup.look().await.unwrap();
        setup.does("eins", Action::Trash);

        assert_eq!(setup.look().await, Ok(0), "{uidplus}");

        assert_eq!(setup.moved(), [("Papierkorb".to_owned(), 1)]);
        let kept = if uidplus { 1 } else { 2 };
        assert_eq!(setup.server().mails.len(), kept, "{uidplus}");
    }
}

#[tokio::test]
async fn sent_mails_and_drafts_are_taken_over_where_there_are_folders_for_them() {
    let mut setup = Setup::new([Mail::new(1, "eins")]).await;
    let mut old = Mail::new(1, "alt");
    old.date = "01-Jan-2020 10:00:00 +0000".to_owned();
    {
        let mut server = setup.server();
        server.folders.push(("\\Sent", "Gesendet".to_owned()));
        server
            .boxes
            .insert("Gesendet".to_owned(), vec![old.clone()]);
        server.boxes.insert("Drafts".to_owned(), vec![old]);
    }
    let settings = account(setup.port, Tls::Direct);
    let connector = connector(Duration::from_secs(10));
    let mut session = connector
        .connect(&settings, &PASSWORD.into())
        .await
        .unwrap();
    let now = jiff::Timestamp::now().as_second();

    let refused = others(&mut session, &mut setup.store, setup.account, now).await;

    assert_eq!(refused, Ok(Turned::default()));
    let sent = setup
        .store
        .folder(setup.account, FolderRole::Sent, "Gesendet");
    assert_eq!(setup.store.uids(sent.unwrap().id).unwrap(), [1]);
    assert_eq!(setup.local().len(), 0, "the inbox is not touched");
    // The server names no drafts folder here, so none is looked at or made.
    assert_eq!(setup.server().folders.len(), 3);
    let drafts = setup
        .store
        .folder(setup.account, FolderRole::Drafts, "Drafts");
    assert_eq!(setup.store.uids(drafts.unwrap().id).unwrap().len(), 0);
}

#[tokio::test]
async fn a_missing_archive_is_made() {
    let mut setup = Setup::new([Mail::new(1, "eins")]).await;
    setup.server().folders.clear();
    setup.look().await.unwrap();
    setup.does("eins", Action::Archive);

    setup.look().await.unwrap();

    assert_eq!(setup.server().folders[0].1, "Archive");
    assert_eq!(setup.moved(), [("Archive".to_owned(), 1)]);
}
