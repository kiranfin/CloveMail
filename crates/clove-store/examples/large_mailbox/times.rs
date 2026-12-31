//! How long what the app reads takes, one query after the other.

use std::{
    hint::black_box,
    path::Path,
    time::{Duration, Instant},
};

use clove_core::{mail::MessageKey, search::SearchQuery};
use clove_store::MailStore;
use jiff::tz::TimeZone;

use crate::{Outcome, now};

const RUNS: usize = 7;

/// The middle of several runs, after one that fills the cache.
fn timed<T>(what: &str, mut run: impl FnMut() -> clove_store::Result<T>) -> Outcome<()> {
    black_box(run()?);
    let mut times: Vec<Duration> = Vec::new();
    for _ in 0..RUNS {
        let start = Instant::now();
        black_box(run()?);
        times.push(start.elapsed());
    }
    times.sort();
    println!("{what:36} {:>10.1?}", times[RUNS / 2]);
    Ok(())
}

/// Prints the time of each query.
///
/// # Errors
///
/// If the database cannot be read.
pub fn print(path: &Path) -> Outcome<()> {
    let start = Instant::now();
    let mut store = MailStore::open(path)?;
    println!("{:36} {:>10.1?}", "open", start.elapsed());
    let now = now()?;
    let zone = TimeZone::system();
    let account = store.accounts()?.first().ok_or("no account")?.id;
    let archive = store
        .folders(account)?
        .into_iter()
        .find(|folder| folder.name == "Archive")
        .ok_or("no archive")?
        .id;
    let inbox = store.inbox(now)?;
    println!("{} mails in the inboxes", inbox.len());
    let newest: MessageKey = inbox.first().ok_or("an empty inbox")?.key;
    timed("inbox list", || store.inbox(now))?;
    timed("one archive folder", || store.folder_mails(archive))?;
    timed("unread per address", || store.unread(now))?;
    timed("unread per folder", || store.folder_unread())?;
    timed("start page", || store.today(now, &zone))?;
    timed("put aside", || store.snoozed(now))?;
    timed("waited for", || store.awaited())?;
    timed("one mail with its content", || {
        Ok((store.message(newest)?, store.body(newest)?))
    })?;
    timed("search for a common word", || {
        store.search(&SearchQuery::parse("an"), 200)
    })?;
    let start = Instant::now();
    black_box(store.take_fresh(now)?);
    println!("{:36} {:>10.1?}", "news for Windows", start.elapsed());
    Ok(())
}
