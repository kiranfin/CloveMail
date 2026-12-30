//! The words of a search as the server gets them, and what comes back.

use super::*;
use crate::{fake_server::Mail, testing::Served};

fn terms(typed: &str) -> Vec<Term> {
    SearchQuery::parse(typed).terms
}

#[test]
fn plain_words_are_quoted_and_others_are_sent_on_their_own() {
    let plain = command(&terms("verona von:anna")).unwrap();
    assert_eq!(plain, [r#"UID SEARCH UNDELETED TEXT "verona" FROM "anna""#]);

    let umlaut = command(&terms("an:jörg zug")).unwrap();
    assert_eq!(
        umlaut,
        [
            "UID SEARCH CHARSET UTF-8 UNDELETED OR TO {5}",
            "jörg CC {5}",
            "jörg TEXT \"zug\""
        ]
    );
}

#[test]
fn what_is_typed_cannot_end_the_command_or_add_one() {
    let parts = command(&terms("betreff:\"a\\\" ) LOGOUT\"")).unwrap();

    assert_eq!(parts.len(), 1);
    assert!(!parts[0].contains(['\r', '\n']));
    let hostile = Term {
        field: Field::Anywhere,
        text: "ä\r\nA1 DELETE INBOX".to_owned(),
    };
    assert_eq!(command(&[hostile]), Err(ConnectError::Refused));
}

#[tokio::test]
async fn the_server_finds_mails_also_by_words_that_are_not_plain_ascii() {
    let mut served = Served::new(&["INBOX"], |server| {
        server.mails = vec![Mail::new(1, "Zürich"), Mail::new(2, "Verona")];
    })
    .await;
    served.list().await;
    served.look("INBOX").await;
    let folder = served.folder("INBOX").unwrap();
    let parts = command(&terms("zürich hallo")).unwrap();

    let found = in_folder(&mut served.session, &served.store, &folder, &parts).await;

    let expected = served.store.keys_of(folder.id, &[1]).unwrap();
    assert_eq!(found.unwrap(), expected);
    assert_eq!(expected.len(), 1);
}
