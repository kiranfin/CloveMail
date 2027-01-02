//! Where a link really leads, so that it can be shown before a click. A link can be written to
//! look as if it led somewhere else: with a name before an `@`, or with letters of another
//! alphabet that look like Latin ones.

use std::borrow::Cow;

use crate::shown_line;

/// Longest address that is shown, in characters.
const SHOWN: usize = 300;

/// What has to be known about a link before it is followed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkTarget {
    /// The address as written, without marks that turn it around, shortened if very long.
    pub address: String,
    /// The host it leads to, if the address can be taken for another one. A host with
    /// look-alike letters stands here in its `xn--` form, as they cannot pass in it.
    pub real_host: Option<String>,
}

impl LinkTarget {
    /// Looks at the link of a mail.
    #[must_use]
    pub fn of(link: &str) -> Self {
        let mut address: String = shown_line(link).chars().take(SHOWN).collect();
        if address.len() < link.len() {
            address.push('…');
        }
        Self {
            address,
            real_host: misleading_host(link),
        }
    }
}

/// The host of a link into the web, to show large before it is followed. Anything before
/// an `@` is only a name and is left out.
#[must_use]
pub fn host_of(link: &str) -> Option<String> {
    let authority = authority(link)?;
    let host = authority.rsplit('@').next().unwrap_or(authority);
    let host = shown_line(host).into_owned();
    (!host.is_empty()).then_some(host)
}

/// The part between `//` and the path, as a browser cuts it. It takes `\` for `/`.
fn authority(link: &str) -> Option<&str> {
    let (scheme, rest) = link.split_once(':')?;
    let web = scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https");
    let rest = rest.trim_start_matches(['/', '\\']);
    web.then(|| rest.split(['/', '\\', '?', '#']).next().unwrap_or_default())
}

/// `%d0%b0` in a host means the same as the letter itself.
fn unescaped(host: &str) -> Cow<'_, str> {
    if !host.contains('%') {
        return Cow::Borrowed(host);
    }
    let mut bytes = Vec::with_capacity(host.len());
    let mut rest = host.as_bytes();
    while let [first, after @ ..] = rest {
        let escaped = after
            .get(..2)
            .filter(|_| *first == b'%')
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .and_then(|digits| u8::from_str_radix(digits, 16).ok());
        bytes.push(escaped.unwrap_or(*first));
        rest = if escaped.is_some() {
            &after[2..]
        } else {
            after
        };
    }
    Cow::Owned(String::from_utf8_lossy(&bytes).into_owned())
}

/// Letters of other alphabets than the Latin one.
fn foreign(c: char) -> bool {
    c.is_alphabetic()
        && !c.is_ascii()
        && !matches!(c, '\u{c0}'..='\u{24f}' | '\u{1e00}'..='\u{1eff}')
}

/// Letters of the Cyrillic and Greek alphabets that look like Latin ones.
const TWINS: &str = "аеорсухіјѕԁһӏԛԝкмтнвαεικνορτυχ";

/// Whether a part of a host can be read as a Latin word although it is none.
fn looks_latin(label: &str) -> bool {
    let strange = label.chars().filter(|&c| foreign(c)).count();
    let latin = label.chars().any(|c| c.is_alphabetic() && !foreign(c));
    let only_twins = label
        .chars()
        .filter(|&c| foreign(c))
        .all(|c| TWINS.contains(c));
    strange > 0 && (latin || only_twins)
}

/// The host to warn about, or `None` if the address says plainly where it leads.
fn misleading_host(link: &str) -> Option<String> {
    let authority = authority(link)?;
    let (named, host) = match authority.rsplit_once('@') {
        Some((_, host)) => (true, host),
        None => (false, authority),
    };
    let host = unescaped(host.split(':').next().unwrap_or_default());
    // The form a browser asks for: full width letters and the like become plain ones.
    let plain = idna::domain_to_ascii(&host).unwrap_or_else(|_| host.to_lowercase());
    let (written, _) = idna::domain_to_unicode(&plain);
    let look_alike = written.split('.').any(looks_latin);
    (named || look_alike).then_some(plain)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn warned(link: &str) -> Option<String> {
        LinkTarget::of(link).real_host
    }

    #[test]
    fn a_name_before_the_host_does_not_hide_where_a_link_leads() {
        for link in [
            "https://paypal.com@evil.example/login",
            "HTTP://paypal.com:443@evil.example",
            "https://paypal.com%2F@evil.example",
        ] {
            assert_eq!(warned(link).as_deref(), Some("evil.example"), "{link}");
        }
        // A browser reads the backslash as the start of the path.
        assert_eq!(warned(r"https://evil.example\@paypal.com"), None);
    }

    #[test]
    fn look_alike_letters_are_marked_and_shown_as_what_they_are() {
        // A Cyrillic а among Latin letters, and a host made of Cyrillic twins alone.
        for link in [
            "https://pаypal.com",
            "https://www.аррӏе.com/x",
            "https://p%D0%B0ypal.com",
            "https://xn--pypal-4ve.com",
        ] {
            let host = warned(link).unwrap_or_default();
            assert!(host.contains("xn--"), "{link}: {host}");
        }
    }

    #[test]
    fn honest_addresses_are_not_marked() {
        for link in [
            "https://example.org/a@b",
            "https://müller.example/x",
            "https://пример.рф",
            "https://例え.jp",
            "mailto:jo@example.org",
        ] {
            assert_eq!(warned(link), None, "{link}");
        }
    }

    #[test]
    fn the_shown_address_cannot_be_turned_around_or_run_on() {
        let target = LinkTarget::of("https://a.example/\u{202e}gpj.exe");
        assert!(!target.address.contains('\u{202e}'));

        let long = LinkTarget::of(&format!("https://a.example/{}", "x".repeat(1000)));
        assert_eq!(long.address.chars().count(), SHOWN + 1);
    }

    #[test]
    fn the_host_is_what_stands_behind_the_name() {
        let host = host_of("https://bank.example@other.example/login");
        assert_eq!(host.as_deref(), Some("other.example"));
        assert_eq!(host_of("mailto:a@example.org"), None);
    }
}
