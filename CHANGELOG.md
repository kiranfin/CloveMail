# Changelog

## 1.0.0

- The first stable version. It does what 0.9.4 did, and it is no longer marked as a pre-release.

## 0.9.4

- Clove Mail may no longer be sold: the Commons Clause now comes on top of the MIT license. Using,
  changing and sharing it stays free. Versions up to 0.9.3 stay under the plain MIT license.

## 0.9.3

- Fixed: pictures from the web were fetched after "Bilder laden" but never shown, their boxes
  stayed empty.
- "Bilder automatisch laden" in the settings under "Lesen" loads pictures from the web as soon as
  a mail opens. It is off by default, and spam never loads them by itself.
- Writing a mail, "Von" shows only the chosen address. A click opens the list of all addresses,
  instead of all of them standing above the mail.
- The list of mails starts with the newest 200 and takes on the next 200 at its end, which shows
  three moving dots for a moment. "Alle
  auswählen", the counts and the keys still go by all mails.
- "Auswählen" above the list gives every mail a box, and one above them ticks all. Mails can be
  picked with the mouse alone, without `Ctrl` or `Shift`. "Fertig" or `Escape` takes the boxes away,
  and `Space` ticks the row the keys are on. Beside the box over all stands how many are ticked.
- A second click on an opened address in the side panel closes its folders again. Closing folds them
  away, as opening unfolds them.
- A second click on the open mail closes it, and so does `Escape`. The arrow keys go on from there.
- HTML mails are arranged much more like in a browser: style sheets with tags, classes and ids are
  read, columns line up across rows, no column gets narrower than its longest word, boxes keep their
  spacing, borders, rounded corners and width, and a blocked icon is a quiet box instead of a strip
  of letters. Tables with the old `border` attribute show their lines, thin rows become a line, and
  font sizes in points, as Word writes them, count.
- In a dark scheme mails are dark too. "Hell anzeigen" below a mail shows it on light paper, for the
  ones that look wrong.
- Fixed: the sign of the address on a sender's circle had colored pixels around its dark ring.

## 0.9.2

- Fixed: the search for a newer version found nothing, as GitHub leaves pre-releases out of its
  "latest" release and every version below 1.0.0 is one. Clove Mail now reads the list of releases,
  so the dialog about a new version comes up at the start again. 0.9.0 and 0.9.1 cannot find updates
  this way and need one installation by hand.

## 0.9.1

Getting ready for 1.0.0. A database of 0.9.0 is upgraded (database version 23).

- The side panel remembers which addresses and folders are open.
- Folders can be hidden with the right button. "Ordner verwalten" in the menu of an address lists all
  of them, brings hidden ones back, and renames, deletes and makes folders. Hiding only changes what
  the side panel shows.
- The rules of an address moved into its dialog, as the tab "Regeln". The menu, the settings and
  `Ctrl+Shift+E` open it there. Changes to rules count at once.
- Fixed: `Ctrl+K` no longer goes to the search behind an open dialog.
- Favorites: "Als Favorit" puts a folder at the top of the side panel, and it stays in its address.
- Addresses can be put in order, by dragging, with "Nach oben" and "Nach unten" in their menu, or with
  `Ctrl+Shift+Up` and `Down`. `Ctrl+2` to `9` follow that order.
- Folders can be put in order in the same ways, also inbox, sent, trash and the like, among those on
  the same level, in the side panel and on the tab "Ordner", where two arrows on each line do it too.
  On the inbox line the keys move the
  address. The server keeps its folders as they are.
- The provider of an address can be picked: Google, Microsoft, GMX, WEB.DE, iCloud, Yahoo, T-Online or
  another one. An own domain at one of them then gets its servers. iCloud, Yahoo and T-Online are new.
- Clove Mail is free software under the MIT license. "Einstellungen", "Über Clove Mail" shows the
  version, what changed and the software it is built from.
- Uninstalling asks whether mails, settings and passwords should be removed too. They stay unless
  you say yes.
- Fixed after a security review: the log no longer takes lines of libraries, which could name a link
  or a file of a mail. The original view in the browser is told not to look up linked hosts ahead,
  and loading pictures refuses further kinds of addresses of the own network.
- Clove Mail updates itself. At the start it asks GitHub for a newer version and offers it with its
  notes; the installer only runs if its signed checksum fits. A waiting mail is asked about first.
  "Einstellungen", "Updates" searches by hand and can switch the search at the start off. The
  portable program leads to the download page.
