use jiff::{civil::date, tz::TimeZone};

use super::*;

/// Wednesday, 30 December 2026.
fn wednesday(hour: i8) -> ZonedDateTime {
    on(30, hour)
}

fn on(day: i8, hour: i8) -> ZonedDateTime {
    date(2026, 12, day)
        .at(hour, 0, 0, 0)
        .to_zoned_datetime(TimeZone::UTC)
        .unwrap()
}

fn mail(now: &ZonedDateTime, ago: i64, important: bool) -> Arrival {
    Arrival {
        account: 1,
        at: now.timestamp().as_second() - ago,
        important,
    }
}

fn chosen(for_mails: NotifyFor) -> Notifications {
    Notifications {
        for_mails,
        ..Notifications::default()
    }
}

#[test]
fn only_important_mails_are_told_unless_all_or_none_are_wanted() {
    let now = wednesday(12);
    let arrivals = [mail(&now, 0, false), mail(&now, 0, true)];
    let shown = |for_mails| notices(&arrivals, &chosen(for_mails), &now, 0);

    assert_eq!(shown(NotifyFor::Important), [Notice::One(1)]);
    assert_eq!(shown(NotifyFor::All), [Notice::One(0), Notice::One(1)]);
    assert_eq!(shown(NotifyFor::Nothing), []);
}

#[test]
fn more_than_three_at_once_become_one_that_says_how_many_matter() {
    let now = wednesday(12);
    let mut arrivals = vec![mail(&now, 0, true); 3];
    let three = notices(&arrivals, &chosen(NotifyFor::All), &now, 0);
    assert_eq!(three.len(), 3);

    arrivals.extend([mail(&now, 0, false), mail(&now, 0, false)]);
    let five = notices(&arrivals, &chosen(NotifyFor::All), &now, 0);

    let mails = (0..5).collect();
    assert_eq!(
        five,
        [Notice::Many {
            mails,
            important: 3
        }]
    );
}

#[test]
fn old_mails_and_those_from_before_the_pc_woke_stay_unsaid() {
    let now = wednesday(12);
    let second = now.timestamp().as_second();
    let arrivals = [
        mail(&now, 15 * 60 + 1, true),
        mail(&now, 15 * 60, true),
        mail(&now, 30, true),
    ];
    let shown = |woke| notices(&arrivals, &chosen(NotifyFor::Important), &now, woke);

    assert_eq!(shown(0), [Notice::One(1), Notice::One(2)]);
    assert_eq!(shown(second - 60), [Notice::One(2)]);
    assert!(!slept(second - 60, second));
    assert!(slept(second - 61, second));
}

#[test]
fn a_muted_address_is_left_out() {
    let now = wednesday(12);
    let muted = Notifications {
        muted: vec![1],
        ..Notifications::default()
    };

    assert_eq!(notices(&[mail(&now, 0, true)], &muted, &now, 0), []);
}

#[test]
fn a_quiet_night_begins_on_its_day_and_ends_the_next_morning() {
    let mut days = [false; 7];
    days[2] = true; // Wednesday.
    let quiet = Quiet {
        on: true,
        days,
        from: 22,
        to: 7,
    };

    assert!(!quiet.covers(&wednesday(21)));
    assert!(quiet.covers(&wednesday(22)));
    assert!(quiet.covers(&on(31, 6)));
    assert!(!quiet.covers(&on(31, 7)));
    assert!(!quiet.covers(&wednesday(6)), "Tuesday night is not quiet");
    assert!(!Quiet { on: false, ..quiet }.covers(&wednesday(23)));
}

#[test]
fn quiet_hours_of_one_day_and_a_whole_day() {
    let lunch = Quiet {
        on: true,
        from: 12,
        to: 13,
        ..Quiet::default()
    };
    assert!(lunch.covers(&wednesday(12)));
    assert!(!lunch.covers(&wednesday(13)));

    let all_day = Quiet { to: 12, ..lunch };
    assert!(all_day.covers(&wednesday(3)));
}

#[test]
fn nothing_is_told_during_quiet_hours() {
    let now = wednesday(23);
    let quiet = Notifications {
        quiet: Quiet {
            on: true,
            ..Quiet::default()
        },
        ..Notifications::default()
    };

    assert_eq!(notices(&[mail(&now, 0, true)], &quiet, &now, 0), []);
}
