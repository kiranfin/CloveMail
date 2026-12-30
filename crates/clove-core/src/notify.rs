//! When Windows is told about new mails: what is worth an interruption, when it has to be
//! quiet, and how many mails become one message.

use std::cmp::Ordering;

use jiff::{ZonedDateTime, civil::Weekday};
use serde::{Deserialize, Serialize};

/// A mail that came longer ago than this is no news any more, in seconds.
const FRESH: i64 = 15 * 60;
/// So many messages at once are told one by one, more become one.
const SINGLE: usize = 3;
/// A longer pause between two looks means that the PC was asleep, in seconds.
const ASLEEP: i64 = 60;

/// Which mails are worth a message.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotifyFor {
    /// Every new mail that is no spam.
    All,
    /// Only those that count as important.
    #[default]
    Important,
    /// None at all.
    Nothing,
}

/// The hours in which nothing is shown. Such a time belongs to the day it begins on, so
/// Friday from 22 to 7 reaches into Saturday.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Quiet {
    /// Whether there are such hours.
    pub on: bool,
    /// The days they begin on, from Monday.
    pub days: [bool; 7],
    /// The first quiet hour.
    pub from: u8,
    /// The first hour that is not quiet any more. The same as `from` means the whole day.
    pub to: u8,
}

impl Default for Quiet {
    fn default() -> Self {
        Self {
            on: false,
            days: [true; 7],
            from: 22,
            to: 7,
        }
    }
}

impl Quiet {
    fn begins_on(&self, day: Weekday) -> bool {
        self.days[usize::from(day.to_monday_zero_offset().unsigned_abs())]
    }

    /// Whether `now` lies in a quiet time.
    #[must_use]
    pub fn covers(&self, now: &ZonedDateTime) -> bool {
        if !self.on {
            return false;
        }
        let hour = now.hour().unsigned_abs();
        let today = self.begins_on(now.weekday());
        match self.from.cmp(&self.to) {
            Ordering::Equal => today,
            Ordering::Less => today && (self.from..self.to).contains(&hour),
            Ordering::Greater => {
                let since_yesterday = hour < self.to && self.begins_on(now.weekday().previous());
                (today && hour >= self.from) || since_yesterday
            }
        }
    }
}

/// What the user chose about messages of Windows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Notifications {
    /// Which mails are told.
    pub for_mails: NotifyFor,
    /// Whether sender and subject stay out of the message.
    pub hide_content: bool,
    /// When nothing is shown.
    pub quiet: Quiet,
    /// The numbers of the accounts that are never told of.
    pub muted: Vec<i64>,
}

/// A mail that is new in an inbox, or came back to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Arrival {
    /// The number of its account.
    pub account: i64,
    /// When it came or came back, in seconds since 1970.
    pub at: i64,
    /// Whether it counts as important.
    pub important: bool,
}

/// One message of Windows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    /// About the mail at this place of the arrivals.
    One(usize),
    /// About many at once.
    Many {
        /// Their places in the arrivals.
        mails: Vec<usize>,
        /// How many of them are important.
        important: usize,
    },
}

/// Whether the PC slept between a look at `before` and one at `now`.
#[must_use]
pub const fn slept(before: i64, now: i64) -> bool {
    now - before > ASLEEP
}

/// What is shown of the `arrivals` at `now`. What came before `woke`, when the PC woke up
/// last, is not told: it is read on the start page instead of in a pile of messages.
#[must_use]
pub fn notices(
    arrivals: &[Arrival],
    chosen: &Notifications,
    now: &ZonedDateTime,
    woke: i64,
) -> Vec<Notice> {
    if chosen.for_mails == NotifyFor::Nothing || chosen.quiet.covers(now) {
        return Vec::new();
    }
    let second = now.timestamp().as_second();
    let told = |mail: &Arrival| {
        (chosen.for_mails == NotifyFor::All || mail.important)
            && !chosen.muted.contains(&mail.account)
            && second - mail.at <= FRESH
            && mail.at >= woke
    };
    let mails = arrivals.iter().enumerate().filter(|(_, mail)| told(mail));
    let mails: Vec<usize> = mails.map(|(place, _)| place).collect();
    if mails.len() <= SINGLE {
        return mails.into_iter().map(Notice::One).collect();
    }
    let important = mails.iter().filter(|&&place| arrivals[place].important);
    let important = important.count();
    vec![Notice::Many { mails, important }]
}

#[cfg(test)]
#[path = "notify_tests.rs"]
mod tests;
