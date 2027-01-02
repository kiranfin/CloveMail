//! Where the user is on the phone, and what "back" does there. Nothing here draws, so that
//! every step is tested on its own and the same state can be written down and read again.

use serde::{Deserialize, Serialize};

/// One screen of the app. Numbers are those of the database.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Page {
    /// What matters today.
    Start,
    /// The inbox of all addresses, or of the one with this number.
    Inbox(Option<i64>),
    /// A folder of an address.
    Folder {
        /// Of which address.
        account: i64,
        /// Which one.
        folder: i64,
    },
    /// One mail.
    Reader(i64),
    /// The search.
    Search,
    /// A step of adding an address.
    Setup(Step),
}

/// The pages of adding an address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Step {
    /// Which address.
    Address,
    /// Its password.
    Password,
    /// The servers, for a provider that is not known.
    Server,
    /// What it is called, once it works.
    Name,
}

/// What rises from the lower edge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sheet {
    /// What can be done with the page that is shown.
    More,
    /// What can be done with a folder, named here.
    About(String),
    /// What can be done with an address.
    Address(i64),
    /// The question before an address is removed.
    Remove(i64),
    /// Who keeps the mails of the address being added.
    Providers,
    /// The color schemes.
    Looks,
    /// What a tap in a mail brought up: a link, a paragraph, a picture or a file.
    Asked,
    /// All links of the mail that is read.
    Links,
}

/// What a step back ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Back {
    /// The keyboard has to close.
    Keyboard,
    /// Something in the app closed, the view has to be drawn anew.
    Handled,
    /// There is nothing left, Android takes over.
    Leave,
}

/// The whole of where the user is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Nav {
    /// The pages on top of each other, the shown one last. Never empty.
    pages: Vec<Page>,
    /// The sheet that is open.
    pub sheet: Option<Sheet>,
    /// Whether the side panel is uncovered.
    pub side: bool,
    /// The address whose folders are unfolded in the side panel.
    pub unfolded: Option<i64>,
    /// The mails picked by a long press; picking is on while there are any.
    pub picked: Vec<i64>,
    /// What was typed into the search.
    pub query: String,
    /// Whether the mail that is read is being looked through.
    pub finding: bool,
}

impl Default for Nav {
    fn default() -> Self {
        Self {
            pages: vec![Page::Start],
            sheet: None,
            side: false,
            unfolded: None,
            picked: Vec::new(),
            query: String::new(),
            finding: false,
        }
    }
}

impl Nav {
    /// The page that is shown.
    #[must_use]
    pub fn page(&self) -> &Page {
        // The stack always holds the page below all others.
        self.pages.last().unwrap_or(&Page::Start)
    }

    /// The page whose mails are listed, also while one of them is read.
    #[must_use]
    pub fn listing(&self) -> Page {
        let lists =
            |page: &&Page| matches!(page, Page::Inbox(_) | Page::Folder { .. } | Page::Search);
        let found = self.pages.iter().rev().find(lists);
        found.cloned().unwrap_or(Page::Inbox(None))
    }

    /// Takes the pages of adding an address off the stack.
    pub fn leave_setup(&mut self) {
        self.sheet = None;
        self.pages.retain(|page| !matches!(page, Page::Setup(_)));
    }

    /// Puts `page` on top, so that back returns from it.
    pub fn open(&mut self, page: Page) {
        self.close_all();
        if *self.page() != page {
            self.pages.push(page);
        }
    }

    /// Goes to one of the two places of the dock, which do not pile up.
    pub fn switch_to(&mut self, page: Page) {
        self.close_all();
        self.pages = vec![Page::Start];
        if page != Page::Start {
            self.pages.push(page);
        }
    }

    /// Picks or unpicks a mail.
    pub fn pick(&mut self, mail: i64) {
        match self.picked.iter().position(|&picked| picked == mail) {
            Some(at) => {
                self.picked.remove(at);
            }
            None => self.picked.push(mail),
        }
    }

