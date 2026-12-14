# Plenty To Do: status

## Version

0.20.4 (beta) released, December 2026 (Kotlin, shared code plenty-apps 3c7eaa8). **0.21.0 in Rust** under way on branch `rust`.

## The Rust rewrite (branch `rust`)

- **Engine done (14 Dec):** `crates/todo`, the rules and data with no screens, no phone calls and no Plenty Core: records, the store and every sync rule of 0.20.4, due dates, repeats, reminders, Today and the lists, the shopping list, search, settings, sharing as text, .ics and Markdown, the app's own file byte for byte with 0.20.4 (test vectors), phone-to-phone records, the bin, What this app sends, the widgets' content and the words (`words/en.json` made by `tools/words.py`, plus `new.json`). `docs/REWRITE.md` has the inventory with "Engine:" ticks.
- **App built (14–15 Dec), not yet on the phone:** `crates/logic` (app logic through a Phone trait, 25 tests on the computer: the takeover, reminders, every change, a Plenty Connect round with a fake server, Your data, the folder sync between two phones, the widgets, the today door, the pages), `crates/app` (Slint on plenty-ui, `android.rs` with the hooks), `android/` (one APK per processor, VERSION_CODE 31), `build.yml` and `release.yml`. Plenty Core: the submodule at `todo-core` 18dd65b, unchanged.
- **Left:** Sync with another device over the Wi-Fi (pairing); dragging a to-do inside a list (hold gives Move earlier/later); the app-settings button opening Settings itself; the screen checks and household checks (the old Kotlin workflows); everything on the phone.

## Decisions made for Declan

- 14 Dec: the workspace as Calculator's (root `Cargo.toml`, 0.21.0, GPL-3.0-or-later, `crates/todo`); the engine uses only `jiff` (bundled zones) and `serde_json`, as Clock's. Reason: the same layout across the family.
- 14 Dec: a time on a day with a daylight-saving change, and a day's reminder, are on the wall clock (9:00 am stays 9:00 am); 0.20.4 added minutes to midnight, an hour out on those two days. Reason: the handover asks for daylight-saving checks; people mean the time they picked.
- 14 Dec: Today and the smart lists leave out shopping lists (handover §5.3, §8; 0.20.4's Today showed them); Coming up is the next 7 calendar days (0.20.4: 8 × 24 hours). Reason: the handover's rule; calendar days are right across clock changes.
- 14 Dec: 0.20.4's words are kept where it has them (notification "Mark done", "Tap to open it"); the handover's new words are in `new.json` ("Sticky notes", "Plain cards with a progress bar"); a late to-do's detail reads "Due Yesterday". Reason: as Clock (Kotlin's words win unless the handover changes a word on purpose).
- 14 Dec: a file is read leniently: a list or to-do that can't be read is left out, not the whole file; a JSON file with neither lists nor to-dos is refused in words (0.20.4 said "Added 0 to-dos"); a day must be exactly YYYY-MM-DD (0.20.4 rolled "2026-13-01" on). Reason: outside input never crashes and nothing is lost.
- 14 Dec: importing a list whose " · Household" suffix is dropped takes its to-dos along (0.20.4 left them under the old name as a stray list). Reason: a data fix; nothing else changes.
- 14 Dec: Reminder time for a day is kept to 0:00 to 23:59 (0.20.4 had no range); name lengths are counted in characters (0.20.4: UTF-16 units). Reason: a bad file can't set an impossible time; an emoji counts once.
- 14 Dec: What this app sends for To Do is three switches: Lists and their to-dos · Shopping lists · To Do's settings (all on). The Stays on this phone note: lists kept on this phone only, reminders and repeats, the backup folder, each widget's list. Reason: the family pattern (Standard 3.2.0 §8.3); To Do's kinds are its two kinds of list.
- 14 Dec: .ics is our own small reader and writer, not the `icalendar` crate: times written in UTC, floating times read in the phone's zone, a `UID` kept as the to-do's id when it's safe and not taken, a repeat the app can't do comes in as no repeat. Markdown notes are indented four spaces. Reason: two crates only, and bad files give words, never a crash.
- 14 Dec: fields from elsewhere are kept on records and in the phone's own store, but not written in exports and backups. Reason: files stay byte for byte 0.20.4's.
- 14 Dec: the engine reads `share` values with its own small copy of the shared rules (same cases as `plenty-model`), and makes ids from the standard library's random hasher. Reason: the engine stays free of Plenty Core and extra crates.
- 14 Dec: backups follow Plenty Core's rule (Declan's answer, Standard 3.2.0 §9.5): once a day keeping the newest 7, once a week keeping 4, or the person's choice (0.20.4 kept 10); the file name is unchanged.

- 15 Dec (app): one copy of what's kept for the whole process behind a lock (`crates/app/src/kept.rs`), so the screens, reminder and notification hooks, widgets, the door and background jobs never lose each other's changes; `todo.json` stays where 0.20.4 kept it, everything else in `todo-app.json`; 0.20.4's settings files, bin and Plenty Connect details are read once and left in place. Reason: the same data, no move.
- 15 Dec (app): every sync runs as the background job `sync` (Sync now included), soon after each change and every 15 minutes or as picked; the folder round and a due backup run in the same job. Reason: one path, nothing on the screen's thread.
- 15 Dec (app): a to-do is moved inside a list with Move earlier and Move later from its hold menu, not by dragging (plenty-ui's ArrangeGrid is for cards, not rows). For the Plenty Core chat: a draggable row list.
- 15 Dec (app): Sync with another device (Wi-Fi pairing) isn't offered yet; the folder sync is. Other ways to sync shows only the folder until pairing is built. Reason: honest about what works.
- 15 Dec (app): Android's app-settings button opens To Do as normal (the alias is kept so the button stays); opening Settings directly needs the shell to say which alias started the app. For the Plenty Core chat.
- 15 Dec (app): a repeat chosen on a day with no time takes 9:00 am (the engine repeats from a time). Widget and today door names: `TodayWidget`, `ListWidget`, `NewTodoTile` (0.20.4 had none); the door keeps `TodoTodayProvider`.

## Held (waiting for Declan's go)

- Nothing.

## For the Plenty Core chat (handover §12, not the engine's)

- Arrangeable grid · form screen with one pinned Save · choice cards · a bottom bar that gains or loses a tab · list widgets · Undo messages · exact alarms with Done that survive restarts and clock changes · the content provider door.

## For the Plenty Connect chat

- Handover §12: Standard §19.6 note, §18 and the layout sheet (widgets, shortcuts, tile; sort · ⋮ · cog), page 7, §9 formats (.ics, Markdown), the listing. Nothing for the server.
