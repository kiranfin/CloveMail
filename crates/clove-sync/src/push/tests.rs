//! Moving mails on the fake server, with what servers can do and without.

use clove_core::mail::Action;

use crate::{
    SyncState,
    fake_server::{Inbox, Mail},
    testing::Served,
};

/// An inbox with one mail beside the folder "Ablage", on a server that can do this much.
async fn setup(moves: bool, uidplus: bool) -> Served {
    let can = move |server: &mut Inbox| {
        server.moves = moves;
        server.uidplus = uidplus;
        let mut mail = Mail::new(4, "eins");
        mail.raw = format!("Message-ID: <eins@example.org>\r\n{}", mail.raw);
        server.mails.push(mail);
    };
    let mut served = Served::new(&["INBOX", "Ablage"], can).await;
    served.list().await;
    served.look("INBOX").await;
    served.look("Ablage").await;
    served
}

#[tokio::test]
async fn every_way_to_move_keeps_the_entry_and_learns_the_new_number() {
    for (moves, uidplus) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut served = setup(moves, uidplus).await;
        let (key, _) = served.only("INBOX");
        let to = served.folder("Ablage").unwrap().id;

        served.store.apply(key, Action::MoveTo(to)).unwrap();
        assert_eq!(served.look("INBOX").await.turned.refused, 0);

        let way = format!("MOVE {moves}, UIDPLUS {uidplus}");
        assert_eq!(served.only("Ablage"), (key, 1), "{way}");
        let inbox = served.inbox.lock().unwrap();
        assert_eq!(inbox.in_folder("Ablage").len(), 1, "{way}");
        // Without both, the original stays marked as deleted, so that no other mail is hit.
        let left = usize::from(!moves && !uidplus);
        assert_eq!(inbox.mails.len(), left, "{way}");
    }
}

#[tokio::test]
async fn a_move_taken_back_after_it_arrived_is_moved_back() {
    let mut served = setup(true, true).await;
    let (key, _) = served.only("INBOX");
    let (inbox, to) = (
        served.folder("INBOX").unwrap().id,
        served.folder("Ablage").unwrap().id,
    );
    served.store.apply(key, Action::MoveTo(to)).unwrap();
    served.look("INBOX").await;

    served.store.apply(key, Action::MoveTo(inbox)).unwrap();
    served.look("Ablage").await;
    served.look("INBOX").await;

    // The fake server numbers from one where nothing is left.
    assert_eq!(served.only("INBOX"), (key, 1));
    assert_eq!(served.inbox.lock().unwrap().in_folder("Ablage").len(), 0);
}

#[tokio::test]
async fn a_refused_move_shows_the_mail_where_it_was() {
    let mut served = setup(true, true).await;
    let (key, _) = served.only("INBOX");
    let to = served.folder("Ablage").unwrap().id;
    served.store.apply(key, Action::MoveTo(to)).unwrap();
    served.inbox.lock().unwrap().refuses = Some("UID MOVE");

    assert_eq!(served.look("INBOX").await.turned.refused, 1);

    assert_eq!(served.only("INBOX").1, 4);
    assert_eq!(served.store.folder_mails(to).unwrap().len(), 0);
}

#[tokio::test]
async fn what_was_done_without_a_connection_is_done_there_in_the_same_order() {
    let can = |server: &mut Inbox| {
        server.mails.push(Mail::new(4, "eins"));
        server.mails.push(Mail::new(5, "zwei"));
    };
    let mut served = Served::new(&["INBOX", "Ablage", "Papierkorb"], can).await;
    served.list().await;
    served.look("INBOX").await;
    let inbox = served.folder("INBOX").unwrap().id;
    let (to, bin) = (
        served.folder("Ablage").unwrap().id,
        served.folder("Papierkorb").unwrap().id,
    );
    let mails = served.store.folder_mails(inbox).unwrap();
    let key = |uid: u32| {
        let found = mails.iter().map(|mail| served.store.message(mail.key));
        let mut found = found.map(|mail| mail.unwrap().unwrap());
        found.find(|mail| mail.uid == uid).unwrap().key
    };
    let (first, second) = (key(4), key(5));

    served.store.apply(first, Action::SetSeen(true)).unwrap();
    served.store.apply(second, Action::MoveTo(to)).unwrap();
    served.store.apply(first, Action::MoveTo(bin)).unwrap();
    served.reconnect().await;
    served.look("INBOX").await;

    let there = served.inbox.lock().unwrap();
    let moved: Vec<_> = there
        .moved
        .iter()
        .map(|(folder, mail)| (folder.as_str(), mail.uid, mail.seen))
        .collect();
    assert_eq!(moved, [("Ablage", 5, false), ("Papierkorb", 4, true)]);
}

#[tokio::test]
async fn a_full_mailbox_is_said_and_the_mail_stays_where_it_was() {
    let mut served = setup(true, true).await;
    let (key, _) = served.only("INBOX");
    let to = served.folder("Ablage").unwrap().id;
    served.store.apply(key, Action::MoveTo(to)).unwrap();
    served.inbox.lock().unwrap().full = true;

    let look = served.look("INBOX").await;

    assert_eq!(look.turned.state(), Some(SyncState::Full));
    assert_eq!(served.only("INBOX").1, 4);
}
