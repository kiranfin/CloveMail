//! A day of the calendar, as a filter for the time names it. Which second it begins at
//! depends on where the PC is, which the database knows.

use std::fmt;

/// A day that exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day {
    year: u16,
    month: u8,
    date: u8,
}

fn days_of(year: u16, month: u8) -> u8 {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Day {
    /// Reads `2026`, `2026-01` or `2026-01-15`. A year or a month stands for its first day.
    #[must_use]
    pub fn parse(typed: &str) -> Option<Self> {
        let mut parts = typed.split('-');
        let year = parts.next().filter(|year| year.len() == 4)?;
        let year: u16 = year.parse().ok()?;
        let mut small = || match parts.next() {
            None => Some(1),
            Some(part) if part.len() <= 2 => part.parse::<u8>().ok(),
            Some(_) => None,
        };
        let (month, date) = (small()?, small()?);
        let real = (1970..=9999).contains(&year)
            && (1..=12).contains(&month)
            && (1..=days_of(year, month)).contains(&date);
        (real && parts.next().is_none()).then_some(Self { year, month, date })
    }
}

impl fmt::Display for Day {
    /// Writes it as `2026-01-15`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.date)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_year_or_month_stands_for_its_first_day() {
        let written = |typed| Day::parse(typed).map(|day| day.to_string());

        assert_eq!(written("2026").as_deref(), Some("2026-01-01"));
        assert_eq!(written("2026-3").as_deref(), Some("2026-03-01"));
        assert_eq!(written("2024-02-29").as_deref(), Some("2024-02-29"));
    }

    #[test]
    fn what_is_no_day_is_refused() {
        for typed in [
            "",
            "26",
            "2026-13",
            "2026-00",
            "2026-02-29",
            "2026-04-31",
            "2026-01-01-01",
            "2026-001",
            "gestern",
            "1960",
        ] {
            assert_eq!(Day::parse(typed), None, "{typed}");
        }
    }
}
