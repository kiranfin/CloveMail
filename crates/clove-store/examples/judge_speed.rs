//! Step 3 of the plan for 0.6.0: how long judging 100,000 made up mails takes, and the
//! longest the database is held for one batch. It writes into a folder of its own below the
//! temp folder and removes it at the end.
//!
//! `cargo run --release -p clove-store --example judge_speed`

// A program for a terminal: printing is what it is for.
#![allow(clippy::print_stdout)]

use std::{
    env,
    error::Error,
    fs,
    time::{Duration, Instant},
};

use clove_core::mail::{
    AccountSettings, AddressColor, AddressSymbol, Body, EmailAddress, Envelope, Flags, FolderRole,
    Mailbox, Server, SignIn, Tls,
};
use clove_store::{MailStore, NewMessage};
use jiff::tz::TimeZone;

const MAILS: u32 = 100_000;
const BATCH: u32 = 1000;
/// Every third mail has its text on this PC, more than the last 90 days usually hold.
const WITH_TEXT: usize = 3;

fn settings() -> Result<AccountSettings, Box<dyn Error>> {
    Ok(AccountSettings {
        address: EmailAddress::parse("jo@example.org")?,
        name: "Privat".to_owned(),
        color: AddressColor::Moos,
        symbol: AddressSymbol::Club,
        server: Server {
            host: "imap.example.org".to_owned(),
            port: 993,
            tls: Tls::Direct,
        },
        user: "jo@example.org".to_owned(),
        sign_in: SignIn::Password,
    })
}

fn mail(uid: u32) -> NewMessage {
    NewMessage {
        uid,
        envelope: Envelope {
            message_id: Some(format!("{uid}@example.org")),
            from: Mailbox::new("Max", &format!("max{}@example.org", uid % 500)),
            to: vec![Mailbox::new("Jo", "jo@example.org")],
            subject: format!("Bericht {uid}: bitte bis Freitag"),
            received: i64::from(uid) * 600,
            size: 4000,
            ..Envelope::default()
        },
        flags: Flags::default(),
        preview: "Kannst du dir das ansehen?".to_owned(),
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let folder = env::temp_dir().join(format!("clove-judge-{}", std::process::id()));
    fs::create_dir_all(&folder)?;
    let mut store = MailStore::open(&folder.join("mail.db"))?;
    let account = store.add_account(&settings()?)?;
    let inbox = store.folder(account, FolderRole::Inbox, "INBOX")?.id;
    let text = "Hallo Jo,\nhier ist der Stand. Passt dir das?\n".repeat(20);
    let body = Body {
        text: Some(text),
        ..Body::default()
    };
    for start in (1..=MAILS).step_by(BATCH as usize) {
        let batch: Vec<_> = (start..start + BATCH).map(mail).collect();
        let keys = store.save_messages(inbox, &batch)?;
        for key in keys.into_iter().flatten().step_by(WITH_TEXT) {
            store.save_body(key, &body, &[], "")?;
        }
    }
    println!("{MAILS} mails saved");

    let started = Instant::now();
    let (mut batches, mut longest) = (0, Duration::ZERO);
    loop {
        let one = Instant::now();
        if store.judge_waiting(&TimeZone::UTC, Duration::from_millis(20))? == 0 {
            break;
        }
        longest = longest.max(one.elapsed());
        batches += 1;
    }
    println!(
        "judged in {:?}, {batches} batches, the longest {longest:?}",
        started.elapsed()
    );
    drop(store);
    fs::remove_dir_all(&folder)?;
    Ok(())
}
