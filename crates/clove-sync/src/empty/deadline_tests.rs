//! Mails a rule moved to the trash, deleted on the fake server once their time has come.

use clove_core::mail::{Action, FolderRole};
use clove_core::rules::RuleId;

use crate::{SyncError, fake_server::Mail, sweep::now, sweep::sweep, testing::Served};

const DAY: i64 = 24 * 60 * 60;

/// Two mails thrown away by a rule for one day, one that was in the trash before.
async fn setup(moves: bool, uidplus: bool) -> Served {
    let mut served = Served::new(&["INBOX", "Trash", "Weg"], |server| {
        (server.moves, server.uidplus) = (moves, uidplus);
        server.mails = vec![with_id(1), with_id(2)];
        server
            .boxes
            .insert("Trash".to_owned(), vec![Mail::new(9, "von Hand")]);
    })
    .await;
    served.list().await;
    served.look("INBOX").await;
    let inbox = served.folder("INBOX").unwrap().id;
    for mail in served.store.folder_mails(inbox).unwrap() {
        let steps = [Action::TrashFor(1)];
        served
            .store
            .apply_rule(mail.key, RuleId(1), &steps, now())
            .unwrap();
    }
    served.look("INBOX").await;
    served.look("Trash").await;
    served
}

fn with_id(uid: u32) -> Mail {
    let mut mail = Mail::new(uid, "weg");
    mail.raw = format!("Message-ID: <{uid}@example.org>\r\n{}", mail.raw);
    mail
}

/// The mails of the trash that are not marked as deleted, and all of them.
fn held(served: &Served) -> (usize, usize) {
    let inbox = served.inbox.lock().unwrap();
    let there = inbox.in_folder("Trash");
    (there.iter().filter(|m| !m.deleted).count(), there.len())
}

async fn round(served: &mut Served, later: i64) -> Result<(), SyncError> {
    let account = served.account.id;
    sweep(
        &mut served.session,
        &mut served.store,
        account,
        now() + later,
    )
    .await
}

#[tokio::test]
async fn only_what_the_rule_threw_away_goes_and_only_after_its_days() {
    for (moves, uidplus) in [(true, true), (false, true), (false, false)] {
        let mut served = setup(moves, uidplus).await;

        round(&mut served, DAY - 60).await.unwrap();
        assert_eq!(held(&served), (3, 3), "{moves} {uidplus}");

        round(&mut served, DAY + 60).await.unwrap();
        // Without UIDPLUS a mail is only marked, never expunged along with others.
        let left = if uidplus { (1, 1) } else { (1, 3) };
        assert_eq!(held(&served), left, "{moves} {uidplus}");
        let id = served.folder("Trash").unwrap().id;
        assert_eq!(served.store.folder_mails(id).unwrap().len(), 1);
    }
}

#[tokio::test]
async fn a_mail_taken_out_of_the_trash_is_not_deleted() {
    let mut served = setup(true, true).await;
    let inbox = served.folder("INBOX").unwrap().id;
    let id = served.folder("Trash").unwrap().id;
    let mails = served.store.folder_mails(id).unwrap();
    let thrown = mails.into_iter().find(|mail| {
        let whole = served.store.message(mail.key).unwrap().unwrap();
        whole.envelope.subject == "weg"
    });
    served
        .store
        .apply(thrown.unwrap().key, Action::MoveTo(inbox))
        .unwrap();

    round(&mut served, 2 * DAY).await.unwrap();

    assert_eq!(held(&served), (1, 1));
    assert_eq!(served.inbox.lock().unwrap().mails.len(), 1);
}

#[tokio::test]
async fn nothing_is_deleted_once_another_folder_is_the_trash() {
    let mut served = setup(true, true).await;
    let other = served.folder("Weg").unwrap().id;
    let account = served.account.id;
    served
        .store
        .choose_role(account, other, Some(FolderRole::Trash))
        .unwrap();

    round(&mut served, 2 * DAY).await.unwrap();

    assert_eq!(held(&served), (3, 3));
}
