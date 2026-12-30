//! The one table of signs a sentence can show, and what they weigh.

use super::{
    facts::{Facts, names_a_deadline},
    words::{Word, has},
};
use crate::importance::asks_the_reader;

const REFUSAL: &[&str] = &[
    "nicht .. anbieten",
    "nicht .. stattfinden",
    "nicht .. übernehmen",
    "nicht .. annehmen",
    "nicht .. berücksichtigen",
    "fällt|fallen .. aus",
    "abgesagt",
    "abgelehnt",
    "für andere .. entschieden",
    "ausgeschlossen",
    "bleibt .. geschlossen",
    "nicht mehr .. möglich",
    "not able",
    "not .. include",
    "not .. accept*",
    "unable to",
    "cannot offer",
    "cannot .. be",
    "can't offer",
    "cancelled|canceled",
    "unfortunately .. not",
    "has|have not been",
    "not finished",
    "missing",
];
const CHANGE: &[&str] = &[
    "verschiebt|verschieben|verschoben",
    "verlegt",
    "statt",
    "instead",
    "von # .. auf #",
    "von .. # .. auf .. #",
    "from # .. to #",
    "ändert|ändern|geändert",
    "anpassen|angepasst",
    "erhöht|erhöhen|erhöhung",
    "steigt",
    "kostet ab",
    "nicht mehr",
    "ersatztermin",
    "neue|neuer|neuen termin|liefertermin",
    "changes|changed",
    "moves|moved",
    "rescheduled",
    "new .. date is",
    "neue anmeldung",
    "new sign|login",
    "no longer",
    "increases|increased",
];
/// What says that nothing changes after all.
const UNCHANGED: &[&str] = &[
    "nichts",
    "unverändert",
    "bleibt|bleiben .. gleich",
    "not changed",
    "nothing changes",
    "nicht mehr nötig|erforderlich",
    "unchanged",
];
const REQUEST: &[&str] = &[
    "bitte",
    "please",
    "könntest|kannst du",
    "könnt ihr",
    "können|könnten sie .. bitte",
    "could|can|would you",
    "let us|me know",
    "sag|sagt mir|uns",
    "schick|schickt|schicken",
    "bring mir",
    "du .. mitbringen",
    "teilen|bringen|reichen|überweisen|senden|melden sie",
    "unterschrift .. nötig|erforderlich",
    "signature .. required",
];
const RIGHT: &[&str] = &[
    "kündigen",
    "widersprechen",
    "widerrufen",
    "stornieren",
    "einwände",
    "refund*",
    "erstatt*",
    "rebook",
    "cancel",
    "zurückgeben",
];
const READY: &[&str] = &[
    "liegt|liegen .. bereit",
    "abholbereit",
    "abgeholt werden",
    "eingetroffen",
    "nötig",
    "erforderlich",
    "mitbringen",
    "bring|bringen .. mit",
    "zustimmung",
    "brauchen wir",
    "fehlt",
    "müssen sie",
    "zu zahlen",
    "you need",
    "required",
    "has|have to be",
    "ready for|to",
    "zugestellt",
    "lieferung am",
    "delivery on",
];
const NOT_NEEDED: &[&str] = &["nicht nötig|erforderlich", "not needed|required", "no need"];
/// What the reader pays or gets, in the end.
const SUM: &[&str] = &[
    "gesamtbetrag|gesamtpreis|endbetrag|rechnungsbetrag",
    "zu zahlen",
    "offen sind",
    "zusammen also",
    "nachzahlung|erstattung",
    "buchen .. ab",
    "abgebucht|eingezogen",
    "berechnen wir",
    "müssen wir .. berechnen",
    "total",
    "will charge",
    "be charged",
];
/// An appointment or an event, and when it is.
const EVENT: &[&str] = &[
    "findet|finden .. statt",
    "lade|laden .. ein",
    "invite|invited",
    "treffpunkt",
    "wir feiern|treffen|heiraten",
    "heiraten wir",
    "reserviert",
    "ersatztermin",
    "takes place",
    "make it",
];
/// What cannot wait, or goes wrong without the reader.
const PRESSING: &[&str] = &[
    "sofort",
    "dringend",
    "immediately",
    "urgent|urgently",
    "sonst",
    "andernfalls",
    "otherwise",
];
const PLEASANTRY: &[&str] = &[
    "vielen|herzlichen dank",
    "danke für|fürs",
    "thank you",
    "thanks for",
    "wünschen",
    "rabatt*",
    "gutschein*",
    "voucher",
    "discount",
    "sparen sie",
    "verlosen",
];
const ONLY_POLITE: &[&str] = &[
    "bitte beachten sie unsere",
    "antworten sie .. nicht",
    "bitte .. nicht .. antworten",
    "do not reply",
    "please note that we",
    "bitte sehen sie darin",
    "um entschuldigung|verständnis",
    "für ihr verständnis",
    "we apologise|apologize",
    "do not hesitate",
    "zögern sie nicht",
    "bei fragen",
    "if you have any questions",
];

/// One sign a sentence shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sign {
    Refusal,
    Change,
    Request,
    Deadline,
    Question,
    Amount,
    Day,
    Right,
    Ready,
    Sum,
    Event,
    Pressing,
    Time,
    Pleasantry,
    OnlyPolite,
}

impl Sign {
    pub(super) const fn points(self) -> i32 {
        match self {
            Self::Refusal => 35,
            Self::Change | Self::Event => 25,
            Self::Request | Self::Deadline => 20,
            Self::Question
            | Self::Amount
            | Self::Day
            | Self::Right
            | Self::Ready
            | Self::Sum
            | Self::Pressing => 15,
            Self::Time => 5,
            Self::Pleasantry => -20,
            Self::OnlyPolite => -30,
        }
    }

    /// Whether it asks or tells the reader to do something, which a day or amount alone
    /// does not.
    pub(super) const fn concerns_the_reader(self) -> bool {
        matches!(
            self,
            Self::Refusal | Self::Request | Self::Question | Self::Right | Self::Ready
        )
    }
}

/// The signs of one sentence, each at most once.
pub(super) fn signs(sentence: &str, words: &[Word], facts: &Facts) -> Vec<Sign> {
    let shown = [
        (Sign::Refusal, has(words, REFUSAL)),
        (Sign::Change, has(words, CHANGE) && !has(words, UNCHANGED)),
        (Sign::Request, has(words, REQUEST)),
        (Sign::Deadline, names_a_deadline(words)),
        (Sign::Question, asks_the_reader(sentence)),
        (Sign::Amount, !facts.amounts.is_empty()),
        (Sign::Day, !facts.days.is_empty()),
        (Sign::Right, has(words, RIGHT)),
        (Sign::Ready, has(words, READY) && !has(words, NOT_NEEDED)),
        (Sign::Sum, has(words, SUM)),
        (Sign::Event, has(words, EVENT)),
        (Sign::Pressing, has(words, PRESSING)),
        (Sign::Time, facts.time),
        (Sign::Pleasantry, has(words, PLEASANTRY)),
        (Sign::OnlyPolite, has(words, ONLY_POLITE)),
    ];
    let found = shown.into_iter().filter(|(_, shows)| *shows);
    found.map(|(sign, _)| sign).collect()
}
