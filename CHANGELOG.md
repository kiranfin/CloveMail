# Changelog

## Unreleased

Towards 0.2.0. Mails are fetched and listed, but what they say is not shown yet.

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
- A trial program to judge newsletters: `cargo run -p clove-app --example trial_html`.

## 0.1.0

Project setup. There are no mail features yet.

- The app opens with its title bar, side panel and an empty start page, in German or English.
- Nine color schemes and six moods, from the Clove Mail design system. Look and window position
  are kept in `%APPDATA%\CloveMail`.
- Components taken over from Sluice and themed, with a showcase.
- Tests, GitHub workflows and an installer.
