use super::*;

fn typed(kind: Kind, value: &str) -> ConditionLine {
    ConditionLine {
        kind,
        compare: Compare::EndsWith,
        value: value.to_owned(),
    }
}

fn read() -> DeedLine {
    DeedLine::new(Do::Read)
}

fn made(line: ConditionLine) -> Result<RuleDefinition, strings::Text> {
    build(Matching::All, &[line], &[read()], |_| None)
}

#[test]
fn what_is_missing_is_named() {
    let none = |conditions: &[ConditionLine], deeds: &[DeedLine]| {
        build(Matching::All, conditions, deeds, |_| None).unwrap_err()
    };
    let line = typed(Kind::Sender, "a");
    let nowhere = DeedLine::new(Do::Move);

    assert_eq!(none(&[], &[read()]), strings::NEEDS_CONDITION);
    assert_eq!(none(std::slice::from_ref(&line), &[]), strings::NEEDS_DEED);
    assert_eq!(none(&[line], &[nowhere]), strings::NEEDS_FOLDER);
    assert_eq!(made(typed(Kind::Subject, "  ")), Err(strings::NEEDS_VALUE));
    for size in ["viel", "-1", "inf", "NaN"] {
        assert_eq!(
            made(typed(Kind::Larger, size)),
            Err(strings::NEEDS_SIZE),
            "{size}"
        );
    }
}

#[test]
fn a_saved_rule_comes_back_from_its_own_lines() {
    let moved = DeedLine {
        folder: Some(FolderId(4)),
        ..DeedLine::new(Do::Move)
    };
    let conditions = [
        typed(Kind::Sender, "@shop.example"),
        typed(Kind::Larger, "1,5"),
        typed(Kind::Known, ""),
    ];
    let name = |_| Some("Laden".to_owned());
    let rule = build(Matching::Any, &conditions, &[moved, read()], name).unwrap();

    let (conditions, deeds) = lines(&rule);
    let again = build(Matching::Any, &conditions, &deeds, name).unwrap();

    assert_eq!(again, rule);
    assert_eq!(rule.folder.as_deref(), Some("Laden"));
    assert_eq!(rule.conditions[1], Condition::LargerThan(1_572_864));
}

#[test]
fn a_deadline_is_from_one_day_to_a_year() {
    let made = |days: &str| {
        let line = DeedLine {
            days: days.to_owned(),
            ..DeedLine::new(Do::TrashAfter)
        };
        let condition = typed(Kind::Sender, "a");
        build(Matching::All, &[condition], &[line], |_| None)
    };

    for days in ["", "0", "366", "1,5", "bald"] {
        assert_eq!(made(days), Err(strings::NEEDS_DAYS), "{days}");
    }
    let rule = made(" 365 ").unwrap();
    assert_eq!(rule.deeds, [Deed::TrashFor(365)]);
    assert_eq!(lines(&rule).1[0].days, "365");
}
