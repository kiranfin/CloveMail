//! The rules on new mails, against the fake server.

use clove_core::{
    mail::{Action, Checks, Message},
    rules::{Compare, Condition, Deed, Matching, Part, RuleDefinition},
};

use super::*;
use crate::{fake_server::Mail, pass::pass, testing::Served};

const SHOP: &str = "Einkaeufe";

/// A server whose inbox was read once, with an old mail about an order, and a rule.
async fn setup(condition: Condition, deeds: impl FnOnce(FolderId) -> Vec<Deed>) -> Served {
    let mut served = Served::new(&[SHOP, "Papierkorb"], |server| {
        server.mails.push(Mail::new(1, "Bestellung alt"));
    })
    .await;
    served.list().await;
    look(&mut served).await;
    let shop = served.folder(SHOP).unwrap().id;
    let rule = RuleDefinition {
        matching: Matching::All,
        conditions: vec![condition],
        deeds: deeds(shop),
        folder: None,
    };
    served.store.add_rule(served.account.id, &rule).unwrap();
    served
}

fn about_orders(part: Part) -> Condition {
    Condition::Words {
        part,
        compare: Compare::Contains,
        value: "bestellung".to_owned(),
    }
}

async fn look(served: &mut Served) -> usize {
    let now = jiff::Timestamp::now().as_second();
    let account = served.account.id;
    let mut progress = |_, _| {};
    let found = pass(
        &mut served.session,
        &mut served.store,
        account,
        now,
        &mut progress,
    );
    found.await.unwrap().mails
}

fn arrives(served: &Served, mail: Mail) {
    served.inbox.lock().unwrap().mails.push(mail);
}

fn inbox(served: &Served) -> Vec<Message> {
    let mails = served.store.inbox(i64::MAX).unwrap().into_iter();
    let whole = mails.map(|mail| served.store.message(mail.key).unwrap());
    whole.map(Option::unwrap).collect()
}

fn actions(served: &Served) -> Vec<Action> {
    let logged = served.store.rule_log(served.account.id).unwrap();
    logged.into_iter().map(|one| one.action).collect()
}

fn on_server(served: &Served) -> (Vec<u32>, usize) {
    let there = served.inbox.lock().unwrap();
    let uids = there.mails.iter().map(|mail| mail.uid).collect();
    (uids, there.in_folder(SHOP).len())
}

#[tokio::test]
async fn only_what_came_after_the_first_fetch_is_news() {
    let mut served = setup(about_orders(Part::Subject), |_| vec![Deed::Star]).await;
    let now = jiff::Timestamp::now().as_second();
    assert_eq!(served.store.take_fresh(now).unwrap(), []);
    arrives(&served, Mail::new(2, "Hallo"));

    look(&mut served).await;

    let fresh = served.store.take_fresh(now).unwrap();
    let subjects: Vec<_> = fresh.iter().map(|mail| mail.subject.as_str()).collect();
    assert_eq!(subjects, ["Hallo"]);
}

#[tokio::test]
async fn a_new_mail_is_moved_and_marked_here_and_on_the_server() {
    let deeds = |shop| vec![Deed::MarkRead, Deed::Star, Deed::MoveTo(shop)];
    let mut served = setup(about_orders(Part::Subject), deeds).await;
    arrives(&served, Mail::new(2, "Bestellung neu"));
    arrives(&served, Mail::new(3, "Hallo"));

    assert_eq!(look(&mut served).await, 2);

    assert_eq!(on_server(&served), (vec![1, 3], 1));
    let moved = served.inbox.lock().unwrap().in_folder(SHOP)[0].clone();
    assert!(moved.seen && moved.flagged);
    let (key, _) = served.only(SHOP);
    let mail = served.store.message(key).unwrap().unwrap();
    assert!(mail.flags.seen && mail.flags.flagged);
    assert_eq!(inbox(&served).len(), 2, "the old one stays");
    assert_eq!(actions(&served).len(), 3);
}

#[tokio::test]
async fn words_of_the_text_are_loaded_for_a_mail_that_is_old_by_its_date() {
    let trash = |_| vec![Deed::Trash];
    let mut served = setup(about_orders(Part::Text), trash).await;
    let mut mail = Mail::new(2, "Bestellung");
    mail.date = " 1-Jan-2020 10:00:00 +0000".to_owned();
    arrives(&served, mail);

    assert_eq!(look(&mut served).await, 1);

    assert_eq!(actions(&served), [Action::Trash]);
}

