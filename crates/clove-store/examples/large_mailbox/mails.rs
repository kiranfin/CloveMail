//! The made up mails. Every run makes the same ones, apart from their dates, which end today.

use std::fmt::Write as _;

use clove_core::mail::{Body, Envelope, Flags, Mailbox};
use clove_store::NewMessage;

const SYLLABLES: [&str; 24] = [
    "an", "bel", "cho", "dra", "ein", "fon", "gru", "hal", "ich", "jun", "kel", "lum", "mö", "nor",
    "ö", "pel", "qui", "rech", "sta", "tel", "ün", "ver", "wol", "zug",
];
/// How many people and lists write.
const SENDERS: usize = 3000;
const TEXT_WORDS: usize = 150;
/// The paragraphs of a mail with a layout, about 30 KB as most newsletters are.
const PARAGRAPHS: usize = 40;

/// The same made up words in every run.
pub struct Dice(pub u64);

impl Dice {
    pub fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % limit as u64).unwrap_or_default()
    }

    /// Some words are far more common than others, as in real mails.
    fn word(&mut self) -> String {
        let spread = 1 + self.below(30_000);
        let mut number = self.below(spread);
        let mut word = String::new();
        loop {
            word.push_str(SYLLABLES[number % SYLLABLES.len()]);
            number /= SYLLABLES.len();
            if number == 0 {
                return word;
            }
        }
    }

    fn words(&mut self, count: usize) -> String {
        let words: Vec<String> = (0..count).map(|_| self.word()).collect();
        words.join(" ")
    }
}

/// A mail to `to`, received at `received`. Most are read, a few have a star, some are of a
/// list and some ask for something, so that the judging has work to do.
pub fn mail(dice: &mut Dice, uid: u32, to: &str, received: i64) -> NewMessage {
    let sender = dice.below(SENDERS);
    let bulk = sender.is_multiple_of(3);
    let subject = match dice.below(10) {
        0 => format!("{} bis Freitag?", dice.words(3)),
        _ => dice.words(6),
    };
    NewMessage {
        uid,
        envelope: Envelope {
            message_id: Some(format!("{uid}.{received}@made.up")),
            from: Mailbox::new(
                &format!("Person {sender}"),
                &format!("p{sender}@example.net"),
            ),
            to: vec![Mailbox::new("Jo", to)],
            subject,
            list: bulk.then(|| format!("list{sender}.example.net")),
            bulk,
            received,
            size: 30_000,
            ..Envelope::default()
        },
        flags: Flags {
            seen: dice.below(20) > 0,
            flagged: dice.below(200) == 0,
            ..Flags::default()
        },
        preview: dice.words(14),
    }
}

/// What a mail says: plain words, or for every second one a layout as well.
pub fn body(dice: &mut Dice, layout: bool) -> Body {
    let html = layout.then(|| {
        let mut html = String::from("<html><body><table width=\"600\">");
        for _ in 0..PARAGRAPHS {
            let (heading, text) = (dice.words(4), dice.words(60));
            let (number, link) = (dice.below(1000), dice.words(3));
            // Writing into a `String` cannot fail.
            let _ = write!(
                html,
                "<tr><td style=\"padding:12px\"><h2>{heading}</h2><p>{text} \
                 <a href=\"https://example.net/{number}\">{link}</a></p></td></tr>"
            );
        }
        html + "</table></body></html>"
    });
    Body {
        text: Some(dice.words(TEXT_WORDS)),
        html,
        ..Body::default()
    }
}
