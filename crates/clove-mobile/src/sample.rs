//! Invented mails, until the phone fetches real ones. Nothing here is from a person.

mod day;

pub use day::Day;

/// Where a mail lies.
pub const INBOX: &str = "Eingang";
/// Where archived mails go.
pub const ARCHIVE: &str = "Archiv";
/// Where deleted mails go.
pub const TRASH: &str = "Papierkorb";
/// A folder of the first address.
pub const BILLS: &str = "Rechnungen";
/// Another one.
pub const TRAVEL: &str = "Reisen";

/// One invented address.
#[derive(Debug, Clone, Copy)]
pub struct Address {
    pub name: &'static str,
    pub mail: &'static str,
    pub glyph: &'static str,
}

/// The addresses, in the order of their colors.
pub const ADDRESSES: [Address; 3] = [
    Address {
        name: "Privat",
        mail: "privat@example.de",
        glyph: "start",
    },
    Address {
        name: "Studium",
        mail: "studium@example.de",
        glyph: "cap",
    },
    Address {
        name: "Projekte",
        mail: "projekte@example.de",
        glyph: "code",
    },
];

/// One invented mail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mail {
    pub id: u32,
    /// The number of its address.
    pub address: usize,
    pub sender: &'static str,
    pub subject: &'static str,
    pub preview: &'static str,
    pub file: Option<&'static str>,
    /// The heading it stands below.
    pub day: Day,
    pub date: &'static str,
    pub folder: &'static str,
    pub unread: bool,
    pub starred: bool,
}

#[allow(clippy::too_many_arguments)]
fn mail(
    id: u32,
    address: usize,
    sender: &'static str,
    subject: &'static str,
    preview: &'static str,
    day: Day,
    date: &'static str,
) -> Mail {
    Mail {
        id,
        address,
        sender,
        subject,
        preview,
        file: None,
        day,
        date,
        folder: INBOX,
        unread: false,
        starred: false,
    }
}

fn unread(mut mail: Mail) -> Mail {
    mail.unread = true;
    mail
}

fn with_file(mut mail: Mail, file: &'static str) -> Mail {
    mail.file = Some(file);
    mail
}

fn starred(mut mail: Mail) -> Mail {
    mail.starred = true;
    mail
}

fn filed(mut mail: Mail, folder: &'static str) -> Mail {
    mail.folder = folder;
    mail
}

fn today() -> [Mail; 4] {
    [
        unread(mail(
            1,
            1,
            "Prüfungsamt",
            "Anmeldung zur Klausur",
            "Die Anmeldung ist nur noch bis zum 8. Januar möglich. Danach ist keine Teilnahme mehr möglich.",
            Day::Today,
            "09:12",
        )),
        unread(mail(
            2,
            0,
            "Miriam Vogt",
            "Silvester: wer bringt was mit?",
            "Hallo, wir planen gerade das Essen für Silvester. Sagst du mir bis morgen Abend, ob du Nachtisch oder Getränke mitbringst?",
            Day::Today,
            "08:47",
        )),
        with_file(
            unread(mail(
                3,
                0,
                "Stadtwerke Lindenau",
                "Ihre Jahresabrechnung 2026",
                "Ihre Abrechnung für das Jahr 2026 liegt bei.",
                Day::Today,
                "08:30",
            )),
            "Jahresabrechnung_2026.pdf",
        ),
        starred(mail(
            4,
            2,
            "Emre Aydin",
            "Entwurf für die Startseite",
            "",
            Day::Today,
            "08:04",
        )),
    ]
}

fn yesterday() -> [Mail; 4] {
    [
        with_file(
            mail(
                5,
                2,
                "Lea Brandt",
                "Angebot ist freigegeben",
                "",
                Day::Yesterday,
                "17:20",
            ),
            "Angebot.pdf",
        ),
        unread(mail(
            6,
            1,
            "Bibliothek",
            "Leihfrist endet am 4. Januar",
            "Zwei Ihrer Bücher sind am Montag fällig. Sie können die Ausleihe einmal verlängern.",
            Day::Yesterday,
            "15:10",
        )),
        mail(
            7,
            0,
            "Buchhandlung Keller",
            "Ihre Bestellung liegt bereit",
            "",
            Day::Yesterday,
            "14:02",
        ),
        with_file(
            mail(
                8,
                0,
                "Tom Hartwig",
                "Fotos von der Wanderung",
                "",
                Day::Yesterday,
                "11:45",
            ),
            "Wanderung.zip",
        ),
    ]
}

fn last_week() -> [Mail; 4] {
    [
        mail(
            9,
            1,
            "Lerngruppe Statistik",
            "Treffen am Montag um 14 Uhr",
            "",
            Day::LastWeek,
            "28. Dez.",
        ),
        with_file(
            mail(
                10,
                1,
                "Studienbüro",
                "Ihr Semesterticket ab April",
                "",
                Day::LastWeek,
                "22. Dez.",
            ),
            "Ticket.pdf",
        ),
        mail(
            11,
            1,
            "Mensa Lindenau",
            "Öffnungszeiten über die Feiertage",
            "",
            Day::LastWeek,
            "21. Dez.",
        ),
        mail(
            12,
            0,
            "Sportverein",
            "Neue Hallenzeiten",
            "",
            Day::LastWeek,
            "20. Dez.",
        ),
    ]
}

fn bills() -> [Mail; 3] {
    [
        filed(
            with_file(
                mail(
                    13,
                    0,
                    "Nordnetz Mobilfunk",
                    "Rechnung Dezember",
                    "",
                    Day::December,
                    "27. Dez.",
                ),
                "Rechnung.pdf",
            ),
            BILLS,
        ),
        filed(
            with_file(
                mail(
                    14,
                    0,
                    "Hausverwaltung Ost",
                    "Nebenkosten 2025",
                    "",
                    Day::December,
                    "14. Dez.",
                ),
                "Nebenkosten.pdf",
            ),
            BILLS,
        ),
        filed(
            with_file(
                mail(
                    15,
                    0,
                    "Fahrradwerk",
                    "Rechnung für die Inspektion",
                    "",
                    Day::December,
                    "2. Dez.",
                ),
                "Inspektion.pdf",
            ),
            BILLS,
        ),
    ]
}

/// All invented mails, the newest first.
pub fn mails() -> Vec<Mail> {
    today()
        .into_iter()
        .chain(yesterday())
        .chain(last_week())
        .chain(bills())
        .collect()
}
