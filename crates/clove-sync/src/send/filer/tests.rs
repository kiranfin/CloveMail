//! The sent and drafts folders against the fake server, with and without a provider that
//! files sent mails itself.

use std::{
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, SystemTime},
};

use clove_core::{
    compose::Draft,
    mail::{Mailbox, Tls},
};
use tokio::time;

use super::*;
use crate::{
    Syncer,
    fake_server::{self, Heard, Inbox, Mail, Mood, PASSWORD},
    send::{DraftUpload, Outgoing, build_mail},
    slots::Slots,
    testing::{Scratch, account, connector},
    worker::{Pace, events},
};

const SENT: &str = "Gesendet";
const DRAFTS: &str = "Entwurf";
const ID: &str = "<1@example.org>";
const PATIENCE: Duration = Duration::from_secs(5);
const FILED: Duration = Duration::from_millis(300);

struct Desk {
    inbox: Arc<Mutex<Inbox>>,
    heard: Heard,
    scratch: Scratch,
    account: Account,
}

impl Desk {
    async fn new() -> Self {
        let inbox = Inbox::shared();
        {
            let mut server = inbox.lock().unwrap();
            server.folders.push(("\\Sent", SENT.to_owned()));
            server.folders.push(("\\Drafts", DRAFTS.to_owned()));
        }
        let (port, heard) = fake_server::start_with(Mood::Direct, Arc::clone(&inbox)).await;
        let scratch = Scratch::new();
        let settings = account(port, Tls::Direct);
        let id = scratch.store().add_account(&settings).unwrap();
        Self {
            inbox,
            heard,
            scratch,
            account: Account { id, settings },
        }
    }

    fn server(&self) -> MutexGuard<'_, Inbox> {
        self.inbox.lock().unwrap()
    }

    fn around(&self) -> Surroundings {
        Surroundings {
            database: self.scratch.database(),
            connector: Some(Arc::new(connector(PATIENCE))),
            pace: Pace {
                poll: PATIENCE,
                idle: PATIENCE,
                retry: PATIENCE,
                settle: PATIENCE,
                filed: FILED,
                sweep: Duration::from_mins(15),
            },
            events: events().0,
            slots: Slots::default(),
            disturbed: Arc::default(),
        }
    }

    fn senders(&self, password: &str) -> Senders {
        let senders = Senders::default();
        senders.know(self.account.clone(), password.into());
        senders
    }

    fn draft(&self) -> Draft {
        let mut draft = Draft::new(self.account.id, "jo@example.org".to_owned());
        draft.to = vec![Mailbox::new("Max", "max@example.org")];
        draft.bcc = vec![Mailbox::new("", "kim@example.org")];
        draft.subject = "Hi".to_owned();
        draft
    }

    fn save(&self, draft: &Draft) -> DraftId {
        let mut store = self.scratch.store();
        store.save_draft(None, draft, 0).unwrap().unwrap()
    }

    /// A mail whose try to send ended with `event`.
    fn tried(&self, event: Event) -> DraftId {
        let draft = self.draft();
        let id = self.save(&draft);
        let built = build_mail(&Outgoing {
            draft: &draft,
            sender_name: "Jo",
            files: &[],
            message_id: ID,
            date: SystemTime::now(),
        });
        let mut store = self.scratch.store();
        store.queue(id, ID, &built.unwrap().wire, 0).unwrap();
        store.move_mail(id, Event::Start, 0).unwrap();
        store.move_mail(id, event, 0).unwrap();
        id
    }

    fn state(&self, id: DraftId) -> State {
        let mail = self.scratch.store().outbox_mail(id).unwrap();
        mail.unwrap().state
    }

    async fn file(&self, given_up: &mut HashSet<DraftId>) {
        let senders = self.senders(PASSWORD);
        file_due(&self.around(), &senders, given_up).await.unwrap();
    }

    async fn upload(&self, id: DraftId) -> Result<DraftUpload, SyncError> {
        upload_draft(&self.around(), &self.senders(PASSWORD), id).await
    }

    /// How often a command that starts like this was heard.
    fn asked(&self, start: &str) -> usize {
        let heard = self.heard.lock().unwrap();
        heard.iter().filter(|(_, c)| c.starts_with(start)).count()
    }

    fn subjects(&self, folder: &str) -> Vec<String> {
        let server = self.server();
        let mails = server.in_folder(folder).iter().filter(|m| !m.deleted);
        mails
            .filter_map(|m| m.raw.lines().find_map(|l| l.strip_prefix("Subject: ")))
            .map(str::to_owned)
            .collect()
    }
}