- Fixed: a click on "Start" no longer draws a blue frame around the whole start page. It shows
  only when you get there with the keyboard.
- Screen readers are told the links, lists, quotes and picture descriptions of a mail. New mails,
  errors and "Gesendet" are announced once.
- `Ctrl` and `+`, `-`, `0` make the text of mails larger, smaller or normal again, from 80 to 200 %.
- "Weniger Bewegung" follows Windows until you choose. With high contrast in Windows the app offers
  the scheme "Schwarz".
- The mark of an address on a sender's picture has its sign, not only its color.
- In a narrow window the toolbar shows icons instead of overlapping, and the smallest window fits
  on small screens.
- Everything can be done with the keyboard. New keys: `F1` shows all of them, `F5` fetches now,
  `F6` and `Shift+F6` go through the areas of the window, `Ctrl+1` to `9` open the start page and
  the addresses, `Ctrl+Shift+PageUp` and `PageDown` move a draft tab, `Shift+F10` opens a menu and
  `Ctrl+B` makes text bold while writing. `Ctrl+Z` takes back the last action from anywhere.
- The toolbar, the search button and a long mail are reached with the keyboard, and the new
  button "Links" below a mail lists where it leads. The keyboard stays where it was after a
  dialog, a menu or the last mail of a list is gone.
- In the text of a new mail `Tab` now goes to the next control instead of indenting.
- Fixed: large mailboxes stay quick. Picking all mails of a long list no longer freezes the window, scrolling
  through picked mails stays smooth, and the app rests when nothing happens.
- A mail over 50 MB is no longer fetched by itself, only when it is opened.
- Fixed: a screen reader reads the text of a mail. Before, it found only the buttons of a mail, not
  its paragraphs and headings.
- Fixed: a mail made for it can no longer close or freeze the app. Very large, very slow or very
  deeply nested HTML is shown as bare text, and very long mails are cut, with the original to open
  in the browser.
- A picture that would need too much memory is not decoded, and the pictures of one mail share one
  limit.
- The tooltip of a link warns and names the real host if the address can be taken for another one,
  because of a name before an `@` or letters of another alphabet that look like Latin ones.
- A mail keeps at most 1000 recipients per field, 100 references and 500 files.
- After sleep or a change of network every address connects anew within seconds, and a broken line
  is made anew once before anything is said.
- A full mailbox and a full disk are named as such.
- A damaged database can be made anew from the app: addresses, rules, drafts and waiting mails are
  carried over, the mails come from the server again, and the old file is kept.
- Clove Mail starts only once per data folder. A second start says so, so that no mail is sent twice.
- A login page of a hotel network is reported as no secure connection, also on a port with
  `STARTTLS`.

## 0.9.0

Polish before 1.0.0. A database of 0.8.0 is upgraded, with a copy of before kept beside it
(database version 21).

- Fixed: your own addresses are suggested as recipients without a name, instead of one such as
  "Microsoft Outlook" taken from a test mail.
- Fixed: the app no longer closes when "Benachrichtigungen" or "Startseite" in the settings, or
  "Warum hier?", say the same thing twice.
- Fixed: cut off text in buttons keeps the lower part of letters such as "g".
- The picture of the start page is no longer scaled up in wide windows, so the moon stays whole.
  Where it does not fit in full height, it is left out.
- A dialog without buttons has no empty room below it.
- The tools for mails stay on every page. Beside the list of mails they are grey.
- Settings and rules open as a large window above the page instead of replacing it. `Escape` closes
  what is on top, and the settings open where they were left.
- "Regel aus Mail" opens only the editor, above the list of mails.
- While settings or rules are open, keys no longer send, close or move what lies below them.
- "Entwürfe" is a list with a preview, like the inbox. A click shows a draft, a double click,
  `Enter` or "Weiterschreiben" goes on writing, and `Del` or "Verwerfen" throws it away after the
  question.
- Drafts that only the server has can be previewed and discarded too. Pictures from the web stay
  blocked in them.
- "Papierkorb leeren" in the menu of the trash and above its list deletes all of its mails for
  good, after asking.
- The settings have a section "Papierkorb": each address can empty its trash by itself, every one
  day to 52 weeks, off by default. It happens while Clove Mail runs, and switches itself off if
  another folder becomes the trash.
