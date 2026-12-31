//! The main flows with made up words, after which the log is searched for them: receiving,
//! loading, searching, changing and sending, and each of them going wrong.

use std::{
    io::{self, Write},
    sync::{Arc, Mutex, atomic::AtomicBool},
    time::{Duration, SystemTime},
};

use clove_core::{
    compose::{Draft, State},
    mail::{Account, Action, Mailbox, SendSettings, Server, Tls},
    search::SearchQuery,
};
use tokio::time;

use crate::{
    Outgoing, Proof, Surroundings, SyncState, Syncer, build_mail,
    fake_server::{
        self, Inbox, Mail, Mood, PASSWORD,
        smtp::{self, Fault},
    },
    new_message_id,
    slots::Slots,
    testing::{Scratch, account, connector},
    worker::{Events, Pace, events},
};

const SOON: Duration = Duration::from_millis(20);
const FOR_A_TEST: Duration = Duration::from_secs(10);

/// What the log must never hold: the address and password of the account, and the names,
/// addresses, subjects, words and folders of its mails.
const SECRETS: &[&str] = &[
    "jo@example.org",
    PASSWORD,
    "Zitronenfalter",
    "Quirina",
    "geheim.example",
    "Steuerakte",
    "Kummerkasten",
];

/// Collects what is logged, from every thread.
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Log {
    /// Listens as the app does, from `info` on.
    fn listening() -> Self {
        let log = Self::default();
        let writer = log.clone();
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .with_ansi(false)
            .with_writer(move || writer.clone())
            .try_init()
            .expect("the only log of this test program");
        log
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }
}

fn inbox(hang_up_on: Option<&'static str>) -> Arc<Mutex<Inbox>> {
    let inbox = Inbox::shared();
    let mut server = inbox.lock().unwrap();
    let mut mail = Mail::new(1, "Zitronenfalter");
    mail.raw = "From: Quirina <quirina@geheim.example>\r\nSubject: Zitronenfalter\r\n\r\n\
        Steuerakte bis Freitag\r\n"
        .to_owned();
    server.mails.push(mail);
    server.folders.push(("", "Kummerkasten".to_owned()));
    server.hang_up_on = hang_up_on;
    drop(server);
    inbox
}

/// The thread of the app, on a server that has the mail above.
async fn started(
    scratch: &Scratch,
    hang_up_on: Option<&'static str>,
    proof: &str,
    smtp_port: u16,
) -> (Syncer, Events, Account) {
    let (port, _) = fake_server::start_with(Mood::Direct, inbox(hang_up_on)).await;
    let settings = account(port, Tls::Direct);
    let mut store = scratch.store();
    let id = store.add_account(&settings).unwrap();
    let send = SendSettings {
        server: Some(Server {
            host: "127.0.0.1".to_owned(),
            port: smtp_port,
            tls: Tls::Direct,
        }),
        ..SendSettings::default()
    };
    store.set_send_settings(id, &send).unwrap();
    let account = Account { id, settings };
    let (events, news) = events();
    let syncer = Syncer::with(Surroundings {
        database: scratch.database(),
        connector: Some(Arc::new(connector(FOR_A_TEST))),
        pace: Pace {
            poll: SOON,
            idle: FOR_A_TEST,
            retry: SOON,
            settle: SOON,
            filed: SOON,
            sweep: Duration::from_mins(15),
        },
        events,
        slots: Slots::default(),
        disturbed: Arc::default(),
    });
    syncer.watch(account.clone(), Proof::from(proof));
    (syncer, news, account)
}

async fn until(news: &mut Events, wanted: impl Fn(SyncState) -> bool) {
    loop {
        let next = time::timeout(FOR_A_TEST, news.recv()).await;
        if wanted(next.expect("news in time").expect("the thread runs").state) {
            return;
        }
    }
}

/// Sends a mail to Quirina and waits until the outbox is done with it.
async fn send(scratch: &Scratch, syncer: &Syncer, account: &Account) {
    let mut draft = Draft::new(account.id, "jo@example.org".to_owned());
    draft.to = vec![Mailbox::new("Quirina", "quirina@geheim.example")];
    draft.subject = "Zitronenfalter".to_owned();
    draft.text = "Steuerakte".to_owned();
    let mut store = scratch.store();
    let id = store.save_draft(None, &draft, 0).unwrap().unwrap();
    let message_id = new_message_id(&draft.from).unwrap();
    let built = build_mail(&Outgoing {
        draft: &draft,
        sender_name: "Jo",
        files: &[],
        message_id: &message_id,
        date: SystemTime::now(),
    })
    .unwrap();
    assert!(store.queue(id, &message_id, &built.wire, 0).unwrap());
    syncer.send();
    let tried = async {
        while matches!(
            store.outbox_mail(id).unwrap().map(|mail| mail.state),
            Some(State::Waiting { attempts: 0, .. } | State::Sending { .. })
        ) {
            time::sleep(SOON).await;
        }
    };
    time::timeout(FOR_A_TEST, tried).await.expect("tried");
}

#[tokio::test]
async fn the_log_holds_nothing_of_the_accounts_and_mails() {
    let log = Log::listening();
    for (hang_up_on, fault) in [
        (None, Fault::Nothing),
        (Some("UID FETCH"), Fault::NoSuchUser("quirina@")),
        (Some("UID SEARCH"), Fault::RejectText),
    ] {
        let (smtp_port, _) = smtp::start(Mood::Direct, fault).await;
        let scratch = Scratch::new();
        let (syncer, mut news, account) = started(&scratch, hang_up_on, PASSWORD, smtp_port).await;
        until(&mut news, |state| {
            matches!(state, SyncState::UpToDate { .. })
        })
        .await;
        let mut store = scratch.store();
        let key = store.inbox(i64::MAX).unwrap()[0].key;
        let query = SearchQuery::parse("Steuerakte von:quirina ordner:Kummerkasten");
        let stop = Arc::new(AtomicBool::new(false));
        // How each of these went does not matter, only what was written down about it.
        let _ = syncer.search(account.id, query, stop).await;
        let _ = syncer.files(account.id, key, vec![0]).await;
        send(&scratch, &syncer, &account).await;
        store.apply(key, Action::Trash).unwrap();
        syncer.push(account.id);
        time::sleep(SOON * 10).await;
    }
    let scratch = Scratch::new();
    let (_syncer, mut news, _) = started(&scratch, None, "falsch", 1).await;
    until(&mut news, |state| matches!(state, SyncState::Failed(_))).await;

    let written = log.text();
    assert!(written.contains("the sync stopped"), "{written}");
    for secret in SECRETS {
        assert!(!written.contains(secret), "{secret} in {written}");
    }
}
