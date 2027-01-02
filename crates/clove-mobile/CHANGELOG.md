# Changelog of Clove Mail on the phone

The phone counts on its own, the PC has `CHANGELOG.md` at the root.

## 0.1.0, not released

- Addresses with a password, from all providers, added one question per page, with help where the
  provider needs something first. A wrong password, no network and a bad certificate each say what
  to do. Passwords are kept with the Android Keystore, mails in the private folder of the app,
  which no Google backup takes along. Outlook addresses come in a later version.
- The own inbox: mails are fetched while the app is open and by pulling down, shown by day with
  their first words and files, and read as plain text with the sentences that matter above them.
  Folders and search work, a mail that is opened counts as read.
- The frame of the app: start page, inbox with addresses as chips, side panel with addresses and
  folders, mail and search. Dock, sheets from below, long press to pick and pull down to fetch.
  Swiping, archiving, deleting and writing say that they come in a later version.
- Back closes the keyboard, then the sheet, the side panel, picking and the page, and only then
  leaves the app. The app comes back on the same page after Android ended it.
- Hell or dark, chosen in the app, and the size of text of Android. The app id is
  `de.kiranfin.clovemail`.
