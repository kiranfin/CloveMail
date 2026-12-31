//! Whether the files of a mail are likely too much for the way out.

use super::DraftFile;

/// From here on a mail is called large while no server has said what it takes.
const LARGE: u64 = 25 * 1024 * 1024;

/// What is worth saying about the size of a mail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeNote {
    /// The server takes this many bytes at most, and the mail is larger.
    OverLimit(u64),
    /// Many servers will not take this much.
    Large,
}

/// How large the files are once they are packed into a mail, which adds about 37 %.
fn packed(files: &[DraftFile]) -> u64 {
    let bytes = files.iter().map(|file| file.size);
    let bytes = bytes.fold(0, u64::saturating_add);
    bytes.saturating_mul(137) / 100
}

/// What to say about these files with a server that takes `limit` bytes, if it said.
#[must_use]
pub fn size_note(files: &[DraftFile], limit: Option<u64>) -> Option<SizeNote> {
    let size = packed(files);
    match limit {
        Some(limit) => (size > limit).then_some(SizeNote::OverLimit(limit)),
        None => (size >= LARGE).then_some(SizeNote::Large),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(size: u64) -> [DraftFile; 1] {
        [DraftFile {
            name: "a.bin".to_owned(),
            media_type: "application/octet-stream".to_owned(),
            size,
            stored: "1".to_owned(),
        }]
    }

    #[test]
    fn the_packed_size_is_held_against_the_limit() {
        assert_eq!(size_note(&files(73), Some(100)), None);
        assert_eq!(
            size_note(&files(74), Some(100)),
            Some(SizeNote::OverLimit(100))
        );
    }

    #[test]
    fn without_a_limit_only_a_large_mail_is_mentioned() {
        assert_eq!(size_note(&files(20_000_000), None), Some(SizeNote::Large));
        assert_eq!(size_note(&files(18_000_000), None), None);
        assert_eq!(size_note(&[], Some(0)), None);
    }
}