/// What a provider files on its own.
fn filed_by_the_provider() -> Mail {
    let mut mail = Mail::new(1, "Hi");
    mail.raw = format!("Message-ID: {ID}\r\nSubject: Hi\r\n\r\nHi\r\n");
    mail
}

#[tokio::test]
async fn a_provider_that_files_by_itself_gets_no_second_copy() {
    let desk = Desk::new().await;
    desk.tried(Event::Accepted);
    let late = async {
        time::sleep(FILED / 3).await;
        let mail = filed_by_the_provider();
        desk.server().boxes.insert(SENT.to_owned(), vec![mail]);
    };

    let mut given_up = HashSet::new();

    tokio::join!(desk.file(&mut given_up), late);

    assert_eq!(desk.server().in_folder(SENT).len(), 1);
    assert_eq!(desk.asked("APPEND"), 0);
    let filed = desk.scratch.store().files_sent(desk.account.id).unwrap();
    assert_eq!(filed, Some(true));
}

#[tokio::test]
async fn without_an_automatic_copy_exactly_one_is_uploaded_with_the_blind_copies() {
    let desk = Desk::new().await;
    desk.tried(Event::Accepted);

    desk.file(&mut HashSet::new()).await;
    desk.file(&mut HashSet::new()).await;

    assert_eq!(desk.asked("APPEND"), 1);
    let copy = desk.server().in_folder(SENT)[0].raw.clone();
    assert!(copy.starts_with("Bcc: kim@example.org\r\n"), "{copy}");
    assert!(copy.contains(ID));
    let filed = desk.scratch.store().files_sent(desk.account.id).unwrap();
    assert_eq!(filed, Some(false));
}

#[tokio::test]
async fn a_lost_line_is_tried_again_and_still_leaves_one_copy() {
    let desk = Desk::new().await;
    desk.tried(Event::Accepted);
    desk.server().hang_up_on = Some("UID SEARCH");

    desk.file(&mut HashSet::new()).await;
    assert_eq!(desk.server().in_folder(SENT).len(), 0);
    desk.file(&mut HashSet::new()).await;

    assert_eq!(desk.server().in_folder(SENT).len(), 1);
}

#[tokio::test]
async fn a_copy_the_server_will_not_take_is_not_offered_again_and_again() {
    let desk = Desk::new().await;
    desk.tried(Event::Accepted);
    desk.server().refuses = Some("APPEND");
    let mut given_up = HashSet::new();

    desk.file(&mut given_up).await;
    desk.file(&mut given_up).await;

    assert_eq!(desk.asked("APPEND"), 1);
}

#[tokio::test]
async fn a_mail_that_may_have_arrived_counts_as_sent_once_it_is_found() {
    let desk = Desk::new().await;
    let id = desk.tried(Event::NoAnswer);
    let mail = filed_by_the_provider();
    desk.server().boxes.insert(SENT.to_owned(), vec![mail]);

    desk.file(&mut HashSet::new()).await;

    assert_eq!(desk.state(id), State::Sent);
    assert_eq!(desk.asked("APPEND"), 0);
}

#[tokio::test]
async fn a_mail_that_is_not_found_stays_unknown_and_is_not_uploaded() {
    let desk = Desk::new().await;
    let id = desk.tried(Event::NoAnswer);

    desk.file(&mut HashSet::new()).await;

    assert_eq!(desk.state(id), State::Unknown);
    assert_eq!(desk.asked("APPEND"), 0);
    assert_eq!(desk.scratch.store().unsettled_mails().unwrap(), []);
}

#[tokio::test]
async fn a_draft_on_the_server_is_replaced_by_the_new_one() {
    for uidplus in [true, false] {
        let desk = Desk::new().await;
        desk.server().uidplus = uidplus;
        let mut draft = desk.draft();
        let id = desk.save(&draft);
        assert_eq!(desk.upload(id).await, Ok(DraftUpload::Saved));

        draft.subject = "Again".to_owned();
        desk.scratch
            .store()
            .save_draft(Some(id), &draft, 1)
            .unwrap();
        assert_eq!(desk.upload(id).await, Ok(DraftUpload::Saved));

        assert_eq!(desk.subjects(DRAFTS), ["Again"], "{uidplus}");
        let left = if uidplus { 1 } else { 2 };
        assert_eq!(desk.server().in_folder(DRAFTS).len(), left, "{uidplus}");
    }
}

