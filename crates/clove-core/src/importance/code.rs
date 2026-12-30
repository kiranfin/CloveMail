//! Codes to sign in or to confirm something, which are wanted within minutes.

use std::fmt;

use super::text::words;

/// Words that say a number is such a code. "code" alone counts too, see [`names_a_code`].
const MARKS: [&str; 14] = [
    "anmeldecode",
    "bestätigungscode",
    "sicherheitscode",
    "verifizierungscode",
    "zugangscode",
    "einmalcode",
    "einmalpasswort",
    "einmalkennwort",
    "logincode",
    "passcode",
    "otp",
    "tan",
    "pin",
    "verification",
];
/// What stands before "code" where it is one to buy something.
const SHOPPING: [&str; 6] = [
    "promo",
    "discount",
    "rabatt",
    "gutschein",
    "aktions",
    "coupon",
];
/// How many lines after the one with the mark the number may stand.
const REACH: usize = 3;

/// A code found in a mail. It is never written out when debug printed.
#[derive(Clone, PartialEq, Eq)]
pub struct LoginCode(String);

impl LoginCode {
    /// The code as it is copied, without spaces.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for LoginCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LoginCode(..)")
    }
}

fn names_a_code(line: &str) -> bool {
    let line = line.to_lowercase();
    let all: Vec<&str> = words(&line).collect();
    all.iter().enumerate().any(|(at, word)| {
        let shopping = at > 0 && SHOPPING.contains(&all[at - 1]);
        MARKS.contains(word) || (*word == "code" && !shopping)
    })
}

/// A run of 4 to 8 digits, or two groups of three such as `482 913`.
fn number(line: &str) -> Option<String> {
    let edge = |c: char| !c.is_alphanumeric();
    let parts: Vec<&str> = line
        .split_whitespace()
        .map(|p| p.trim_matches(edge))
        .collect();
    let digits = |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit());
    let pair = parts.windows(2).find_map(|two| {
        let both = two.iter().all(|part| part.len() == 3 && digits(part));
        both.then(|| two.concat())
    });
    let single = || {
        let mut all = parts.iter().map(|part| part.replace('-', ""));
        all.find(|part| (4..=8).contains(&part.len()) && digits(part) && !is_year(part))
    };
    pair.or_else(single)
}

fn is_year(part: &str) -> bool {
    part.len() == 4 && (part.starts_with("19") || part.starts_with("20"))
}

/// The code of a mail: a number at or shortly after a line that calls it one.
pub(super) fn find(subject: &str, text: &str) -> Option<LoginCode> {
    let lines = std::iter::once(subject).chain(text.lines());
    let lines: Vec<&str> = lines.filter(|l| !l.trim().is_empty()).take(60).collect();
    let marked = lines.iter().enumerate().filter(|(_, l)| names_a_code(l));
    let mut near = marked.flat_map(|(at, _)| lines.iter().skip(at).take(REACH + 1));
    near.find_map(|line| number(line)).map(LoginCode)
}
