//! How often the trash of an address is emptied by itself.

/// What the interval is counted in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EveryUnit {
    /// Days.
    Days,
    /// Weeks.
    Weeks,
}

const DAY: i64 = 24 * 60 * 60;

/// An interval from one day to 52 weeks. It cannot hold anything else, so that a wrong
/// number never empties a trash at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmptyEvery {
    count: u16,
    unit: EveryUnit,
}

impl Default for EmptyEvery {
    fn default() -> Self {
        Self {
            count: 30,
            unit: EveryUnit::Days,
        }
    }
}

impl EveryUnit {
    /// The largest number that stays within 52 weeks.
    #[must_use]
    pub const fn most(self) -> u16 {
        match self {
            Self::Days => 364,
            Self::Weeks => 52,
        }
    }
}

impl EmptyEvery {
    /// `None` outside the limits.
    #[must_use]
    pub fn new(count: u16, unit: EveryUnit) -> Option<Self> {
        (1..=unit.most())
            .contains(&count)
            .then_some(Self { count, unit })
    }

    /// The same number in another unit, made smaller if it would be too long.
    #[must_use]
    pub fn in_unit(self, unit: EveryUnit) -> Self {
        let count = self.count.min(unit.most());
        Self { count, unit }
    }

    /// How many of its unit.
    #[must_use]
    pub const fn count(self) -> u16 {
        self.count
    }

    /// What the number counts.
    #[must_use]
    pub const fn unit(self) -> EveryUnit {
        self.unit
    }

    /// When the trash is next due, for one emptied or switched on at `since`, both in
    /// seconds since 1970.
    #[must_use]
    pub fn next(self, since: i64) -> i64 {
        let day = match self.unit {
            EveryUnit::Days => DAY,
            EveryUnit::Weeks => 7 * DAY,
        };
        since.saturating_add(i64::from(self.count) * day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_interval_is_between_a_day_and_52_weeks() {
        for unit in [EveryUnit::Days, EveryUnit::Weeks] {
            assert!(EmptyEvery::new(0, unit).is_none());
            assert!(EmptyEvery::new(1, unit).is_some());
            assert!(EmptyEvery::new(unit.most(), unit).is_some());
            assert!(EmptyEvery::new(unit.most() + 1, unit).is_none());
        }
    }

    #[test]
    fn another_unit_keeps_the_number_within_its_limit() {
        let days = EmptyEvery::new(90, EveryUnit::Days).unwrap();

        let weeks = days.in_unit(EveryUnit::Weeks);

        assert_eq!((weeks.count(), weeks.unit()), (52, EveryUnit::Weeks));
    }

    #[test]
    fn the_next_time_is_one_interval_later() {
        let two_weeks = EmptyEvery::new(2, EveryUnit::Weeks).unwrap();

        assert_eq!(two_weeks.next(100), 100 + 14 * DAY);
    }
}
