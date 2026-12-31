//! What a file is, told by its ending: the media type it is sent with, and whether a received
//! one may be opened.

/// Endings with their media type. All of them may be opened: documents, pictures, sound and
/// video, which show content and run nothing.
const KNOWN: &[(&str, &str)] = &[
    ("pdf", "application/pdf"),
    ("txt", "text/plain"),
    ("csv", "text/csv"),
    ("md", "text/markdown"),
    ("ics", "text/calendar"),
    ("vcf", "text/vcard"),
    ("png", "image/png"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("gif", "image/gif"),
    ("webp", "image/webp"),
    ("bmp", "image/bmp"),
    ("tif", "image/tiff"),
    ("tiff", "image/tiff"),
    ("heic", "image/heic"),
    ("mp3", "audio/mpeg"),
    ("m4a", "audio/mp4"),
    ("wav", "audio/wav"),
    ("ogg", "audio/ogg"),
    ("flac", "audio/flac"),
    ("mp4", "video/mp4"),
    ("mov", "video/quicktime"),
    ("mkv", "video/x-matroska"),
    ("webm", "video/webm"),
    ("rtf", "application/rtf"),
    ("doc", "application/msword"),
    (
        "docx",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    ),
    ("xls", "application/vnd.ms-excel"),
    (
        "xlsx",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    ),
    ("ppt", "application/vnd.ms-powerpoint"),
    (
        "pptx",
        "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    ),
    ("odt", "application/vnd.oasis.opendocument.text"),
    ("ods", "application/vnd.oasis.opendocument.spreadsheet"),
    ("odp", "application/vnd.oasis.opendocument.presentation"),
];

/// Sent with their type, but never opened: they can carry something that runs.
const ONLY_SENT: &[(&str, &str)] = &[
    ("eml", "message/rfc822"),
    ("zip", "application/zip"),
    ("html", "text/html"),
    ("htm", "text/html"),
    ("svg", "image/svg+xml"),
];

fn ending(name: &str) -> String {
    let ending = name.rsplit_once('.').map(|(_, ending)| ending);
    ending.unwrap_or_default().to_ascii_lowercase()
}

/// The media type a file of this name is sent with.
#[must_use]
pub fn media_type_of(name: &str) -> &'static str {
    let ending = ending(name);
    let mut all = KNOWN.iter().chain(ONLY_SENT);
    let found = all.find(|(known, _)| *known == ending);
    found.map_or("application/octet-stream", |(_, kind)| kind)
}

/// Whether a received file of this name may be opened right away. Only what is known to be
/// harmless may, so that programs, scripts, shortcuts and disk images are only ever saved,
/// the ones nobody thought of included.
#[must_use]
pub fn opens_safely(name: &str) -> bool {
    let ending = ending(name);
    KNOWN.iter().any(|(known, _)| *known == ending)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documents_and_pictures_open() {
        for name in ["Rechnung.PDF", "foto.jpg", "a.b.docx", "Termin.ics"] {
            assert!(opens_safely(name), "{name}");
        }
    }

    #[test]
    fn whatever_can_run_is_only_saved() {
        let runs = [
            "setup.exe",
            "a.msi",
            "a.bat",
            "a.cmd",
            "a.ps1",
            "a.vbs",
            "a.js",
            "a.scr",
            "a.lnk",
            "a.url",
            "a.iso",
            "a.img",
            "a.vhd",
            "a.hta",
            "a.jar",
            "a.docm",
            "a.html",
            "a.svg",
            "a.zip",
            "a.unheard-of",
            "pdf",
            "invoice.pdf.exe",
        ];
        for name in runs {
            assert!(!opens_safely(name), "{name}");
        }
    }

    #[test]
    fn the_type_follows_the_ending() {
        assert_eq!(media_type_of("a.PNG"), "image/png");
        assert_eq!(media_type_of("a.eml"), "message/rfc822");
        assert_eq!(media_type_of("a"), "application/octet-stream");
    }
}
