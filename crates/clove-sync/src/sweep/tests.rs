//! The folders of the fake server, looked through with and without `CONDSTORE`.

use std::{
    sync::{Arc, Mutex, MutexGuard},
    time::Duration,
};

use clove_core::mail::Tls;
use clove_store::Folder;

use super::*;
use crate::{
    fake_server::{self, Heard, Inbox, Mail, PASSWORD},
    testing::{Scratch, account, connector},
};

struct Setup {
    inbox: Arc<Mutex<Inbox>>,
    heard: Heard,
    store: MailStore,
    account: AccountId,
    port: u16,
    _scratch: Scratch,
}

impl Setup {
    async fn new(condstore: bool, folders: &[(&'static str, &str)]) -> Self {
        let inbox = Inbox::shared();
        {
            let mut server = inbox.lock().unwrap();
            server.condstore = condstore;
            server.folders = folders
                .iter()
                .map(|&(attributes, name)| (attributes, name.to_owned()))
                .collect();
        }
        let (port, heard) =
            fake_server::start_with(fake_server::Mood::Direct, Arc::clone(&inbox)).await;
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let account = store.add_account(&account(port, Tls::Direct)).unwrap();
        Self {
            inbox,
            heard,
            store,
            account,
            port,
            _scratch: scratch,
        }
    }

    fn server(&self) -> MutexGuard<'_, Inbox> {
        self.inbox.lock().unwrap()
    }

    fn put(&self, folder: &str, mail: Mail) {
        let mut server = self.server();
        server
            .boxes
            .entry(folder.to_owned())
            .or_default()
            .push(mail);
    }

    /// Connects anew and looks through the folders once.
    async fn sweep(&mut self) {
        self.heard.lock().unwrap().clear();
        let connector = connector(Duration::from_secs(20));
        let settings = account(self.port, Tls::Direct);
        let mut session = connector
            .connect(&settings, &PASSWORD.into())
            .await
            .unwrap();
        let now = jiff::Timestamp::now().as_second();
        sweep(&mut session, &mut self.store, self.account, now)
            .await
            .unwrap();
    }

    fn folder(&self, name: &str) -> Option<Folder> {
        let folders = self.store.folders(self.account).unwrap();
        folders.into_iter().find(|folder| folder.name == name)
    }

    fn uids(&self, name: &str) -> Vec<u32> {
        self.store.uids(self.folder(name).unwrap().id).unwrap()
    }

    fn seen(&self, name: &str) -> bool {
        let status = self.store.folder_status(self.folder(name).unwrap().id);
        status.unwrap().unwrap().unread == 0
    }

    /// The commands of the last round that start like this.
    fn asked(&self, start: &str) -> Vec<String> {
        let heard = self.heard.lock().unwrap();
        let lines = heard.iter().map(|(_, line)| line.clone());
        lines.filter(|line| line.starts_with(start)).collect()
    }
}

#[tokio::test]
async fn every_folder_is_listed_with_its_use_and_read() {
    let folders = [
        ("\\Noselect", "[Gmail]"),
        ("\\All", "[Gmail]/Alle Nachrichten"),
        ("\\Flagged", "[Gmail]/Markiert"),
        ("\\Important", "[Gmail]/Wichtig"),
        ("\\Junk", "[Gmail]/Spam"),
        ("", "Gel&APY-scht"),
        ("", "Kaputt&"),
    ];
    let mut setup = Setup::new(false, &folders).await;
    setup.put("Gel&APY-scht", Mail::new(4, "weg"));
    setup.put("[Gmail]/Alle Nachrichten", Mail::new(1, "doppelt"));

    setup.sweep().await;

    let found = setup.store.folders(setup.account).unwrap();
    let names: Vec<_> = found.iter().map(|f| (f.name.as_str(), f.role)).collect();
    assert_eq!(
        names,
        [
            ("Gel&APY-scht", Some(FolderRole::Trash)),
            ("Kaputt&", None),
            ("[Gmail]", None),
            ("[Gmail]/Spam", Some(FolderRole::Spam)),
        ]
    );
    assert_eq!(setup.uids("Gel&APY-scht"), [4]);
    assert_eq!(setup.asked("STATUS").len(), 3, "not the one without mails");
}

#[tokio::test]
async fn only_folders_that_changed_are_read_again() {
    for condstore in [false, true] {
        let mut setup = Setup::new(condstore, &[("", "A"), ("", "B")]).await;
        setup.put("A", Mail::new(1, "eins"));
        setup.put("B", Mail::new(1, "zwei"));
        setup.sweep().await;

        setup.sweep().await;
        assert_eq!(setup.asked("EXAMINE").len(), 0, "{condstore}");

        {
            let mut server = setup.server();
            let mail = &mut server.boxes.get_mut("A").unwrap()[0];
            mail.seen = true;
            mail.modseq = 9;
        }
        setup.sweep().await;

        assert_eq!(setup.asked("EXAMINE").len(), 1, "{condstore}");
        assert!(setup.seen("A") && !setup.seen("B"), "{condstore}");
        let flags = setup.asked("UID FETCH 1:*");
        let changed = "UID FETCH 1:* (UID FLAGS) (CHANGEDSINCE 1)";
        let all = "UID FETCH 1:* (UID FLAGS)";
        assert_eq!(flags, [if condstore { changed } else { all }]);
        let folder = setup.folder("A").unwrap().id;
        let mail = setup.store.uids(folder).unwrap();
        assert_eq!(mail, [1]);
    }
}

#[tokio::test]
async fn two_hundred_folders_all_arrive() {
    let names: Vec<String> = (0..200).map(|number| format!("Ordner {number}")).collect();
    let folders: Vec<_> = names.iter().map(|name| ("", name.as_str())).collect();
    let mut setup = Setup::new(true, &folders).await;
    for name in &names {
        setup.put(name, Mail::new(1, "x"));
    }

    setup.sweep().await;

    assert_eq!(setup.store.folders(setup.account).unwrap().len(), 200);
    assert!(names.iter().all(|name| setup.uids(name) == [1]));
}

#[tokio::test]
async fn a_folder_the_server_dropped_goes_and_a_refused_one_stops_nothing() {
    let mut setup = Setup::new(false, &[("", "A"), ("", "B")]).await;
    setup.put("B", Mail::new(1, "zwei"));
    setup.server().refuses = Some("STATUS \"A\"");

    setup.sweep().await;
    assert_eq!(setup.uids("B"), [1]);

    setup.server().folders.remove(1);
    setup.sweep().await;

    assert_eq!(setup.folder("B"), None);
    assert!(setup.folder("A").is_some());
}
