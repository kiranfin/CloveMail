//! The check by the user from the plan for 0.5.0: the spam filter learns from one half of the
//! user's own mails and is asked about the other. It works on a copy of the database, which it
//! removes at the end, and prints numbers only. Close Clove Mail first.
//!
//! `cargo run --release -p clove-store --example spam_trial`
//!
//! A path to another `mail.db` can be given as the only argument.

// A program for a terminal: printing is what it is for.
#![allow(clippy::print_stdout)]

use std::{
    collections::HashMap,
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use clove_core::{
    mail::{FolderRole, MessageKey},
    spam::{Clues, NEEDED, Tally, Verdict, never_spam, score},
};
use clove_store::MailStore;

type Outcome<T> = Result<T, Box<dyn Error>>;

/// One mail as far as the filter needs it.
struct Sample {
    clues: Clues,
    spam: bool,
    never_spam: bool,
}

/// What the filter learned from one half.
#[derive(Default)]
struct Memory {
    all: Tally,
    words: HashMap<String, Tally>,
}

impl Memory {
    fn learn(&mut self, sample: &Sample) {
        let add = |tally: &mut Tally| {
            if sample.spam {
                tally.spam += 1;
            } else {
                tally.good += 1;
            }
        };
        add(&mut self.all);
        for word in sample.clues.iter() {
            add(self.words.entry(word.to_owned()).or_default());
        }
    }

    /// `None` while too little was learned.
    fn judge(&self, sample: &Sample) -> Option<f64> {
        let words = sample.clues.iter();
        let tallies = words.filter_map(|word| self.words.get(word).copied());
        let found = score(self.all, tallies)?;
        Some(if sample.never_spam { 0.0 } else { found })
    }
}

/// Every mail of the spam folders, and every one elsewhere that someone else wrote.
fn samples(store: &MailStore) -> Outcome<Vec<Sample>> {
    let mut found = Vec::new();
    for account in store.accounts()? {
        for folder in store.folders(account.id)? {
            if matches!(
                folder.role,
                Some(FolderRole::Sent | FolderRole::Drafts | FolderRole::Trash)
            ) {
                continue;
            }
            let spam = folder.role == Some(FolderRole::Spam);
            for mail in store.folder_mails(folder.id)? {
                found.extend(sample(store, mail.key, spam)?);
            }
        }
    }
    Ok(found)
}

fn sample(store: &MailStore, key: MessageKey, spam: bool) -> Outcome<Option<Sample>> {
    let Some(mail) = store.message(key)? else {
        return Ok(None);
    };
    let known = store.written_to(mail.envelope.from.address())?;
    Ok(Some(Sample {
        clues: Clues::of(&mail.envelope, store.body(key)?.as_ref()),
        spam,
        never_spam: never_spam(known, mail.envelope.checks),
    }))
}

fn share(part: usize, whole: usize) -> String {
    let count = |number: usize| f64::from(u32::try_from(number).unwrap_or(u32::MAX));
    let percent = count(part) / count(whole.max(1)) * 100.0;
    format!("{part} of {whole} ({percent:.1} %)")
}

/// Learns from every second mail of each kind and asks about the others.
fn check(samples: &[Sample]) {
    let (spam, good): (Vec<_>, Vec<_>) = samples.iter().partition(|sample| sample.spam);
    println!("mails: {} spam, {} other", spam.len(), good.len());
    let mut memory = Memory::default();
    for kind in [&spam, &good] {
        for sample in kind.iter().step_by(2) {
            memory.learn(sample);
        }
    }
    if memory.all.spam < NEEDED || memory.all.good < NEEDED {
        println!(
            "Too little to learn from: each half needs {NEEDED} mails of each kind, so {} in all.",
            NEEDED * 2
        );
        return;
    }
    for (name, kind) in [("spam", &spam), ("other", &good)] {
        let asked: Vec<f64> = kind
            .iter()
            .skip(1)
            .step_by(2)
            .filter_map(|sample| memory.judge(sample))
            .collect();
        for (limit, verdict) in [("marked", Verdict::Mark), ("moved", Verdict::Move)] {
            let over = |found: &&f64| match Verdict::of(**found) {
                Verdict::Move => true,
                Verdict::Mark => verdict == Verdict::Mark,
                Verdict::Good => false,
            };
            let count = asked.iter().filter(over).count();
            println!(
                "{name} that would be {limit}: {}",
                share(count, asked.len())
            );
        }
    }
    println!("Goal: at least 80 % of the spam marked, not 1 in 1000 of the others moved.");
}

fn database() -> Outcome<PathBuf> {
    if let Some(given) = env::args_os().nth(1) {
        return Ok(PathBuf::from(given));
    }
    let local = env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is not set")?;
    Ok(Path::new(&local).join("CloveMail").join("mail.db"))
}

/// Opening a database upgrades it, so only a copy is opened.
fn copy_of(database: &Path, folder: &Path) -> Outcome<PathBuf> {
    fs::create_dir_all(folder)?;
    let copy = folder.join("mail.db");
    fs::copy(database, &copy)?;
    let log = database.with_extension("db-wal");
    if log.exists() {
        fs::copy(log, copy.with_extension("db-wal"))?;
    }
    Ok(copy)
}

fn main() -> Outcome<()> {
    let folder = env::temp_dir().join(format!("clove-spam-trial-{}", std::process::id()));
    let checked = copy_of(&database()?, &folder).and_then(|copy| {
        let store = MailStore::open(&copy)?;
        check(&samples(&store)?);
        Ok(())
    });
    // The copy holds mails, so it goes also after a failure.
    let removed = fs::remove_dir_all(&folder);
    checked?;
    Ok(removed?)
}