#[tokio::test]
async fn a_mail_whose_content_cannot_be_loaded_waits_and_is_seen_to_later() {
    let trash = |_| vec![Deed::Trash];
    let mut served = setup(about_orders(Part::Text), trash).await;
    let mut mail = Mail::new(2, "Bestellung");
    mail.date = " 1-Jan-2020 10:00:00 +0000".to_owned();
    arrives(&served, mail);
    served.inbox.lock().unwrap().refuses = Some("UID FETCH 2 (UID BODY");

    assert_eq!(look(&mut served).await, 2);
    assert_eq!(actions(&served), []);

    served.inbox.lock().unwrap().refuses = None;
    assert_eq!(look(&mut served).await, 1);
    assert_eq!(actions(&served), [Action::Trash]);
}

#[tokio::test]
async fn a_move_that_broke_off_is_sent_again_and_the_rules_do_not_run_twice() {
    let deeds = |shop| vec![Deed::MoveTo(shop)];
    let mut served = setup(about_orders(Part::Subject), deeds).await;
    arrives(&served, Mail::new(2, "Bestellung neu"));
    served.inbox.lock().unwrap().hang_up_on = Some("UID MOVE");
    let now = jiff::Timestamp::now().as_second();
    let account = served.account.id;
    let mut progress = |_, _| {};
    let broke = pass(
        &mut served.session,
        &mut served.store,
        account,
        now,
        &mut progress,
    );
    assert!(broke.await.is_err());
    assert_eq!(on_server(&served).0, [1, 2]);

    served.reconnect().await;
    look(&mut served).await;

    assert_eq!(on_server(&served), (vec![1], 1));
    assert_eq!(actions(&served).len(), 1);
    served.only(SHOP);
}

#[tokio::test]
async fn a_rule_whose_folder_is_gone_leaves_new_mails_where_they_are() {
    let deeds = |_| vec![Deed::MarkRead, Deed::MoveTo(FolderId(999))];
    let mut served = setup(about_orders(Part::Subject), deeds).await;
    arrives(&served, Mail::new(2, "Bestellung neu"));

    look(&mut served).await;

    assert_eq!(actions(&served), []);
    assert!(inbox(&served).iter().all(|mail| !mail.flags.seen));
}

/// A server whose filter has learned thirty mails of each kind.
async fn taught(folders: &[&str]) -> Served {
    let mut served = Served::new(folders, |_| {}).await;
    served.list().await;
    look(&mut served).await;
    for uid in 1..=60 {
        let subject = if uid <= 30 { "Lotto" } else { "Protokoll" };
        arrives(&served, Mail::new(uid, subject));
    }
    look(&mut served).await;
    for mail in inbox(&served) {
        assert_eq!(served.store.spam_score(mail.key).unwrap(), None);
        let spam = mail.envelope.subject == "Lotto";
        served.store.learn(mail.key, spam).unwrap();
    }
    served
}

#[tokio::test]
async fn sure_spam_is_moved_here_and_on_the_server_where_wanted() {
    let mut served = taught(&["Junk"]).await;
    let account = served.account.id;
    served.store.set_moves_spam(account, true).unwrap();
    arrives(&served, Mail::new(61, "Lotto"));

    look(&mut served).await;

    assert_eq!(served.inbox.lock().unwrap().in_folder("Junk").len(), 1);
    assert_eq!(inbox(&served).len(), 60);
}

#[tokio::test]
async fn a_new_mail_is_judged_once_the_filter_has_learned_enough() {
    let mut served = taught(&[]).await;
    let mut forged = Mail::new(61, "Lotto");
    let checked = "Authentication-Results: mx; dmarc=fail\r\n\
        Authentication-Results: forged; dmarc=pass\r\n";
    forged.raw.insert_str(0, checked);
    arrives(&served, forged);

    look(&mut served).await;

    let new = inbox(&served)
        .into_iter()
        .find(|mail| mail.uid == 61)
        .unwrap();
    assert_eq!(new.envelope.checks, Checks::Forged);
    assert!(served.store.spam_score(new.key).unwrap().unwrap() > 0.9);
}
