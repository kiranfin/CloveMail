//! The invented mailbox: three addresses, twelve mails in their inboxes and three bills in a
//! folder. The mails get the numbers 1 to 15 in the order they stand here.

use std::path::Path;

use clove_core::mail::{
    AccountId, AccountSettings, AddressColor, AddressSymbol, Attachment, Body, EmailAddress,
    Envelope, Flags, FolderId, FolderRole, Mailbox, MessageKey, Server, SignIn, Tls,
};
use clove_store::{ListedFolder, MailStore, NewMessage};

const HOUR: i64 = 3600;
const DAY: i64 = 24 * HOUR;

/// Which address, how long ago, sender, subject, first words, file, unread, starred, text.
type Invented = (
    usize,
    i64,
    &'static str,
    &'static str,
    &'static str,
    Option<&'static str>,
    bool,
    bool,
    bool,
);

#[rustfmt::skip]
const INBOX: [Invented; 12] = [
    (1, 60, "Prüfungsamt", "Anmeldung zur Klausur", "Die Anmeldung ist nur noch bis zum 8. Januar möglich. Danach ist keine Teilnahme mehr möglich.", None, true, false, true),
    (0, 120, "Miriam Vogt", "Silvester: wer bringt was mit?", "Hallo, wir planen gerade das Essen für Silvester. Sagst du mir bis morgen Abend, ob du Nachtisch mitbringst?", None, true, false, true),
    (0, 180, "Stadtwerke Lindenau", "Ihre Jahresabrechnung 2026", "Ihre Abrechnung für das Jahr 2026 liegt bei.", Some("Jahresabrechnung_2026.pdf"), true, false, true),
    (2, 240, "Emre Aydin", "Entwurf für die Startseite", "Ich habe den Entwurf fertig.", None, false, true, false),
    (2, DAY, "Lea Brandt", "Angebot ist freigegeben", "Das Angebot ist freigegeben.", Some("Angebot.pdf"), false, false, true),
    (1, DAY + 60, "Bibliothek", "Leihfrist endet am 4. Januar", "Zwei Ihrer Bücher sind am Montag fällig.", None, true, false, true),
    (0, DAY + 120, "Buchhandlung Keller", "Ihre Bestellung liegt bereit", "", None, false, false, false),
    (0, DAY + 180, "Tom Hartwig", "Fotos von der Wanderung", "", Some("Wanderung.zip"), false, false, true),
    (1, 4 * DAY, "Lerngruppe Statistik", "Treffen am Montag um 14 Uhr", "", None, false, false, true),
    (1, 5 * DAY, "Studienbüro", "Ihr Semesterticket ab April", "", Some("Ticket.pdf"), false, false, true),
    (1, 40 * DAY, "Mensa Lindenau", "Öffnungszeiten über die Feiertage", "", None, false, false, true),
    (0, 41 * DAY, "Sportverein", "Neue Hallenzeiten", "", None, false, false, true),
];

#[rustfmt::skip]
const BILLS: [Invented; 3] = [
    (0, 40 * DAY, "Nordnetz Mobilfunk", "Rechnung Dezember", "", Some("Rechnung.pdf"), false, false, true),
    (0, 50 * DAY, "Hausverwaltung Ost", "Nebenkosten 2025", "", Some("Nebenkosten.pdf"), false, false, true),
    (0, 60 * DAY, "Fahrradwerk", "Rechnung für die Inspektion", "", Some("Inspektion.pdf"), false, false, true),
];

/// The sentences the bill holds, as the card above it shows them.
const BILL_TEXT: &str = "Guten Tag,\n\nIhre Abrechnung für das Jahr 2026 liegt bei.\n\n\
    Daraus ergibt sich eine Nachzahlung von 84,20 €. Wir buchen den Betrag am 15. Januar von \
    Ihrem Konto ab.\n\nDie Aufstellung Ihres Verbrauchs finden Sie auf den folgenden Seiten der \
    angehängten Datei. Dort steht auch, wie sich der Preis je Kilowattstunde zusammensetzt und \
    welche Anteile davon an den Netzbetreiber und an den Staat gehen. Wenn Sie Fragen zu \
    einzelnen Posten haben, erreichen Sie unser Team an jedem Werktag zwischen acht und achtzehn \
    Uhr unter der Nummer, die oben auf der Abrechnung steht.\n\nMit freundlichen Grüßen\nStadtwerke Lindenau";

const ADDRESSES: [(&str, &str, AddressColor, AddressSymbol); 3] = [
    (
        "Privat",
        "privat@example.de",
        AddressColor::Koralle,
        AddressSymbol::Home,
    ),
    (
        "Studium",
        "studium@example.de",
        AddressColor::Blau,
        AddressSymbol::Study,
    ),
    (
        "Projekte",
        "projekte@example.de",
        AddressColor::Ocker,
        AddressSymbol::Code,
    ),
];

fn settings(at: usize) -> AccountSettings {
    let (name, address, color, symbol) = ADDRESSES[at];
    AccountSettings {
        address: EmailAddress::parse(address).expect("an address"),
        name: name.to_owned(),
        color,
        symbol,
        server: Server {
            host: "imap.example.de".to_owned(),
            port: 993,
            tls: Tls::Direct,
        },
        user: address.to_owned(),
        sign_in: SignIn::Password,
    }
}