#[tokio::test]
async fn the_files_of_a_draft_go_to_the_server_with_it() {
    let desk = Desk::new().await;
    let mut draft = desk.draft();
    let store = desk.scratch.store();
    draft.files = vec![store.keep_file("plan.txt", None, b"the plan").unwrap()];
    let id = desk.save(&draft);

    assert_eq!(desk.upload(id).await, Ok(DraftUpload::Saved));

    let copy = desk.server().in_folder(DRAFTS)[0].raw.clone();
    let read = crate::read_draft(copy.as_bytes()).unwrap();
    assert_eq!(read.files[0].name, "plan.txt");
    assert_eq!(read.files[0].data, b"the plan");
}

#[tokio::test]
async fn a_draft_changed_elsewhere_is_left_beside_the_one_from_here() {
    let desk = Desk::new().await;
    let id = desk.save(&desk.draft());
    desk.upload(id).await.unwrap();
    // Another program replaces it: a new number, the old one gone.
    {
        let mut server = desk.server();
        let other = &mut server.boxes.get_mut(DRAFTS).unwrap()[0];
        other.uid = 7;
        other.raw = "Subject: Elsewhere\r\n\r\nx\r\n".to_owned();
    }

    assert_eq!(desk.upload(id).await, Ok(DraftUpload::KeptBoth));

    assert_eq!(desk.subjects(DRAFTS), ["Elsewhere", "Hi"]);
}

#[tokio::test]
async fn a_sent_mail_leaves_no_draft_on_the_server() {
    let desk = Desk::new().await;
    let id = desk.save(&desk.draft());
    desk.upload(id).await.unwrap();
    let mut store = desk.scratch.store();
    store.queue(id, ID, b"Subject: Hi\r\n\r\n", 0).unwrap();
    store.move_mail(id, Event::Start, 0).unwrap();
    assert_eq!(desk.upload(id).await, Err(SyncError::Gone), "on its way");
    store.move_mail(id, Event::Accepted, 0).unwrap();

    desk.file(&mut HashSet::new()).await;

    assert_eq!(desk.subjects(DRAFTS).len(), 0);
    assert_eq!(store.server_draft(id).unwrap(), None);
}

#[tokio::test]
async fn a_thrown_away_draft_leaves_the_server_too() {
    let desk = Desk::new().await;
    let id = desk.save(&desk.draft());
    desk.upload(id).await.unwrap();
    let mut store = desk.scratch.store();
    store.discard_draft(id).unwrap();

    remove_discarded(&desk.around(), &desk.senders(PASSWORD))
        .await
        .unwrap();

    assert_eq!(desk.subjects(DRAFTS).len(), 0);
    assert_eq!(store.discarded_drafts().unwrap(), []);
}

#[tokio::test]
async fn a_rejected_login_is_not_tried_again() {
    let desk = Desk::new().await;
    desk.tried(Event::Accepted);
    let senders = desk.senders("wrong");

    for _ in 0..2 {
        let done = file_due(&desk.around(), &senders, &mut HashSet::new()).await;
        done.unwrap();
    }

    assert_eq!(desk.asked("LOGIN"), 1);
}

#[tokio::test]
async fn the_sync_thread_files_and_uploads() {
    let desk = Desk::new().await;
    desk.tried(Event::Accepted);
    // Sent before this start, so it is filed once the account is watched.
    let id = desk.save(&desk.draft());
    let syncer = Syncer::with(desk.around());
    syncer.watch(desk.account.clone(), PASSWORD);

    let uploaded = syncer.upload_draft(id).await.unwrap();

    assert_eq!(uploaded, Ok(DraftUpload::Saved));
    for _ in 0..500 {
        if !desk.server().in_folder(SENT).is_empty() {
            break;
        }
        time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(desk.server().in_folder(SENT).len(), 1);
}

#[tokio::test]
async fn a_full_mailbox_keeps_the_copy_of_a_sent_mail_for_later() {
    let desk = Desk::new().await;
    desk.tried(Event::Accepted);
    desk.server().full = true;
    let mut given_up = HashSet::new();

    desk.file(&mut given_up).await;
    assert!(desk.server().in_folder(SENT).is_empty());
    assert!(given_up.is_empty());
    desk.server().full = false;
    desk.file(&mut given_up).await;

    assert_eq!(desk.server().in_folder(SENT).len(), 1);
}

#[tokio::test]
async fn a_draft_that_finds_no_room_says_why() {
    let desk = Desk::new().await;
    let id = desk.save(&desk.draft());
    desk.server().full = true;

    let answer = desk.upload(id).await;

    assert_eq!(answer, Err(ConnectError::Full.into()));
}
