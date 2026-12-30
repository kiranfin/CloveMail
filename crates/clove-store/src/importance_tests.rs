use clove_core::mail::{Body, EmailAddress, FolderId, Mailbox, SendSettings};

use super::*;
use crate::{
    NewMessage,
    testing::{Scratch, envelope, inbox, save},
};

/// Longer than any batch of a test takes.
const AMPLE: Duration = Duration::from_secs(60);
const DAY: i64 = 24 * 60 * 60;

#[derive(Debug, PartialEq, Eq)]
struct Kept {
    important: bool,
    points: i32,
    reasons: String,
    code: Option<String>,
    kind: u8,
}

fn kept(store: &MailStore, key: MessageKey) -> Kept {
    let sql = "SELECT important, points, reasons, code, kind FROM messages WHERE id = ?1";
    let found = store.db.query_row(sql, [key.0], |row| {
        Ok(Kept {
            important: row.get(0)?,
            points: row.get(1)?,
            reasons: row.get(2)?,
            code: row.get(3)?,
            kind: row.get(4)?,
        })
    });
    found.unwrap()
}

fn judge(store: &mut MailStore) -> usize {
    store.judge_waiting(&TimeZone::UTC, AMPLE).unwrap()
}

/// A mail to the user alone.
fn to_me(uid: u32, subject: &str) -> NewMessage {
    let mut new = envelope(uid, subject);
    new.envelope.to = vec![Mailbox::new("Jo", "jo@example.org")];
    new
}

fn sent(store: &mut MailStore, account: clove_core::mail::AccountId) -> FolderId {
    let folder = store.folder(account, FolderRole::Sent, "Sent");
    folder.unwrap().id
}

#[test]
fn a_mail_is_judged_once_and_the_result_is_kept() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    let mut new = to_me(1, "Bitte bis 12.01. antworten");
    new.envelope.received = 1_797_000_000; // 11 December 2026
    let key = save(&mut store, folder, &new).unwrap();

    assert_eq!(judge(&mut store), 1);

    let found = kept(&store, key);
    assert_eq!(found.reasons, "only_me,deadline 2027-01-12");
    assert_eq!((found.important, found.points, found.kind), (false, 30, 1));
    assert_eq!(judge(&mut store), 0);
}

#[test]
fn an_answer_counts_also_when_the_sent_mail_is_found_later() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, folder) = inbox(&mut store);
    let mut answer = to_me(2, "Re: Plan");
    answer.envelope.in_reply_to = Some("mine@example.org".to_owned());
    let key = save(&mut store, folder, &answer).unwrap();
    judge(&mut store);
    assert!(!kept(&store, key).important);

    let out = sent(&mut store, account);
    let mut mine = envelope(1, "Plan");
    mine.envelope.message_id = Some("mine@example.org".to_owned());
    mine.envelope.to = vec![Mailbox::new("Max", "MAX@example.org")];
    save(&mut store, out, &mine);
    judge(&mut store);

    let found = kept(&store, key);
    assert!(found.important);
    assert_eq!(found.reasons, "reply,known,only_me");
}

#[test]
fn a_star_a_folder_and_the_content_change_the_result() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, folder) = inbox(&mut store);
    let key = save(&mut store, folder, &to_me(1, "Anmeldung")).unwrap();
    judge(&mut store);

    let mut flags = store.message(key).unwrap().unwrap().flags;
    flags.flagged = true;
    store.set_flags(folder, &[(1, flags)]).unwrap();
    assert_eq!(judge(&mut store), 1);
    assert_eq!(kept(&store, key).reasons, "starred");

    let body = Body {
        text: Some("Dein Code: 482 913".to_owned()),
        ..Body::default()
    };
    store.save_body(key, &body, &[], "").unwrap();
    assert_eq!(judge(&mut store), 1);
    assert_eq!(kept(&store, key).code.as_deref(), Some("482913"));

    let junk = store.folder(account, FolderRole::Spam, "Junk").unwrap().id;
    let change = "UPDATE messages SET folder = ?1, flagged = 0";
    store.db.execute(change, [junk.0]).unwrap();
    judge(&mut store);
    assert_eq!(kept(&store, key).reasons, "spam");
}

#[test]
fn a_new_alias_has_everything_judged_again_and_a_read_mark_does_not() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, folder) = inbox(&mut store);
    let mut new = envelope(1, "Hallo");
    new.envelope.to = vec![Mailbox::new("", "info@example.org")];
    let key = save(&mut store, folder, &new).unwrap();
    judge(&mut store);
    assert_eq!(kept(&store, key).reasons, "");

    let mut flags = store.message(key).unwrap().unwrap().flags;
    flags.seen = true;
    store.set_flags(folder, &[(1, flags)]).unwrap();
    assert_eq!(judge(&mut store), 0);

    let send = SendSettings {
        aliases: vec![EmailAddress::parse("info@example.org").unwrap()],
        ..SendSettings::default()
    };
    store.set_send_settings(account, &send).unwrap();
    assert_eq!(judge(&mut store), 1);
    assert_eq!(kept(&store, key).reasons, "only_me");
}

#[test]
fn newer_rules_judge_again_the_newest_first_and_step_by_step() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    let day = u32::try_from(DAY).unwrap();
    let keys: Vec<_> = (1..=3)
        .map(|n| save(&mut store, folder, &envelope(n * day, "x")).unwrap())
        .collect();
    judge(&mut store);
    // As if an older version of the rules had judged them.
    store
        .db
        .execute("UPDATE messages SET judged = 0", [])
        .unwrap();

    let first = store.judge_waiting(&TimeZone::UTC, Duration::ZERO).unwrap();

    assert_eq!(first, 1);
    let waiting = store.unjudged(BATCH).unwrap();
    assert_eq!(waiting, [keys[1], keys[0]]);
    assert_eq!(judge(&mut store), 2);
}
