//! The messages of Windows: what is told of new mails, taking a message away again once the
//! mail was read elsewhere, and what a click on it does.

mod message;

use std::{collections::HashMap, path::PathBuf, sync::Arc, time::Duration};

use clove_core::{
    mail::{AccountId, Action, MessageKey},
    notify::{Arrival, Notice, Notifications, notices, slept},
};
use clove_store::{Fresh, MailStore};
use gpui_kit::{AppContext as _, Context, EventEmitter, SystemNotificationResponse};
use jiff::{Timestamp, tz::TimeZone};

use crate::{clock::Clock, services::Servers};

/// How often it looks by itself, for mails whose time came and for those read meanwhile.
const LOOK: Duration = Duration::from_secs(5);

/// What the window has to do.
pub(crate) enum Told {
    /// Show this mail.
    Open(MessageKey),
    /// Show the start page, for a message about many.
    Start,
    /// A button of a message changed a mail.
    Changed,
    /// What a button asked for could not be saved.
    NotSaved,
    /// So many mails came, and Windows says nothing of them.
    Arrived(usize),
}

/// The mails a message on screen is about.
type About = Vec<(MessageKey, AccountId)>;

/// Tells Windows of new mails as long as the app runs.
pub(crate) struct Notifier {
    database: PathBuf,
    servers: Arc<dyn Servers>,
    clock: Clock,
    chosen: Notifications,
    /// When it looked last, to see that the PC slept.
    last_look: i64,
    /// When the PC woke up last.
    woke: i64,
    /// The messages that were shown and may still be there, by their tag.
    shown: HashMap<String, About>,
    /// Counts the messages about many, for their tags.
    groups: u64,
    looking: bool,
    /// Something changed while looking.
    again: bool,
}

impl EventEmitter<Told> for Notifier {}

/// What one look at the database found.
struct Found {
    fresh: Vec<Fresh>,
    /// Which mails of the shown messages are still unread.
    unread: Vec<MessageKey>,
}

impl Notifier {
    pub(crate) fn new(
        database: PathBuf,
        servers: Arc<dyn Servers>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.spawn(async move |notifier, cx| {
            loop {
                cx.background_executor().timer(LOOK).await;
                // The window is closing if it is gone.
                if notifier.update(cx, Self::look).is_err() {
                    break;
                }
            }
        })
        .detach();
        let notifier = cx.entity().downgrade();
        cx.on_system_notification_response(move |response, cx| {
            // The window is closing if it is gone.
            let _ = notifier.update(cx, |this, cx| this.answer(&response, cx));
        });
        let clock = Clock::start(cx);
        Self {
            database,
            servers,
            clock,
            chosen: Notifications::default(),
            last_look: clock.now(cx),
            woke: 0,
            shown: HashMap::new(),
            groups: 0,
            looking: false,
            again: false,
        }
    }

    /// Takes over what the user chose.
    pub(crate) fn choose(&mut self, chosen: Notifications) {
        self.chosen = chosen;
    }

    /// Looks for news, at once or right after the look that is under way.
    pub(crate) fn look(&mut self, cx: &mut Context<Self>) {
        if self.looking {
            self.again = true;
            return;
        }
        self.looking = true;
        self.again = false;
        let now = self.clock.now(cx);
        if slept(self.last_look, now) {
            self.woke = now;
        }
        self.last_look = now;
        let database = self.database.clone();
        let shown: Vec<MessageKey> = self.shown.values().flatten().map(|one| one.0).collect();
        cx.spawn(async move |notifier, cx| {
            let found = cx
                .background_spawn(async move {
                    let mut store = MailStore::open(&database)?;
                    Ok::<_, clove_store::StoreError>(Found {
                        unread: store.still_news(&shown, now)?,
                        fresh: store.take_fresh(now)?,
                    })
                })
                .await;
            // The window is closing if it is gone.
            let _ = notifier.update(cx, |this, cx| {
                this.looking = false;
                match found {
                    Ok(found) => {
                        this.take_away(&found.unread, cx);
                        this.tell(&found.fresh, now, cx);
                    }
                    Err(error) => tracing::warn!(%error, "no look for new mails"),
                }
                if this.again {
                    this.look(cx);
                }
            });
        })
        .detach();
    }

    /// Takes away the messages none of whose mails are unread any more.
    fn take_away(&mut self, unread: &[MessageKey], cx: &mut Context<Self>) {
        self.shown.retain(|tag, about| {
            let news = about.iter().any(|(key, _)| unread.contains(key));
            if !news {
                cx.dismiss_system_notification(tag).detach();
            }
            news
        });
    }

    /// Shows what is worth it of the mails that just came.
    fn tell(&mut self, fresh: &[Fresh], now: i64, cx: &mut Context<Self>) {
        let arrivals: Vec<Arrival> = fresh
            .iter()
            .map(|mail| Arrival {
                account: mail.account.0,
                at: mail.at,
                important: mail.important,
            })
            .collect();
        let time = Timestamp::from_second(now).unwrap_or_default();
        let time = time.to_zoned_datetime(TimeZone::system());
        let due = notices(&arrivals, &self.chosen, &time, self.woke);
        // A screen reader reads the messages of Windows; without one the app says it.
        if due.is_empty() && !fresh.is_empty() {
            cx.emit(Told::Arrived(fresh.len()));
        }
        for notice in due {
            let (message, about) = match notice {
                Notice::One(place) => {
                    let mail = &fresh[place];
                    (message::one(mail, &self.chosen), vec![mail])
                }
                Notice::Many { mails, important } => {
                    self.groups += 1;
                    let about: Vec<_> = mails.iter().map(|&place| &fresh[place]).collect();
                    let tag = format!("mails-{}", self.groups);
                    (message::many(tag, about.len(), important), about)
                }
            };
            let about = about.iter().map(|mail| (mail.key, mail.account)).collect();
            self.shown.insert(message.tag.to_string(), about);
            cx.show_system_notification(message);
        }
    }

    /// Does what a click on a message asks for.
    fn answer(&mut self, response: &SystemNotificationResponse, cx: &mut Context<Self>) {
        let Some(about) = self.shown.remove(response.tag.as_ref()) else {
            return;
        };
        let action = match response.action_id.as_deref() {
            Some(message::READ) => Action::SetSeen(true),
            Some(message::ARCHIVE) => Action::Archive,
            _ => {
                return match about[..] {
                    [(key, _)] => cx.emit(Told::Open(key)),
                    _ => cx.emit(Told::Start),
                };
            }
        };
        let written = MailStore::open(&self.database).and_then(|mut store| {
            for &(key, _) in &about {
                store.apply(key, action)?;
            }
            Ok(())
        });
        if let Err(error) = written {
            tracing::warn!(%error, "what a message asked for was not saved");
            cx.emit(Told::NotSaved);
            return;
        }
        for (_, account) in about {
            self.servers.push(account);
        }
        cx.emit(Told::Changed);
    }
}
