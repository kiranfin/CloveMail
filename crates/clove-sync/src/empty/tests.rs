//! A trash emptied on the fake server, by hand and by itself.

use clove_core::mail::{Action, EmptyEvery, EveryUnit};

use super::*;
use crate::{fake_server::Mail, sweep::sweep, testing::Served};

const DAY: i64 = 24 * 60 * 60;

/// A trash with five mails, a mail in the inbox and one in a folder below the trash.
async fn setup(moves: bool, uidplus: bool) -> Served {
    let folders = ["INBOX", "Trash", "Trash/Alt", "Weg"];
    let mut served = Served::new(&folders, |server| {
        (server.moves, server.uidplus) = (moves, uidplus);
        server.mails = vec![Mail::new(1, "bleibt")];
        let trashed = (1..=5).map(|uid| Mail::new(uid, "weg")).collect();
        server.boxes.insert("Trash".to_owned(), trashed);
        server
            .boxes
            .insert("Trash/Alt".to_owned(), vec![Mail::new(1, "tiefer")]);
    })
    .await;
    served.list().await;
    served.look("INBOX").await;
    served.look("Trash").await;
    served
}

impl Served {
    async fn empty(&mut self, name: &str) -> Result<(), SyncError> {
        let folder = self.folder(name).unwrap();
        empty(&mut self.session, &mut self.store, self.account.id, &folder).await
    }

    fn held(&self, name: &str) -> usize {
        self.inbox.lock().unwrap().in_folder(name).len()
    }

    fn known(&self, name: &str) -> usize {
        let folder = self.folder(name).unwrap().id;
        self.store.folder_mails(folder).unwrap().len()
    }

    async fn round(&mut self, now: i64) {
        sweep(&mut self.session, &mut self.store, self.account.id, now)
            .await
            .unwrap();
    }

    /// Switched on at second 0, every day.
    fn switch_on(&mut self) {
        let every = EmptyEvery::new(1, EveryUnit::Days).unwrap();
        self.store
            .set_emptying(self.account.id, every, true, 0)
            .unwrap();
    }
}

#[tokio::test]
async fn everything_in_the_trash_goes_and_nothing_else() {
    for (moves, uidplus) in [(true, true), (false, true), (false, false)] {
        let mut served = setup(moves, uidplus).await;

        served.empty("Trash").await.unwrap();

        assert_eq!(served.held("Trash"), 0, "{moves} {uidplus}");
        assert_eq!(served.known("Trash"), 0);
        assert_eq!(served.held("Trash/Alt"), 1);
        assert_eq!(served.inbox.lock().unwrap().mails.len(), 1);
    }
}

#[tokio::test]
async fn a_mail_taken_out_just_before_is_moved_and_not_deleted() {
    let mut served = setup(true, true).await;
    let trash = served.folder("Trash").unwrap().id;
    let inbox = served.folder("INBOX").unwrap().id;
    let taken = served.store.folder_mails(trash).unwrap()[0].key;
    served.store.apply(taken, Action::MoveTo(inbox)).unwrap();

    served.empty("Trash").await.unwrap();

    assert_eq!(served.held("Trash"), 0);
    assert_eq!(served.inbox.lock().unwrap().mails.len(), 2);
}

#[tokio::test]
async fn nothing_is_deleted_if_the_server_keeps_the_mail_that_was_taken_out() {
    let mut served = setup(true, true).await;
    served.inbox.lock().unwrap().refuses = Some("UID MOVE");
    let trash = served.folder("Trash").unwrap().id;
    let inbox = served.folder("INBOX").unwrap().id;
    let taken = served.store.folder_mails(trash).unwrap()[0].key;
    served.store.apply(taken, Action::MoveTo(inbox)).unwrap();

    let done = served.empty("Trash").await;

    assert_eq!(done, Err(ConnectError::Refused.into()));
    assert_eq!(served.held("Trash"), 5);
}

#[tokio::test]
async fn a_folder_that_is_not_the_trash_is_never_emptied() {
    let mut served = setup(true, true).await;
    served.look("Weg").await;

    let done = served.empty("Trash/Alt").await;

    assert_eq!(done, Err(ConnectError::Refused.into()));
    assert_eq!(served.held("Trash/Alt"), 1);
}

#[tokio::test]
async fn a_lost_connection_is_made_up_for_and_only_then_noted() {
    let mut served = setup(true, true).await;
    served.switch_on();
    served.inbox.lock().unwrap().hang_up_on = Some("UID STORE 3,4");

    let folder = served.folder("Trash").unwrap();
    let lost = empty(
        &mut served.session,
        &mut served.store,
        served.account.id,
        &folder,
    )
    .await;

    assert_eq!(lost, Err(ConnectError::Lost.into()));
    assert_eq!((served.held("Trash"), served.known("Trash")), (3, 3));
    let account = served.account.id;
    assert_eq!(served.store.emptying(account).unwrap().since, 0);

    served.reconnect().await;
    served.round(DAY).await;

    assert_eq!(served.held("Trash"), 0);
    assert!(served.store.emptying(account).unwrap().since > 0);
}

#[tokio::test]
async fn the_round_empties_only_once_the_interval_has_passed() {
    let mut served = setup(true, true).await;
    served.switch_on();

    served.round(DAY - 1).await;
    assert_eq!(served.held("Trash"), 5);

    served.round(DAY).await;
    assert_eq!(served.held("Trash"), 0);
}

#[tokio::test]
async fn another_folder_made_the_trash_is_not_emptied_by_itself() {
    let mut served = setup(true, true).await;
    served.switch_on();
    served
        .inbox
        .lock()
        .unwrap()
        .boxes
        .insert("Weg".to_owned(), vec![Mail::new(1, "wichtig")]);
    let other = served.folder("Weg").unwrap().id;
    let role = Some(FolderRole::Trash);
    served
        .store
        .choose_role(served.account.id, other, role)
        .unwrap();

    served.round(DAY).await;

    assert_eq!(served.held("Weg"), 1);
    assert_eq!(served.held("Trash"), 5);
    assert!(!served.store.emptying(served.account.id).unwrap().enabled);
}