- A rule can move mails to the trash and delete them for good after 1 to 365 days there. A mail
  that is taken out of the trash before then stays.
- The app moves instead of jumping: dialogs and menus rise into place, pages, drafts and the
  sections of the settings slide up, an opened mail comes in part by part, and the rows of the
  lists one after the other. The side panel and the marked option of a choice glide, folders and
  the open line of the start page unfold, and a ticked off line folds away. Nothing waits for it,
  and "Weniger Bewegung" switches it all off.
- "Lädt" only shows where reading takes longer than a moment.

## 0.8.0

Better sentences at a glance.

- "Auf einen Blick" knows more wordings, in German and English: something that is due, ends or
  expires, a delay, a closure or a cancelled lesson, a new monthly amount, an acceptance and
  something ready to collect. Stored mails are judged again once.

## 0.7.0

The sentences of a mail that matter, at a glance. A database of 0.6.0 is upgraded, with a copy of
before kept beside it (database version 19).

- "Auf einen Blick": above a longer mail stand up to three of its sentences that matter, word for
  word and chosen by fixed rules. A click on one scrolls to it and marks it for a moment. None are
  shown for spam, forged senders, mails with a code to sign in and own mails.
- The open line of the start page shows the strongest of these sentences in quotation marks, and
  the first words of the mail only where there is none.
- A new section "Lesen" in the settings switches "Auf einen Blick" off, above mails and on the
  start page. It is on by default.
- Sentences are told apart better: "Dr. Seidel" or "z. B." no longer cut one in two, and a new one
  can start behind a date such as "31.01.". This also changes which questions count for
  importance, so stored mails are judged again once.

## 0.6.0

What matters today, a look of your own and notifications. A database of 0.5.0 is upgraded, with a
copy of before kept beside it (database version 18).

- Windows notifications for new mails, by default only for important ones, with sender and
  subject and the buttons "Gelesen" and "Archivieren". A click opens the mail. More than three
  at once become one. None during the first fetch, after the PC slept or for mails older than 15
  minutes, and one goes away once its mail was read elsewhere. A mail put aside is told of when
  it comes back.
- Settings for them: all, important or none, "Inhalt verbergen", on or off per address and quiet
  times by day and hour. They come only while Clove Mail is running.
- The installer offers to start Clove Mail with Windows. It is off by default, an update keeps
  your choice and uninstalling removes it.
- A page "Einstellungen" (`Ctrl+,` or the "File" menu) with addresses, writing, rules and spam,
  start page, language and motion. It can be used with the keys alone. The spam filter moved
  there from its dialog.
- The senders that are "Immer wichtig" or "Nie wichtig" are listed there and can be removed.
- A page "Gestalten" behind the toolbar button, instead of the menu it had: six moods as small
  pictures, and color scheme, accent (also from a color wheel), typeface, icons, corners and
  picture one by one. Everything changes at once, "Zurück" takes back what was changed since the
  page was opened, and one mix of your own can be saved as a mood.
- A color of your own can now be read in every scheme, also on menus and in selected rows. The
  page says where it is shown lighter or darker than chosen.
- A start page with the mails that matter today: a line for each with why it is there and its
  deadline, to tick off, read or answer, also with the keys (arrows, `Enter`, `Space`, `Ctrl+Z`).
  A mail stays for 14 days until it is answered, archived, deleted, ticked off or put aside.
- Put a mail aside from the start page: "Morgen erinnern", or this evening, next week or a day
  of your choice. It leaves the start page and the inbox, waits under "Morgen und später" and
  comes back by itself, on an answer in its conversation or when you bring it back.
- "Warum hier?" shows each sign of a mail with its points and the sum. "Immer wichtig" and "Nie
  wichtig" say it for the sender, and can be taken back.
- Two new actions for rules: "Ist wichtig" and "Ist nicht wichtig".
- "Du wartest auf Antwort": mark a mail while you write it, or later in the sent folder by the
  right button. It stands beside the start page until an answer comes.
- Codes to sign in of the last 30 minutes stand above the list, to copy.
- "Kann warten" counts the other new mails by kind and opens each as a list.
- The page says while mail is fetched for the first time, and how old it is when an address
  cannot be reached.
- Rules for what matters: each mail gets points for what it shows, such as an answer to yours, a
  known sender, a deadline or a question to you, and keeps the reasons.