    /// One step back: keyboard, sheet, side panel, looking through a mail, picking, page,
    /// Start, out of the app.
    pub fn back(&mut self, keyboard: bool) -> Back {
        if keyboard {
            return Back::Keyboard;
        }
        if self.sheet.take().is_some() {
        } else if self.side {
            self.side = false;
        } else if self.finding {
            self.finding = false;
        } else if !self.picked.is_empty() {
            self.picked.clear();
        } else if self.pages.len() > 1 {
            if self.pages.pop() == Some(Page::Search) {
                self.query.clear();
            }
        } else {
            return Back::Leave;
        }
        Back::Handled
    }

    /// Makes what was read from a file usable, whatever it held.
    #[must_use]
    pub fn repaired(mut self) -> Self {
        // What was typed there is gone.
        self.leave_setup();
        if self.pages.first() != Some(&Page::Start) {
            self.pages.insert(0, Page::Start);
        }
        self
    }

    fn close_all(&mut self) {
        self.sheet = None;
        self.side = false;
        self.finding = false;
        self.picked.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn back_goes_through_everything_in_its_order() {
        let mut nav = Nav::default();
        nav.switch_to(Page::Inbox(None));
        nav.open(Page::Folder {
            account: 1,
            folder: 2,
        });
        nav.pick(3);
        nav.side = true;
        nav.sheet = Some(Sheet::More);

        assert_eq!(nav.back(true), Back::Keyboard);
        assert_eq!(nav.sheet, Some(Sheet::More));
        assert_eq!(nav.back(false), Back::Handled);
        assert_eq!((nav.sheet.clone(), nav.side), (None, true));
        assert_eq!(nav.back(false), Back::Handled);
        assert_eq!((nav.side, nav.picked.len()), (false, 1));
        assert_eq!(nav.back(false), Back::Handled);
        assert_eq!(nav.picked, [0_i64; 0]);
        assert_eq!(nav.back(false), Back::Handled);
        assert_eq!(*nav.page(), Page::Inbox(None));
        assert_eq!(nav.back(false), Back::Handled);
        assert_eq!(*nav.page(), Page::Start);
        assert_eq!(nav.back(false), Back::Leave);
    }

    #[test]
    fn back_ends_looking_through_a_mail_before_leaving_it() {
        let mut nav = Nav::default();
        nav.open(Page::Reader(1));
        nav.finding = true;

        assert_eq!(nav.back(false), Back::Handled);
        assert_eq!((nav.finding, nav.page().clone()), (false, Page::Reader(1)));
    }

    #[test]
    fn the_places_of_the_dock_do_not_pile_up() {
        let mut nav = Nav::default();
        nav.switch_to(Page::Inbox(None));
        nav.open(Page::Reader(1));
        nav.switch_to(Page::Inbox(Some(1)));

        assert_eq!(nav.back(false), Back::Handled);
        assert_eq!(*nav.page(), Page::Start);
    }

    #[test]
    fn a_page_is_not_put_on_itself() {
        let mut nav = Nav::default();
        nav.open(Page::Search);
        nav.open(Page::Search);

        nav.back(false);

        assert_eq!(*nav.page(), Page::Start);
    }

    #[test]
    fn picking_twice_unpicks() {
        let mut nav = Nav::default();
        nav.pick(1);
        nav.pick(2);
        nav.pick(1);
        assert_eq!(nav.picked, [2]);
    }

    #[test]
    fn leaving_the_search_forgets_what_was_typed() {
        let mut nav = Nav::default();
        nav.open(Page::Search);
        nav.query = "abr".into();

        nav.back(false);

        assert_eq!(nav.query, "");
    }

    #[test]
    fn the_list_below_a_mail_stays_the_one_listed() {
        let mut nav = Nav::default();
        nav.switch_to(Page::Inbox(Some(2)));
        nav.open(Page::Reader(1));

        assert_eq!(nav.listing(), Page::Inbox(Some(2)));
    }

    #[test]
    fn what_was_being_set_up_does_not_come_back() {
        let mut nav = Nav::default();
        nav.open(Page::Setup(Step::Address));
        nav.open(Page::Setup(Step::Password));

        assert_eq!(*nav.repaired().page(), Page::Start);
    }

    #[test]
    fn a_stack_without_the_start_gets_it_back() {
        let broken = Nav {
            pages: Vec::new(),
            ..Nav::default()
        };
        assert_eq!(*broken.repaired().page(), Page::Start);
    }
}
