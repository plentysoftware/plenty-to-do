# Changelog

## 0.3.1 (beta)

**Notifications**
- Two switches in Settings → Notifications and reminders (and Home Assistant): "When someone changes a list" and "When a new list turns up". Both start on.
- One notification per list that updates quietly instead of buzzing again: "2 new, 1 ticked on Shopping list". It counts new, ticked, changed and taken-off to-dos, and only things someone else did.
- Opening the app clears them.
- A new list in Home Assistant gets its own notification ("New list: Garage").
- Tapping a notification opens that list, in Lists or Shopping. A list that's only just turned up opens as soon as it comes in. Reminders open their list the same way.
- Android's own notification settings show the two kinds separately, so each can have its own sound.

## 0.3.0 (beta)

**Lists and Shopping**
- Shopping lists only show in the Shopping tab, never twice. Turning a list into a shopping list (or back) moves it and says so; a new shopping list opens in Shopping.
- The Shopping tab always shows notes, even with one shopping list.
- One grid of notes on Lists. The Home Assistant badge stays on each note; the "From Home Assistant" and "Only on this phone" headings are gone.
- A pin at the top right of every note. Pinned notes stay at the top.
- A sort button beside search: Custom (your own order, the default), A to Z (tap again for Z to A), Due date, Most to do and Recently changed. Grid or list view is in there too.
- Hold a note to arrange: the notes jiggle, and you drag one where you want it (or use its arrows). Tap notes to select several, then pin, recolour, archive or delete them together. Done or Back finishes.
- Archive: lists you want out of the way. They keep syncing and their reminders still go off. Find them under the sort button, or Settings → Lists and to-dos.

**To-dos**
- No more "From Home Assistant" under every to-do. "Added by" still shows when a person on another phone added it.
- A list can be in due-date order or your own order (List options). Hold a to-do to move it: drag it, or use its arrows.
- Settings → Lists and to-dos: new to-dos at the top or the bottom, and whether ticked ones move to the bottom or stay where they are, crossed out.
- New to-dos from Home Assistant come in in Home Assistant's order.

**Search**
- Today's search has filters: Overdue, Has a date, Reminder, Repeats, Shopping, Home Assistant and Done. They work with or without words typed.

## 0.2.0 (beta)

**Looks and feel**
- Shopping tab: several shopping lists show as notes (or Planner cards), like the Lists screen; one opens straight in. The Change button is gone from every list.
- Top bars are just the name, in white: "Good morning, Declan", "Today – Sunday 29 November". No second line underneath.
- Settings has a search bar in its top bar (try "dark", "backup" or "token"). The version moved to About.
- The first screen's button says Accessibility, and "Free · No ads · No account" stays everywhere.
- Picked dates read "Sat 5 Dec" like everywhere else.

**Fixes**
- Changing colours no longer closes the app: the new app icon goes on when you leave the app.
- The new to-do sheet's Remind me and Repeat rows no longer squash together, and the time box isn't cut off.

**Reminders**
- Remind me → At a set time: pick the time yourself, on the day or the day before.

**Backups, import and export**
- Back up to a cloud folder: Android's folder picker shows Google Drive, OneDrive, Dropbox, Nextcloud and others.
- Back up to Nextcloud (sign in from the app; it gets an app password of its own) or any WebDAV server.
- Documents/Plenty To Do backups now use Android's own Documents folder the same way Restock does.
- Export and import show a tick list of lists, settings and Home Assistant's address. Import always goes alongside what's there, unless you tick "Clear this phone first and start fresh" (never ticked to start with, and it asks first).

**Accessibility (WCAG 2.2 level AA)**
- Four text sizes, bold text, high contrast, easier reading spacing, underlined links, bigger buttons, less motion (and the phone's own setting), and messages that stay longer.
- Colours of your own are adjusted where needed so words and ticks always have enough contrast.
- Sheets take TalkBack's focus and give it back; every button has a name; errors are announced.
- Checked with an automatic audit (axe) on every screen, in light, dark, Planner and odd custom colours.

**Restock's ways**
- Closing a changed to-do asks whether to save first; names and list names have their own Save buttons.
- A search that finds nothing offers to add it.
- The keyboard opens by itself where you go to type, and sheets sit above it.
- The full agreement and privacy policy are in the app (no internet needed) and in PRIVACY.md and TERMS.md.

## 0.1.0 (beta) — first release

- Lists and to-dos, with quick add, Undo, and clearing done ones.
- Two looks, Sticky notes (default) and Planner, picked in setup and changeable in Settings.
- Note colour and top bar colour of your own; the app icon follows (32 built-in icons). Light, dark or system dark mode, true black on by default.
- Due dates with optional times, reminders (Done and "In 1 hour" on the notification), and repeats (every day, weekday, week, fortnight, month, year).
- Today: overdue, today and the next 7 days across all lists, plus search.
- Shopping tab for shopping lists, with commas to add several at once.
- Home Assistant to-do lists both ways: Sync all lists (on by default, new lists come in by themselves) or pick some; due dates and notes where the list keeps them; home and away addresses; a notification when someone adds something while the app is closed.
- Share lists phone to phone on the same Wi-Fi with a QR code, sealed end to end.
- Automatic daily backups to Documents/Plenty To Do, export, and import (replace or add alongside).
- First-open setup: welcome, agreement, your name, look, and Home Assistant yes or no. Restore from a backup, or join from another device, right from the first screen.
- Accessibility: text size, bold text, less movement.