fn save(store: &mut MailStore, folder: FolderId, uid: u32, mail: Invented, now: i64) {
    let (_, ago, sender, subject, preview, file, unread, starred, loaded) = mail;
    let address = format!("{}@example.org", sender.split(' ').next().unwrap_or("x"));
    let new = NewMessage {
        uid,
        envelope: Envelope {
            from: Mailbox::new(sender, &address),
            subject: subject.to_owned(),
            received: now - ago,
            size: 100,
            ..Envelope::default()
        },
        flags: Flags {
            seen: !unread,
            flagged: starred,
            ..Flags::default()
        },
        preview: preview.to_owned(),
    };
    let saved = store.save_messages(folder, std::slice::from_ref(&new));
    let key = saved.expect("saved").remove(0).expect("a new mail");
    if !loaded {
        return;
    }
    let text = if subject.contains("Jahresabrechnung") {
        BILL_TEXT.to_owned()
    } else if preview.is_empty() {
        subject.to_owned()
    } else {
        preview.to_owned()
    };
    let files: Vec<Attachment> = file
        .map(|name| Attachment {
            name: name.to_owned(),
            media_type: "application/octet-stream".to_owned(),
            size: 1,
            part: 2,
        })
        .into_iter()
        .collect();
    let body = Body {
        text: Some(text),
        ..Body::default()
    };
    store.save_body(key, &body, &files, preview).expect("saved");
}

fn folder(name: &str, role: Option<FolderRole>) -> ListedFolder {
    ListedFolder {
        name: name.to_owned(),
        role,
        delimiter: Some("/".to_owned()),
        selectable: true,
    }
}

/// The folders of an address; the first one has two of its own.
fn folders(store: &mut MailStore, account: AccountId, own: bool) {
    let mut listed = vec![
        folder("INBOX", Some(FolderRole::Inbox)),
        folder("Archiv", Some(FolderRole::Archive)),
        folder("Papierkorb", Some(FolderRole::Trash)),
    ];
    if own {
        listed.push(folder("Rechnungen", None));
        listed.push(folder("Reisen", None));
    }
    store.set_folders(account, &listed).expect("saved");
}

fn named(store: &MailStore, account: AccountId, name: &str) -> FolderId {
    let all = store.folders(account).expect("read");
    let found = all.iter().find(|folder| folder.name == name);
    found.expect("the folder").id
}

/// An order with a wide table, an honest link, one that pretends, a picture from the web and
/// two files, one of them of a kind that is not opened.
const ORDER: &str = r#"<p>Guten Tag,</p><p>Ihre Bestellung liegt bereit:</p>
<table border="1" style="border:1px solid #ccc"><tr><th>Artikel</th><th>Nummer</th><th>Menge</th><th>Einzelpreis</th><th>Summe</th></tr>
<tr><td>Ein Jahr im Garten</td><td>KE-10442-2027-0001</td><td>1</td><td>24,00&nbsp;EUR</td><td>24,00&nbsp;EUR</td></tr>
<tr><td>Notizbuch A5, liniert</td><td>KE-20817-2027-0002</td><td>3</td><td>6,50&nbsp;EUR</td><td>19,50&nbsp;EUR</td></tr></table>
<p><a href="https://buchhandlung-keller.example/bestellung/20417">Zur Bestellung</a></p>
<p><a href="https://kontoportal.example@sicher-anmelden.example/login">Zum Kontoportal</a></p>
<p><img src="https://bilder.example/titel.png" alt="Titelbild" width="600" height="200"></p>
<p>Viele Grüße<br>Buchhandlung Keller</p>"#;

/// The number of the mail with the order.
const ORDERED: i64 = 7;

fn order(store: &mut MailStore) {
    let file = |name: &str, part| Attachment {
        name: name.to_owned(),
        media_type: "application/octet-stream".to_owned(),
        size: 12_000,
        part,
    };
    let body = Body {
        html: Some(ORDER.to_owned()),
        ..Body::default()
    };
    let files = [file("Beleg.pdf", 2), file("ansicht.html", 3)];
    store
        .save_body(
            MessageKey(ORDERED),
            &body,
            &files,
            "Ihre Bestellung liegt bereit",
        )
        .expect("saved");
}

/// Fills the database in `file`, with mails that are as old as they say from `now` on, in
/// seconds since 1970.
pub fn seed(file: &Path, now: i64) {
    let mut store = MailStore::open(file).expect("a new database");
    let accounts: Vec<AccountId> = (0..ADDRESSES.len())
        .map(|at| {
            let account = store.add_account(&settings(at)).expect("saved");
            folders(&mut store, account, at == 0);
            account
        })
        .collect();
    for (uid, mail) in (1..).zip(INBOX) {
        let inbox = named(&store, accounts[mail.0], "INBOX");
        save(&mut store, inbox, uid, mail, now);
    }
    for (uid, mail) in (20..).zip(BILLS) {
        let bills = named(&store, accounts[mail.0], "Rechnungen");
        save(&mut store, bills, uid, mail, now);
    }
    order(&mut store);
}
