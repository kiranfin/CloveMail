//! Folders made, renamed and removed on the fake server.

use clove_core::mail::encode_folder_name;

use super::*;
use crate::{fake_server::Mail, testing::Served};

async fn setup() -> Served {
    let mut served = Served::new(&["INBOX", "Alt", "Alt/Unten"], |server| {
        server.boxes.insert(
            "Alt".to_owned(),
            vec![Mail::new(1, "eins"), Mail::new(2, "zwei")],
        );
    })
    .await;
    served.list().await;
    served
}

impl Served {
    async fn edit(&mut self, edit: FolderEdit) -> Result<(), SyncError> {
        let done = apply(&mut self.session, &mut self.store, &self.account, edit).await;
        self.list().await;
        done
    }
}

#[tokio::test]
async fn a_folder_with_umlauts_is_made_and_renamed_with_what_is_below() {
    let mut served = setup().await;
    served.look("Alt").await;
    let (old, name) = (served.folder("Alt").unwrap(), encode_folder_name("Büro 1"));

    served.edit(FolderEdit::Create(name.clone())).await.unwrap();
    served
        .edit(FolderEdit::Rename(old.id, encode_folder_name("Über alt")))
        .await
        .unwrap();

    assert!(served.folder(&name).is_some());
    let renamed = served.folder("&ANw-ber alt").unwrap();
    assert_eq!(renamed.id, old.id);
    assert!(served.folder("&ANw-ber alt/Unten").is_some());
    assert_eq!(served.store.folder_mails(renamed.id).unwrap().len(), 2);
}

#[tokio::test]
async fn removing_a_folder_puts_its_mails_into_the_trash() {
    let mut served = setup().await;
    let old = served.folder("Alt").unwrap().id;

    served.edit(FolderEdit::Delete(old)).await.unwrap();

    assert!(served.folder("Alt").is_none());
    let inbox = served.inbox.lock().unwrap();
    assert_eq!(inbox.in_folder("Trash").len(), 2);
}

#[tokio::test]
async fn a_folder_stays_if_a_mail_cannot_be_moved_out() {
    let mut served = setup().await;
    served.inbox.lock().unwrap().refuses = Some("UID MOVE");
    let old = served.folder("Alt").unwrap().id;

    let done = served.edit(FolderEdit::Delete(old)).await;

    assert_eq!(done, Err(ConnectError::Refused.into()));
    assert!(served.folder("Alt").is_some());
    assert_eq!(served.inbox.lock().unwrap().in_folder("Alt").len(), 2);
}
