//! Step 3 of the plan for 0.5.0: how long a search takes with 100,000 made up mails, and
//! what a second index that finds the middle of words would cost. It writes into a folder of
//! its own below the temp folder and removes it at the end.
//!
//! `cargo run --release -p clove-store --example search_speed`

// A program for a terminal: printing is what it is for.
#![allow(clippy::print_stdout)]

use std::{
    env,
    error::Error,
    fs,
    path::Path,
    time::{Duration, Instant},
};

use clove_core::{
    mail::{
        AccountSettings, AddressColor, AddressSymbol, Body, EmailAddress, Envelope, Flags,
        FolderId, FolderRole, Mailbox, Server, SignIn, Tls,
    },
    search::SearchQuery,
};
use clove_store::{MailStore, NewMessage};
use rusqlite::Connection;

type Outcome<T> = Result<T, Box<dyn Error>>;

const MAILS: u32 = 100_000;
const ACCOUNTS: u32 = 4;
const BATCH: u32 = 1000;
/// Every third mail has its text on this PC, more than the last 90 days usually hold.
const WITH_TEXT: u32 = 3;
const TEXT_WORDS: usize = 150;
const RUNS: usize = 7;

const SYLLABLES: [&str; 24] = [
    "an", "bel", "cho", "dra", "ein", "fon", "gru", "hal", "ich", "jun", "kel", "lum", "mö", "nor",
    "ö", "pel", "qui", "rech", "sta", "tel", "ün", "ver", "wol", "zug",
];

/// The same made up words in every run.
struct Dice(u64);

impl Dice {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % limit as u64).unwrap_or_default()
    }

    /// Some words are far more common than others, as in real mails.
    fn word(&mut self) -> String {
        let spread = 1 + self.below(30_000);
        let mut number = self.below(spread);
        let mut word = String::new();
        loop {
            word.push_str(SYLLABLES[number % SYLLABLES.len()]);
            number /= SYLLABLES.len();
            if number == 0 {
                return word;
            }
        }
    }

    fn words(&mut self, count: usize) -> String {
        let words: Vec<String> = (0..count).map(|_| self.word()).collect();
        words.join(" ")
    }
}

fn mail(dice: &mut Dice, uid: u32) -> NewMessage {
    let name = dice.words(2);
    let address = format!("{}@{}.example", dice.word(), dice.word());
    NewMessage {
        uid,
        envelope: Envelope {
            message_id: Some(format!("{uid}@made.up")),
            from: Mailbox::new(&name, &address),
            to: vec![Mailbox::new("Jo", "jo@example.org")],
            subject: dice.words(6),
            // Spread over about ten years.
            received: 1_450_000_000 + i64::from(uid) * 3000,
            size: 4000,
            ..Envelope::default()
        },
        flags: Flags {
            seen: dice.below(20) > 0,
            ..Flags::default()
        },
        preview: String::new(),
    }
}

fn folders(store: &mut MailStore, number: u32) -> Outcome<[FolderId; 2]> {
    let address = format!("jo{number}@example.org");
    let account = store.add_account(&AccountSettings {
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
    })?;
    let inbox = store.folder(account, FolderRole::Inbox, "INBOX")?;
    let archive = store.folder(account, FolderRole::Archive, "Archive")?;
    Ok([inbox.id, archive.id])
}

fn fill(store: &mut MailStore) -> Outcome<()> {
    let mut targets = Vec::new();
    for number in 0..ACCOUNTS {
        targets.extend(folders(store, number)?);
    }
    let mut dice = Dice(0x2026_0730);
    for (start, &folder) in (0..MAILS / BATCH).zip(targets.iter().cycle()) {
        let first = start * BATCH + 1;
        let batch: Vec<NewMessage> = (first..first + BATCH)
            .map(|uid| mail(&mut dice, uid))
            .collect();
        let keys = store.save_messages(folder, &batch)?;
        for key in keys.into_iter().flatten().step_by(WITH_TEXT as usize) {
            let body = Body {
                text: Some(dice.words(TEXT_WORDS)),
                ..Body::default()
            };
            store.save_body(key, &body, &[], "")?;
        }
    }
    Ok(())
}

/// The middle of several runs, after one that fills the cache.
fn timed(store: &MailStore, typed: &str) -> Outcome<(Duration, usize)> {
    let query = SearchQuery::parse(typed);
    let total = store.search(&query, 200)?.total;
    let mut times = Vec::new();
    for _ in 0..RUNS {
        let start = Instant::now();
        store.search(&query, 200)?;
        times.push(start.elapsed());
    }
    times.sort();
    Ok((times[RUNS / 2], total))
}

fn size(db: &Connection) -> Outcome<i64> {
    let bytes = db.query_row(
        "SELECT page_count * page_size FROM pragma_page_count, pragma_page_size",
        [],
        |row| row.get(0),
    )?;
    Ok(bytes)
}

/// A copy of the index that finds any three letters, and what it takes.
fn second_index(path: &Path) -> Outcome<()> {
    let db = Connection::open(path)?;
    let before = size(&db)?;
    let start = Instant::now();
    db.execute_batch(
        "CREATE VIRTUAL TABLE parts USING fts5 (
             sender, recipients, subject, attachments, body,
             tokenize = 'trigram remove_diacritics 1'
         );
         INSERT INTO parts (rowid, sender, recipients, subject, attachments, body)
         SELECT rowid, sender, recipients, subject, attachments, body FROM search;",
    )?;
    let built = start.elapsed();
    let grown = (size(&db)? - before) / 1_000_000;
    println!("second index: built in {built:.1?}, {grown} MB more");
    for word in ["rech", "telrech", "zugver"] {
        let start = Instant::now();
        let found: i64 = db.query_row(
            "SELECT count(*) FROM parts WHERE parts MATCH ?1",
            [word],
            |row| row.get(0),
        )?;
        println!(
            "  middle of words {word:10} {:>9.1?} {found:>7}",
            start.elapsed()
        );
    }
    Ok(())
}

fn measure(folder: &Path) -> Outcome<()> {
    let path = folder.join("mail.db");
    let mut store = MailStore::open(&path)?;
    let start = Instant::now();
    fill(&mut store)?;
    println!("{MAILS} mails saved in {:.0?}", start.elapsed());
    let database = fs::metadata(&path)?.len() / 1_000_000;
    println!(
        "database: {database} MB\n\n{:32} {:>9} {:>7}",
        "typed", "time", "found"
    );
    for typed in [
        "a",
        "an",
        "rech",
        "rechsta",
        "zugver bel",
        "von:an",
        "betreff:rech",
        "an:jo",
        "ist:ungelesen",
        "rech nach:2020 vor:2021",
        "rech ordner:eingang",
        "gibtesnicht",
    ] {
        let (time, total) = timed(&store, typed)?;
        println!("{typed:32} {time:>9.1?} {total:>7}");
    }
    drop(store);
    second_index(&path)
}

fn main() -> Outcome<()> {
    let folder = env::temp_dir().join(format!("clove-search-speed-{}", std::process::id()));
    fs::create_dir_all(&folder)?;
    let result = measure(&folder);
    fs::remove_dir_all(&folder)?;
    result
}
