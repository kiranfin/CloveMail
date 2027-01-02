//! Invented mails for the trial. None of them is real.

pub struct Mail {
    pub sender: &'static str,
    pub subject: &'static str,
    /// Two lines of preview, shown for unread mails without a file.
    pub preview: &'static str,
    pub file: Option<&'static str>,
    /// Which of the three invented addresses it arrived at.
    pub address: usize,
    pub time: String,
    pub unread: bool,
    pub starred: bool,
}

/// One entry of the list: the top of the page, the name of a day or a mail.
pub enum Row {
    Top,
    Day(&'static str),
    Mail(Box<Mail>),
}

const SENDERS: [&str; 7] = [
    "Prüfungsamt",
    "Miriam Vogt",
    "Stadtwerke Lindenau",
    "Emre Aydin",
    "Lea Brandt",
    "Buchhandlung Keller",
    "Tom Hartwig",
];
const SUBJECTS: [&str; 7] = [
    "Anmeldung zur Klausur",
    "Silvester: wer bringt was mit?",
    "Ihre Jahresabrechnung 2026",
    "Entwurf für die Startseite",
    "Angebot ist freigegeben",
    "Ihre Bestellung liegt bereit",
    "Fotos von der Wanderung",
];
const PREVIEWS: [&str; 4] = [
    "Die Anmeldung ist nur noch bis zum 8. Januar möglich. Danach ist keine Teilnahme mehr möglich.",
    "Hallo, wir planen gerade das Essen für Silvester. Sagst du mir bis morgen Abend, ob du kommst?",
    "Zwei Ihrer Bücher sind am Montag fällig. Sie können die Ausleihe einmal verlängern, wenn Sie.",
    "Daraus ergibt sich eine Nachzahlung. Wir buchen den Betrag am 15. Januar von Ihrem Konto ab.",
];
const DAYS: [&str; 5] = ["Heute", "Gestern", "Letzte Woche", "Dezember", "November"];

pub fn rows(count: usize) -> Vec<Row> {
    let mut rows = vec![Row::Top];
    for index in 0..count {
        let first_of_day = [0, 4, 11, 30, 180].iter().position(|&at| at == index);
        if let Some(day) = first_of_day {
            rows.push(Row::Day(DAYS[day]));
        }
        let unread = index % 3 != 2 && index % 7 < 4;
        rows.push(Row::Mail(Box::new(Mail {
            sender: SENDERS[index % SENDERS.len()],
            subject: SUBJECTS[index % SUBJECTS.len()],
            preview: PREVIEWS[index % PREVIEWS.len()],
            file: (unread && index % 5 == 2).then_some("Jahresabrechnung_2026.pdf"),
            address: index % 3,
            time: format!("{:02}:{:02}", 23 - index % 24, index * 7 % 60),
            unread,
            starred: index % 11 == 3,
        })));
    }
    rows
}
