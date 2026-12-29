//! The name a sender gives an attachment, made safe to save under on Windows.

/// Longest name that is kept, in characters, so that a folder path still has room.
const MAX_NAME: usize = 150;
/// Longest ending that survives the shortening.
const MAX_ENDING: usize = 20;
/// What a name is when nothing usable is left.
const FALLBACK: &str = "attachment";

/// Names that Windows keeps for devices, with or without an ending.
const DEVICES: &[&str] = &["con", "prn", "aux", "nul", "conin$", "conout$"];

fn is_device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default().trim_end();
    let stem = stem.to_ascii_lowercase();
    let numbered = stem
        .strip_prefix("com")
        .or_else(|| stem.strip_prefix("lpt"))
        .is_some_and(|number| {
            number.chars().count() == 1 && number.chars().all(|c| "123456789¹²³".contains(c))
        });
    numbered || DEVICES.contains(&stem.as_str())
}

/// Characters Windows refuses, and marks that would make a name read as another.
fn replaced(c: char) -> char {
    let turns =
        matches!(c, '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    if c.is_control() || turns || "<>:\"/\\|?*".contains(c) {
        '_'
    } else {
        c
    }
}

/// Cuts the middle, so that the ending that says what kind of file it is stays.
fn shortened(name: &str) -> String {
    if name.chars().count() <= MAX_NAME {
        return name.to_owned();
    }
    let ending = name
        .rfind('.')
        .map(|at| &name[at..])
        .filter(|ending| ending.chars().count() <= MAX_ENDING)
        .unwrap_or_default();
    let kept = MAX_NAME - ending.chars().count();
    let start: String = name.chars().take(kept).collect();
    format!("{start}{ending}")
}

/// A plain file name, never a path, that Windows accepts.
#[must_use]
pub fn safe_file_name(name: &str) -> String {
    let last = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let cleaned: String = last.chars().map(replaced).collect();
    // Windows drops dots and spaces at the end, which would change what the file is.
    let trimmed = cleaned.trim_start().trim_end_matches(['.', ' ']);
    if trimmed.is_empty() {
        return FALLBACK.to_owned();
    }
    let short = shortened(trimmed);
    if is_device(&short) {
        format!("_{short}")
    } else {
        short
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_cut_down_to_its_last_part() {
        assert_eq!(safe_file_name(r"..\..\Windows\evil.dll"), "evil.dll");
        assert_eq!(safe_file_name("/etc/passwd"), "passwd");
        assert_eq!(safe_file_name("folder/.."), FALLBACK);
    }

    #[test]
    fn what_windows_refuses_or_hides_is_replaced() {
        assert_eq!(safe_file_name("a<b>:c?.txt"), "a_b__c_.txt");
        assert_eq!(safe_file_name("invoice\u{202e}fdp.exe"), "invoice_fdp.exe");
        assert_eq!(safe_file_name("run.exe. . "), "run.exe");
        assert_eq!(safe_file_name("   "), FALLBACK);
    }

    #[test]
    fn names_of_devices_get_a_mark_in_front() {
        for name in ["CON", "nul.txt", "Com1.pdf", "lpt³", "aux .log"] {
            assert_eq!(safe_file_name(name), format!("_{name}"));
        }
        for name in ["console.txt", "com10", "communication.pdf"] {
            assert_eq!(safe_file_name(name), name);
        }
    }

    #[test]
    fn a_long_name_keeps_its_ending() {
        let name = safe_file_name(&format!("{}.pdf", "ö".repeat(400)));

        assert_eq!(name.chars().count(), MAX_NAME);
        assert!(name.ends_with("ö.pdf"));
    }
}
