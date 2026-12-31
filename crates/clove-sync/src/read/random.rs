//! Random input for reading what a server sends: headers, dates and whole mails.

use proptest::{collection::vec, prelude::*, sample::select};

use super::{content, envelope, file};
use crate::read_draft;

/// Pieces of headers and of the structure of a mail, whole and broken.
const PIECES: &[&str] = &[
    "From: ",
    "To: ",
    "Subject: ",
    "Date: ",
    "Message-ID: ",
    "References: ",
    "List-Id: ",
    "List-Post: <mailto:",
    "Authentication-Results: x; dmarc=",
    "Content-Type: ",
    "multipart/mixed; boundary=x",
    "text/html",
    "message/rfc822",
    "Content-ID: <",
    "Content-Disposition: attachment; filename*=utf-8''",
    "Content-Transfer-Encoding: base64",
    "quoted-printable",
    "=?utf-8?b?",
    "=?x?q?",
    "?=",
    "--x",
    "--",
    "\r\n",
    "\n",
    " ",
    "<",
    ">",
    "@",
    "\"",
    ";",
    "=",
    "%e2%80%ae",
    "31 Dec 9999 25:61:00 +9999",
    "wort",
    "ü",
];

fn mail() -> impl Strategy<Value = Vec<u8>> {
    let piece = prop_oneof![
        5 => select(PIECES).prop_map(|piece| piece.as_bytes().to_vec()),
        1 => vec(any::<u8>(), 0..12),
    ];
    vec(piece, 0..80).prop_map(|parts| parts.concat())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    #[test]
    fn any_bytes_are_read_as_a_mail(raw in mail(), part in 0..8_u32) {
        let envelope = envelope(&raw, 0, 0);
        prop_assert!(envelope.subject.chars().count() <= 1000);

        for attached in content(&raw).attachments {
            prop_assert!(!attached.name.contains(['/', '\\']));
        }
        let _ = (file(&raw, part), read_draft(&raw));
    }
}
