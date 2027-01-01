use super::*;

fn version(text: &str) -> Version {
    Version::parse(text).unwrap()
}

fn answer(tag: &str) -> Option<Release> {
    let json = format!(r#"{{"tag_name":"{tag}","body":"- New","assets":[]}}"#);
    Release::from_answer(json.as_bytes())
}

#[test]
fn versions_compare_by_number_not_by_letter() {
    assert!(version("1.10.0") > version("1.9.0"));
    assert!(version("2.0.0") > version("1.99.99"));
    assert!(version("1.0.1") > version("1.0.0"));
    assert_eq!(version("1.1.0").to_string(), "1.1.0");
}

#[test]
fn only_three_plain_numbers_are_a_version() {
    for text in [
        "", "1", "1.0", "1.0.0.0", "1.0.x", "v1.0.0", "1.-1.0", "+1.0.0", "1..0",
    ] {
        assert_eq!(Version::parse(text), None, "{text:?}");
    }
}

#[test]
fn a_rebuilt_release_is_the_same_version() {
    let release = answer("v1.1.0-build.42").unwrap();

    assert_eq!(release.version, version("1.1.0"));
    assert!(!is_offered(release.version, version("1.1.0"), None, true));
    assert_eq!(release.installer_name(), "CloveMail-1.1.0-setup.exe");
}

#[test]
fn the_addresses_are_built_from_the_tag() {
    let json = br#"{"tag_name":"v1.1.0","html_url":"https://evil.example/x"}"#;
    let release = Release::from_answer(json).unwrap();

    assert_eq!(
        release.file_address(SUMS_FILE),
        "https://github.com/kiranfin/CloveMail/releases/download/v1.1.0/SHA256SUMS.txt"
    );
    assert_eq!(
        release.page(),
        "https://github.com/kiranfin/CloveMail/releases/tag/v1.1.0"
    );
}

#[test]
fn a_tag_that_is_not_ours_is_no_release() {
    for tag in [
        "1.1.0",
        "v1.1",
        "v1.1.0-rc.1",
        "v1.1.0-build.",
        "v1.1.0-build.x",
        "v1.1.0/../../evil",
        "v1.1.0?x",
        "v1.1.0 ",
    ] {
        assert_eq!(answer(tag), None, "{tag:?}");
    }
}

#[test]
fn a_broken_answer_is_no_release() {
    for json in ["", "[]", "{}", r#"{"tag_name":1}"#, "<html>"] {
        assert_eq!(Release::from_answer(json.as_bytes()), None, "{json}");
    }
    let without_notes = Release::from_answer(br#"{"tag_name":"v1.2.3","body":null}"#);
    assert_eq!(without_notes.unwrap().notes, "");
}

#[test]
fn the_newest_of_the_list_counts_also_as_a_pre_release() {
    let json = br#"[
        {"tag_name":"v0.9.3","draft":true},
        {"tag_name":"nightly","prerelease":false},
        {"tag_name":"v0.9.1","prerelease":true},
        {"tag_name":"v0.9.2-build.8","prerelease":true,"body":"again"},
        {"tag_name":"v0.9.2","prerelease":true}
    ]"#;

    let release = Release::newest_of_list(json).unwrap();

    assert_eq!(release.version, version("0.9.2"));
    assert_eq!(release.notes, "again");
    for none in ["[]", "{}", r#"{"message":"Not Found"}"#] {
        assert_eq!(Release::newest_of_list(none.as_bytes()), None, "{none}");
    }
}

#[test]
fn only_a_newer_version_is_offered_and_a_skipped_one_only_by_hand() {
    let (old, new) = (version("1.0.0"), version("1.1.0"));

    assert!(is_offered(new, old, None, false));
    assert!(!is_offered(old, old, None, false));
    assert!(!is_offered(old, new, None, true));
    assert!(!is_offered(new, old, Some("1.1.0"), false));
    assert!(is_offered(new, old, Some("1.1.0"), true));
    assert!(is_offered(version("1.2.0"), old, Some("1.1.0"), false));
}

#[test]
fn the_checksum_of_exactly_that_file_is_found() {
    let hash = "0a".repeat(32);
    let sums = format!(
        "{}  CloveMail-1.0.0-portable.exe\n{hash}  CloveMail-1.0.0-setup.exe\n",
        "ff".repeat(32)
    );

    let found = checksum_of(&sums, "CloveMail-1.0.0-setup.exe");
    assert_eq!(found, Some([10; 32]));
    assert_eq!(checksum_of(&sums, "CloveMail-1.1.0-setup.exe"), None);
    assert_eq!(checksum_of(&sums, "setup.exe"), None);
    for broken in ["abc  x", &format!("{}  x", "g".repeat(64)), "x"] {
        assert_eq!(checksum_of(broken, "x"), None, "{broken}");
    }
}