- Dates and deadlines are read in German and English, from the day the mail was sent.
- Codes to sign in are found, and mails that can wait are sorted by kind.
- Every mail is judged in the background and the result is kept with it, again after a star,
  an answer, the content, the spam filter, your addresses or the rules themselves change it.
  Mails saved before the update do not say whether
  they are newsletters without a mailing list or were marked as urgent.

## 0.5.0

Folders, rules, search and spam. A database of 0.4.0 is upgraded, with a copy of before kept
beside it (database version 13).

- Every folder of an address is synced, with its use (inbox, drafts, sent, archive, spam, trash)
  as the server marks it or by its usual English or German name. Views that only repeat other
  folders, such as "All Mail" of Gmail, are left out.
- Each address in the side panel opens to its folders, with their unread mails: inbox, drafts,
  sent, archive, spam and trash first, then your own as a tree. A click shows the mails of a
  folder, and the drafts folder shows the drafts of that address. The list is walked with the
  arrow keys, and only the folders on screen are drawn.
- A folder that is opened is looked at right away, and so is one where you changed something.
  The sent folder lists whom each mail went to. In the archive and the trash, the action that
  would move a mail where it already is stays off.
- The inbox is still watched live. The other folders are looked through every 15 minutes on a
  connection of their own, and only those that changed are read. Servers with `CONDSTORE` send
  only the flags that changed.
- An account has at most three connections open at once.
- Mails move to another folder of their address by dragging them onto it, or with "Verschieben"
  (`Ctrl+Shift+V` or the right button), which searches the folders while you type. Moving also
  works on servers without `MOVE` or `UIDPLUS`, and never removes a mail that was not meant.
- Several mails are picked with `Shift`, `Ctrl`, `Ctrl+A` and `Shift` with the arrows. Archiving,
  deleting, moving and marking work on all of them.
- A move can be taken back for a few seconds, from the message at the bottom or with `Ctrl+Z`.
- Folders are made, renamed (`F2`) and deleted (`Delete`) from the side panel, with umlauts too.
  The mails of a deleted folder go to the trash first. Folders with a use or with folders below
  them cannot be deleted.
- "Verwenden als" in the menu of a folder says which one is for drafts, sent mails, the archive,
  spam or the trash, if the server got it wrong.
- Search over every folder of every address, with `Ctrl+K` or the field in the toolbar. Results
  come while typing and the found words are marked. It finds by the beginning of words, whatever
  the accents, and a mail in several folders is listed once. With 100,000 made up mails an answer
  takes under 100 ms (`cargo run --release -p clove-store --example search_speed`).
- Filters are chips above the results ("Von", "An", "Mit Anhang", "Zeitraum", "Ordner",
  "Ungelesen") and can be typed in German or English (`von:`, `an:`, `betreff:`, `hat:anhang`,
  `ist:ungelesen`, `ordner:`, `nach:`, `vor:`).
- "Auch auf dem Server suchen" also finds in the texts older than 90 days, which are not on this
  PC. What you search for is neither saved nor logged.
- `Ctrl+F` looks through the open mail. `Enter` and `Shift+Enter` step through the matches and
  `Esc` closes.
- Rules of an address look at each mail that newly arrives in its inbox, once, and can move it,
  mark it as read or with a star, or move it to the trash. They only run while Clove Mail is open,
  and leave a mail alone that you moved yourself.
- "Regeln" of an address (`Ctrl+Shift+E`, the menu of the address or "Datei") lists its rules as
  sentences in the order they run. They are switched on and off, ordered, edited and deleted
  there, and copied to other addresses, where they start switched off. A rule whose folder is
  gone says so and does not run. Below the list stands what the rules did in the last 30 days.
- While a rule is written, the dialog shows which mails of the inbox it fits and how many a rule
  above moves already. It can be applied to those mails right away.
- "Regel aus dieser Mail" below a mail, or in the menu of its row, starts a rule with its mailing
  list or sender.
- Starred mails show a star in the list.
- The rows of the list are higher and calmer, with the initials of the sender. The name of the
  address no longer stands at the right: among mails of several addresses a dot on the initials has
  its color, and the pointer on them shows its name.
- Each sender has a quiet color of its own behind the initials, in the list and above a mail.
- The side panel and the list are wider, with more space between lines and addresses. Folders have
  the color of their address, and the subject of an unread mail is brighter.
