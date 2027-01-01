<img src="crates/clove-app/assets/app-icon/clove-mail.svg" width="96" alt="Clove Mail icon">

# Clove Mail

A fast, calm mail client for Windows 11, written in Rust with
[GPUI](https://www.gpui.rs/). No web view, no JavaScript, and no provider or cloud AI that reads
your mails.

**Early days.** Version 0.9.1 receives, reads, writes and sends mail for addresses that log in with
a password or through Microsoft, keeps it in order with folders, rules, search and a spam
filter, and shows what matters today and in a longer mail.

## Install

Download from the [releases](https://github.com/kiranfin/CloveMail/releases):

- `CloveMail-<version>-setup.exe` installs for your user, needs no administrator rights and updates
  itself.
- `CloveMail-<version>-portable.exe` runs without installing. It only shows where to get a newer one.

The program is not signed with a certificate from Microsoft's list, so Windows SmartScreen warns at
the first start ("Windows protected your PC"). Click "More info", then "Run anyway". Only do that
for a file from the page above. `SHA256SUMS.txt` of the release names the checksum of each file:

```powershell
Get-FileHash .\CloveMail-<version>-setup.exe
```

## Add your address

Type the address, and Clove Mail fills in the servers of the large providers. If your own domain is
with one of them, pick it under "Anbieter".

- **GMX, Web.de:** first allow IMAP in the settings of your mailbox on the web, then use your password.
  With two-factor login they want an app password.
- **Gmail:** make an app password in your Google account (it needs two-step verification) and use it
  instead of your password.
- **iCloud, Yahoo:** make an app password in your account and use it instead of your password.
- **T-Online:** create a password for mail programs in the E-Mail-Center and use that one.
- **Outlook.com, Hotmail, Live, Microsoft 365:** you sign in in the browser. At Outlook.com turn IMAP
  on first, under Settings, Mail, Forwarding and IMAP. Universities and companies can block the app.
- **Your own domain:** IMAP and SMTP with a password; correct the server names if the guess is wrong.

## Your data

Everything stays on your PC. There is no account with us and no server of ours, and nothing about you
is counted or sent to us.

| What | Where |
|---|---|
| Mails, rules, what the spam filter learned | `%LOCALAPPDATA%\CloveMail` |
| Settings and log (no addresses, subjects or texts in it) | `%APPDATA%\CloveMail` |
| Passwords and login tokens | Windows Credential Manager, entries of `CloveMail` |

The database is not encrypted, like that of other mail clients. Turn on BitLocker if the PC can get
into other hands.

The app connects to these places and no others: your mail servers; Microsoft's login and mail service
for Microsoft addresses; the servers of pictures in a mail, only after you click to load them or turn
on loading them in the settings; and GitHub, to look for a newer version (you can switch that off).
"Original" opens a cleaned copy of a mail in your browser, and links you click open there too.

**Remove everything:** when you uninstall, say yes to removing mails, settings and passwords. For the
portable program, remove the addresses in the settings, close it and delete the two folders above.

## What works

- IMAP addresses with a password or app password: GMX, Web.de, Gmail, iCloud, Yahoo, T-Online, your
  own domain.
- Outlook, Hotmail, Live, MSN and Microsoft 365 addresses sign in through the browser, so their
  password is never typed into Clove Mail. Universities and companies can block this.
- Where Microsoft's server for sending refuses an address, it sends through Microsoft Graph.
- One inbox for all of them, kept up to date in the background.
- Every folder of every address. Move mails by dragging or with a search over the folders, pick
  several at once, and make, rename and delete folders. Hide the ones you do not need, put others at
  the top as favorites, and put your addresses and folders in order.
- Search over all addresses while you type, with filters, and inside the open mail.
- Rules per address that sort new mails on this PC while Clove Mail is open, with a preview of
  what they fit and a log of what they did. You find them in the dialog of the address.
- A spam filter that learns only on this PC.
- A reader for HTML and plain text mails. Pictures from the web stay blocked until you click, unless you turn on loading them.
- Mark as read or unread, archive, delete into the server's trash.
- Empty the trash by hand, or let each address empty it every one day to 52 weeks. A rule can also
  delete the mails it fits for good, 1 to 365 days after it moved them there. Both happen only
  while Clove Mail runs, and what is deleted this way is gone.
- Write, reply and forward from any address, in Markdown with a preview, with sender names,
  signatures, aliases and recipient suggestions.
- Attachments in both directions. Programs and scripts you receive are only saved, never opened.
- Drafts that survive a crash and go to the server, listed with a preview like the inbox.
- A few seconds to take a sent mail back, and an outbox that never sends a mail twice by itself.
- Passwords and login tokens in the Windows Credential Manager.
- A start page that shows what matters today, decided by rules on your PC: important mails to tick
  off, codes to sign in, and the rest counted by kind. What you tick off is only kept on this PC,
  since not every mail server has such a mark.
- "Auf einen Blick": above a longer mail stand up to three of its own sentences that matter, such
  as an amount with its day or a changed appointment, and the start page shows the strongest one.
  Fixed rules for German and English choose them, without any AI. They can miss something or pick
  the wrong sentence, so the mail stays right below. You can switch them off.
- Putting a mail aside until this evening, tomorrow, next week or a day you pick. It comes back by
  itself or as soon as somebody answers. This too is only kept on this PC, the mail stays where it
  is on the server.
- "Warum hier?" names what made a mail important. You can say for a sender that they are always or
  never important, and rules can say the same for the mails they fit.
- Marking your own mails that need an answer. The start page lists them until one comes.
- A page to change the look: six moods, or nine color schemes, any accent color, three typefaces,
  icon styles and corners and four pictures, each one by itself.
- Settings (`Ctrl+,`) as a window above the page: addresses, how long a sent mail can be taken
  back, rules and the spam filter, the trash, notifications, "Auf einen Blick", the senders you
  decided about, language and motion.
- Everything works with the keyboard (`F1` shows the keys) and is told to screen readers. The text
  of mails grows with `Ctrl` and `+`, and motion follows the setting of Windows.
- Updates from GitHub, checked with a signature before anything runs. The app asks for the newest
  version at each start and sends nothing about you; you can switch that off in the settings. The
  portable program only shows where to download it.
- Windows notifications for what is worth an interruption, only while Clove Mail is running. By
  default only important mails, with sender and subject, which Windows keeps in its notification
  center and may show on the lock screen. You can hide both, pick quiet times or turn them off.
- The installer can start Clove Mail with Windows, if you tick that. The portable program has no
  such choice.

## Sending from your own domain

So that your mails do not land in spam, the domain needs an SPF record, which names the servers
that may send for it, and DKIM, a signature your provider adds to every mail. Both are set in the
DNS of the domain, and your provider's help pages say which values to enter.

## Build

You need Windows 11 and [rustup](https://rustup.rs/). The toolchain comes from
`rust-toolchain.toml`.

```powershell
cargo run -p clove-app
```

The Microsoft login needs the client id of an app registered with Microsoft, given at build time as
`CLOVE_MS_CLIENT_ID`. A build without it has no such login.

Every component in every state:

```powershell
cargo run -p clove-app --example showcase
```

## Check

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo nextest run --workspace
cargo audit
cargo deny check
```

## License

[MIT with the Commons Clause](LICENSE). You may use, change and share Clove Mail, at work too, but
you may not sell it, and that includes paid hosting or support whose value comes mainly from Clove
Mail. This makes it source available rather than open source. Versions up to 0.9.3 were released
under the plain MIT license and stay under it.

What Clove Mail is built from, with its licenses, is in
[THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt). To report a security problem, see
[SECURITY.md](SECURITY.md).
