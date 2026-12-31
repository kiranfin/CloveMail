//! Step 5 of the plan for 1.0.0: a database with 200,000 made up mails of 10 addresses, and
//! how long the reading of it takes that the app does. Point it at an empty folder of its own,
//! the app can then be started on it with `CLOVE_DATA_DIR`.
//!
//! `cargo run --release -p clove-store --example large_mailbox -- <folder> [mails]`
//!
//! A small number of mails shows what the measuring itself costs.
//!
//! A folder that has the database already is only measured again.

// A program for a terminal: printing is what it is for.
#![allow(clippy::print_stdout)]

mod mails;
mod times;

use std::{
    env,
    error::Error,
    fs,
    path::PathBuf,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use clove_core::mail::{
    AccountSettings, AddressColor, AddressSymbol, EmailAddress, FolderId, FolderRole, Server,
    SignIn, Tls,
};
use clove_store::{MailStore, NewMessage};
use jiff::tz::TimeZone;

use mails::{Dice, body, mail};

/// What a step of this program gives back.
pub type Outcome<T> = Result<T, Box<dyn Error>>;

const MAILS: u32 = 200_000;
const ACCOUNTS: u32 = 10;
const BATCH: u32 = 1000;
/// The mails are spread over this long, the last one of them now.
const YEARS: i64 = 8;
/// Every third mail has its text on this PC, far more than the last 90 days hold.
const WITH_TEXT: usize = 3;
/// Where the batches of each address go, so that six of ten mails stay in the inbox.
const SHARES: [FolderRole; 10] = [
    FolderRole::Inbox,
    FolderRole::Archive,
    FolderRole::Inbox,
    FolderRole::Sent,
    FolderRole::Inbox,
    FolderRole::Archive,
    FolderRole::Inbox,
    FolderRole::Inbox,
    FolderRole::Archive,
    FolderRole::Inbox,
];

/// Seconds since 1970.
///
/// # Errors
///
/// If the clock of the PC is set before 1970.
pub fn now() -> Outcome<i64> {
    let since = SystemTime::now().duration_since(UNIX_EPOCH)?;
    Ok(i64::try_from(since.as_secs())?)
}

fn account(number: u32) -> Outcome<AccountSettings> {
    let address = format!("jo{number}@example.org");
    Ok(AccountSettings {
        address: EmailAddress::parse(&address)?,
        name: format!("Address {number}"),
        color: AddressColor::Moos,
        symbol: AddressSymbol::Club,
        server: Server {
            host: "imap.example.org".to_owned(),
            port: 993,
            tls: Tls::Direct,
        },
        user: address,
        sign_in: SignIn::Password,
    })
}

/// Inbox, archive and sent folder of every address.
fn folders(store: &mut MailStore) -> Outcome<Vec<(String, [FolderId; 3])>> {
    let mut all = Vec::new();
    for number in 0..ACCOUNTS {
        let settings = account(number)?;
        let id = store.add_account(&settings)?;
        let inbox = store.folder(id, FolderRole::Inbox, "INBOX")?.id;
        let archive = store.folder(id, FolderRole::Archive, "Archive")?.id;
        let sent = store.folder(id, FolderRole::Sent, "Sent")?.id;
        all.push((settings.user, [inbox, archive, sent]));
    }
    Ok(all)
}

fn fill(store: &mut MailStore, count: u32) -> Outcome<()> {
    let targets = folders(store)?;
    let mut dice = Dice(0x2026_1231);
    let step = YEARS * 365 * 24 * 60 * 60 / i64::from(count);
    let first_received = now()? - step * i64::from(count);
    for batch in 0..count / BATCH {
        let (to, [inbox, archive, sent]) = &targets[(batch % ACCOUNTS) as usize];
        let share = SHARES[((batch / ACCOUNTS) as usize) % SHARES.len()];
        let folder = match share {
            FolderRole::Archive => *archive,
            FolderRole::Sent => *sent,
            _ => *inbox,
        };
        let first = batch * BATCH + 1;
        let new: Vec<NewMessage> = (first..first + BATCH)
            .map(|uid| mail(&mut dice, uid, to, first_received + step * i64::from(uid)))
            .collect();
        let keys = store.save_messages(folder, &new)?;
        for (place, key) in keys.into_iter().flatten().enumerate().step_by(WITH_TEXT) {
            store.save_body(key, &body(&mut dice, place % 2 == 0), &[], "")?;
        }
    }
    Ok(())
}

/// Judges everything, as the app would in the background, so that it does not while measured.
fn judge(store: &mut MailStore) -> Outcome<()> {
    let zone = TimeZone::system();
    while store.judge_waiting(&zone, Duration::from_secs(1))? > 0 {}
    Ok(())
}

fn main() -> Outcome<()> {
    let folder: PathBuf = env::args_os()
        .nth(1)
        .ok_or("name an empty folder for the database")?
        .into();
    let count = match env::args().nth(2) {
        Some(count) => count.parse()?,
        None => MAILS,
    };
    fs::create_dir_all(&folder)?;
    let path = folder.join("mail.db");
    if !path.exists() {
        let mut store = MailStore::open(&path)?;
        let start = Instant::now();
        fill(&mut store, count)?;
        println!("{count} mails saved in {:.0?}", start.elapsed());
        let start = Instant::now();
        judge(&mut store)?;
        println!("judged in {:.0?}", start.elapsed());
    }
    println!("database: {} MB", fs::metadata(&path)?.len() / 1_000_000);
    times::print(&path)
}