- An address with a name of its own shows the address in small below it in the side panel.
- A spam filter that learns only on this PC, from "Spam" and "Kein Spam" (toolbar, the menu of a
  row, or `J`). Both move the mail to the spam folder or back, and can be undone.
- Once it knows 30 spam and 30 good mails, it marks new mails that look like spam and says why.
  People you have written to are not marked, unless the provider reports a forged sender.
- In the spam folder, links and pictures are off.
- "Spamfilter" in "Datei" shows what was learned, learns once from the spam folders and answered
  mails, and deletes it all. For each address, sure spam can be moved as it arrives; this is off
  until you switch it on. Removing an address asks whether what was learned from it goes too.
- `cargo run --release -p clove-store --example spam_trial` checks the filter against your own
  mails and prints numbers only.
- Fixed: a mail longer than the window could not be scrolled.

## 0.4.0

Microsoft login. A database of 0.3.0 is upgraded, with a copy of before kept beside it.

- Outlook, Hotmail, Live and MSN addresses sign in through the browser. For other domains, such as
  those of universities, "Sign in with Microsoft" stands next to the password. A build without
  `CLOVE_MS_CLIENT_ID` has no such login.
- Problems are explained in the dialog: not allowed (with a text for the administrator), not
  finished, no connection, IMAP switched off, another account picked.
- A Microsoft address whose server for sending refuses the login sends through Microsoft Graph
  instead (database version 8). It switches with its first mail, never after any text went out.
  "Allow sending" in the settings of the address asks for the permission in the browser. Such a
  mail can be 3 MB at most.
- A Microsoft login that expired or was withdrawn is shown as such: a mark at the address, a
  notice on every page with "Sign in again", which opens the browser at once. Loaded mails stay
  readable, changes to them wait for the server, and a mail that could not go out stays in the
  outbox.
- The database remembers how an account signs in (version 7).
- Login through the browser with PKCE and a port on this PC that is open only while it runs.
- The refresh token lives in the Credential Manager, in pieces where it is too long for one
  entry, and the access token is renewed five minutes before it ends.
- IMAP and SMTP log in with such a token (XOAUTH2), tested against the fake servers.
- A trial program for real accounts: `cargo run -p clove-sync --example trial_login`.
- The Credential Manager is used by one thread at a time, since writes and removals at the same time
  can get lost.

## 0.3.0

Write and send. A database of 0.2.0 is upgraded, with a copy of before kept beside it.

- "New mail" in the toolbar and `Ctrl+N` open a composer in a tab of its own, several at a
  time: sender address, recipients with Cc and Bcc, subject and text in Markdown, with buttons
  for bold, italic, list, link and quote and a preview.
- "Send" (`Ctrl+Enter`) asks at most once, about a missing subject or a file the text speaks of,
  and does not send without a complete recipient or a server for sending.
- A sent mail waits 10 seconds with "Undo", which brings the composer back as it was. The time
  is chosen in the View menu: off, 5, 10 or 30 seconds.
- Mails that wait, failed or may have arrived are listed under "Outbox" with a plain reason and
  the choice to send again or to edit. Recipients a server did not take are named.
- Closing the app while a mail waits asks whether to send it first or keep it as a draft. After
  a crash, a waiting mail is a draft again and the app says so.
- What is typed is saved about a second later, so that closing, `Ctrl+W` or a crash lose next
  to nothing. Drafts have their own entry in the side panel, where they are opened again or
  thrown away.
- "Reply" (`Ctrl+R`), "Reply to all" (`Ctrl+Shift+R`) and "Forward" (`Ctrl+Shift+F`) for the
  picked mail. An answer is written from the address the mail came to, follows "Reply-To" and
  mailing lists and quotes the text below, which one click removes. A forwarded mail takes its
  files along, and "Forward as attachment" in the File menu sends the whole mail as one file.
- Files are attached with "Attach", by dropping them onto the composer or by pasting them, a
  picture from the clipboard included. They are copied at once and go with the draft to the
  server. A mail larger than the server takes, or over 25 MB while that is unknown, is said so.
  Files over 100 MB are not taken.
- A click on a file of a received mail opens documents, pictures, sound and video from a
  temporary copy that carries the Windows mark for files from the internet. Everything else,
  programs and scripts above all, is only saved, with the button beside it. The copies are
  removed at the next start.
- Drafts written on another device are listed with the drafts and can be written on. If one has
  formatting that would be lost, the app asks first.
- A mail that was saved before 0.3.0 is fetched once more before it is answered, to read where
  the answer belongs.
- The copy on the server is renewed when a draft is closed and at most once a minute while it
  is written. A draft that is thrown away or moved to another sender address is removed from
  the server, and one that was changed elsewhere is kept beside it.
- Mails go out as text, and as HTML too if they are formatted, without the name of the PC or of
  the program and without blind copies in their headers.
- Mails in the outbox are sent over SMTP, encrypted only. A mail that did not reach the server
  is tried again after 1, 5 and 15 minutes, one that may have arrived is never sent a second
  time by itself, and after a restart nothing goes out by surprise. Tested against a fake server
  inside the tests.
- Recipients are chips with suggestions from the mails of the sender address, people written to
  first. Everything works with the keyboard: arrows, `Enter` or `Tab` pick, `Backspace` removes
  the last chip and `Shift+Delete` forgets a suggestion.
- Each address can have a sender name, a signature and aliases of the own domain. The signature
  stands below the text and above a quote and changes with the sender address as long as it was
  not edited.
- The account dialog has the SMTP server and tests sending too, without sending anything. GMX,
  Web.de and Gmail are filled in.
- Suggestions are filled from the mails already there. The sent folders are fetched once more
  for that.
- The sent and drafts folders are kept up to date like the inbox. After sending, the sent
  folder gets exactly one copy, with the blind copies, only if the provider did not file one
  itself. A mail that may have arrived counts as sent once it is found there.
- Drafts can be put on the server: the new copy first, then the old one is removed, and one
  that was changed on another device is left beside it.

## 0.2.0

Receive and read. Add IMAP addresses with a password or app password, read their mails in one
inbox, mark them, put them away or delete them, and save their files. Writing and sending come
with 0.3.0.

- HTML of mails is read into a small model on an allow list, and drawn without a web view. No
  script runs and nothing is fetched.
- Accounts, mails, provider settings and the cleaning of names, subjects and file names, as
  rules in `clove-core`.
- The local mail database in `clove-store`, with upgrades that keep a copy of before and a full
  text index.
- IMAP connections and logins in `clove-sync`, encrypted only and with certificate checks, and
  passwords in the Windows Credential Manager. Tested against a fake server inside the tests.
- Add, change and remove IMAP addresses, with settings filled in for GMX, Web.de and Gmail, a
  connection test before saving and help for app passwords and switching IMAP on. Addresses
  have a sign and a color in the side panel.
- The inbox of each address is kept up to date in the background: headers of every mail, the
  content of the last 90 days, flags and deletions, with `IDLE` or a look every 5 minutes. The
  start page says how far each address is and what went wrong.
- One inbox for all addresses, with the mark and color of each, unread dots and numbers, and
  smooth with tens of thousands of mails. A click on an address narrows it to that one, the
  right button or the File menu opens the settings of an address.
- A reader beside the list, for HTML and plain text mails, with their text to mark and copy.
  Links show where they lead before a click, and only web and mail addresses can be opened.
  Older mails are fetched when they are opened.
- Pictures from the web stay blocked until a click. They are then fetched without cookies or
  referrer, and never from addresses in the own network.
- "Open original in browser" for a mail the reader shows badly, without scripts and without
  anything from outside.
- Opening a mail marks it as read. Mark as read or unread, archive and delete from the
  toolbar, the right button or with `U`, `E` and `Del`. Deleting moves to the trash of the
  server.
- These changes show at once, also offline, and reach the server as soon as it can be reached.
  One the server refuses is taken back and said. Servers without `MOVE` get a copy, and a
  missing archive or trash folder is made.
- Attachments are listed below a mail and saved where you choose, marked as files from the
  internet. They are fetched from the server when saved.
- A trial program to judge newsletters: `cargo run -p clove-app --example trial_html`.

## 0.1.0

Project setup. There are no mail features yet.

- The app opens with its title bar, side panel and an empty start page, in German or English.
- Nine color schemes and six moods, from the Clove Mail design system. Look and window position
  are kept in `%APPDATA%\CloveMail`.
- Components taken over from Sluice and themed, with a showcase.
- Tests, GitHub workflows and an installer.
