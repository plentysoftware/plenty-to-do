# Plenty To Do: status

## 0.22.0 released (19 Dec 2026)

- **Released:** https://github.com/plentysoftware/plenty-to-do/releases/tag/v0.22.0 (pre-release, beta), from `main` 154d7f3, Release run 50434541106.
- **Signing:** all three APKs (arm64, armv7, x86_64) checked with `apksigner verify --print-certs`: SHA-256 `1a5e1a45d5a311f2806e65d273ced968aea737f7d70c9c5c8eb4bfe62a45d83b`, the family key.
- **F-Droid:** plenty-fdroid repo.yml 50436263675 green; https://apps.plentysoftware.org/repo/index-v1.json lists 0.22.0.
- **Website:** plentysoftware.org deploy.yml 50438771366 green; plentysoftware.org/apps/to-do/ shows 0.22.0.
- **Old releases:** 0.20.4 deleted; 0.21.0 kept as the fallback. Tags kept.

## Alignment round (18 Dec): 0.22.0 ready on `rust` (not released)

**0.22.0 ready:** on Plenty Core v0.33.0 (the submodule at the tag, b75dbcd), `VERSION_CODE` 32, release note `.github/release-note.md`. **All green on `rust` 96857eb (19 Dec):** Build 50381075216, Screens 50381075219 (all six screens; tablet re-run once after the emulator's download broke off), Household 50381075661. `android/gradle.properties` gives Gradle 4 GB.

- **Core 0.32.0 (from 0.13.0):** the manifest names `org.plentysoftware.shell.PlentyActivity` (it named `android.app.NativeActivity`; the alias `MainActivity` keeps the old name), and To Do reads `took_new_intent` on Resume, so a shortcut, a widget or a join link handed to the open app opens its place (Core 0.16.0; alignment part 1 §0.15); Transfer between devices' buttons and What's stored through `Tapped::Move`; Help, Plenty Software and the privacy policy through `Tapped::Open`; licence `GPL-3.0-only`; Slint from `plenty-core/tools/slint.sh`; Household on `rust` too; Screens with 180 minutes a screen. With the move, Permissions' rows (Notifications, Alarms and reminders, Camera) and Make it yours › Add the Today widget work again (rows with a value did nothing before Core 0.16.0; alignment 1), and they're no longer drawn over each other (alignment 2). With the move come Plenty Core's fixes for every app: About shows the Core version and Privacy is last; wrapped rows no longer drawn over the next; scrolling shared pages keep clear of the gesture bar; tap to type (a swipe over a text box no longer opens the keyboard); first open's buttons scroll with the words at large text; bottom-bar labels keep their room; the screens walk reaches Settings' end and reports one that stops early.
- **Settings' own section** is labelled "To Do" (it said "Your lists"; Standard §8.1, alignment 3).

### Feature parity (0.22.0)

Against 0.20.4 and everything agreed since; REWRITE.md has each line's marks (most lines wait only for a phone check).

- [x] Lists as notes: a grid of colourful lists to pin, archive and arrange; select several; search; chips
- [x] Due dates and reminders: dates, times, reminders before, repeats, Done on the notification
- [x] Shared lists (the household or chosen people, edit or view) through Plenty Connect, or this phone only
- [x] Home Assistant lists through Plenty Connect, both ways
- [x] Sync with another device and through a folder
- [x] Plenty Clock reads what's due today (off in Privacy and security)
- [x] Your data and Backups (the bin in backups, 17 Dec), Make it yours and Accessibility, settings as JSON, What's stored, Send feedback
- [x] New in 0.21.0: Today and list widgets, Widget style, Delete while selecting with Undo, .ics and Markdown, shortcuts, the tile; What this app sends and the Stays on this phone note

### Left, and why

- Join with the camera denied shows Android's camera error and no paste (findings 1 and 6): the scan is Plenty Core's shell; left for Core 0.33.0's one Join Plenty Connect flow.
- Pick your look before the first list (finding 2) is 0.20.4's own first step, kept as it was.
- Notifications are asked for at the first to-do with a reminder, with "To Do needs notifications for reminders" said at the same time (finding 4): kept (asked when needed, with why).
- Core's list from To Do (a draggable row list, the screenshot switch counting as an answer, ArrangeGrid's gaps, 0.20.4's sync worker after the takeover, the lock screen's keys in the screen-reader tree): reported to the main session.

## Version

**0.21.0 (beta), released 15 Dec 2026** (tag `v0.21.0` at 66c64ac): rewritten in Rust on Plenty Core 0.13.0 (released); `main` = `rust`. 0.20.4 (Kotlin) is the fallback release. Workflows cache Rust builds. Still Kotlin-era: the Screens and Household workflows.

## The Rust rewrite (branch `rust`)

- Engine `crates/todo`, logic `crates/logic`, app `crates/app` (Slint on plenty-ui), `android/` (VERSION_CODE 31). `docs/REWRITE.md` ticks each line checked on the Pixel 9a (15 Dec).
- Checked on the phone: first open, Today, Lists (both looks), Shopping, inside a list, the to-do screen, reminders with the app closed and Mark done, the takeover from 0.20.4 (lists, look, App lock PIN, bin, Plenty Connect still joined, sync folder and its password, backup folder, reminders before opening), Plenty Connect on a local test server (household list in, "was changed" note), the folder sync both ways (with 0.20.4 and a second "phone" on the computer), Your data, Backups, shortcuts, the app-settings button, Settings and About.
- Not checked on the phone (why in the progress doc): pairing two phones over Wi-Fi (one phone), widgets and the tile (would change Declan's home screen), Clock reading the today door (debug builds can't hold SHARE_TODAY: release Weather owns it), after a restart or a time-zone change (not allowed tonight).

## Decisions made for Declan

- 14 Dec: Calculator's workspace layout; the engine uses only `jiff` and `serde_json`; .ics and Markdown are our own small reader and writer. Reason: the family's layout, two crates.
- 14 Dec: times on a daylight-saving day and a day's reminder stay on the wall clock; Today and the smart lists leave out shopping lists; Coming up is the next 7 calendar days. Reason: the handover's rules.
- 14 Dec: 0.20.4's words kept where it has them; new words in `new.json`. Files read leniently (a bad list or to-do is left out, never the file); a day is exactly YYYY-MM-DD; names counted in characters; Reminder time for a day kept to 0:00 to 23:59.
- 14 Dec: an imported " · Household" list takes its to-dos along. Fields from elsewhere are kept but not written in exports, so files stay byte for byte 0.20.4's.
- 14 Dec: What this app sends: Lists and their to-dos · Shopping lists · To Do's settings (all on), honoured by Plenty Connect, the other phone and the folder, both ways.
- 14 Dec: backups follow Plenty Core (7 a day, 4 a week, or the person's choice); the file name is unchanged.
- 15 Dec: one copy of what's kept per process behind a lock; `todo.json` where 0.20.4 kept it, the rest in `todo-app.json`; 0.20.4's settings, bin and Plenty Connect details read once and left in place.
- 15 Dec: every sync runs as the background job `sync` (Plenty Connect, then a short round with your other phones and the folder, then a due backup); `other_sync` runs at the next whole interval so paired phones meet.
- 15 Dec: Sync with another device and through a folder use Plenty Core's runner as Clock does, with 0.20.4's ids (a list's key, a to-do's id), its keep (`plenty_sync`, Keystore `plenty_sync_keys`) and its status settings, so pairings and the folder carry over.
- 15 Dec: a to-do moves inside a list with Move earlier / Move later (hold it), not dragging. For the Plenty Core chat: a draggable row list.
- 15 Dec: the app-settings button and plentyconnect://join links go through Plenty Core's `PlentyOpen` under 0.20.4's names, so they open To Do afresh at Settings or the join screen even while it's open.
- 15 Dec: widgets are drawn by a background job, never while what's kept is held; nothing reads the clock style while holding it (both were hangs).
- 15 Dec: turning Hide from screenshots off counts as answering the one-time question (else it came back on at the next start). For the Plenty Core chat: the same in `Shared::set`.
- 15 Dec: Use Plenty Connect? names the other app and lists To Do's three kinds (0.20.4 said "To-dos"). A repeat chosen on a day with no time takes 9:00 am.
- 17 Dec: the old Kotlin app/ removed on rust; main gets it at the next release. Screens now checks the Rust app with Plenty Core's screens check on the six screens, as Calendar and Camera do. Before the first start, tools/screens-before.sh has the made-up person allow screenshots (shared_prefs/Prefs.xml, taken over at the first start): until that's answered the app hides itself, so every picture was black (Price Tracker's find, 17 Dec); a broken step fails the check. Household keeps plenty-apps' shared check (its scenarios and the release build), whose one Gradle task, android/'s :app:checkDebug or :app:checkRelease, builds the Rust library for the emulator first (tools/build-rust.sh), as Files and Music do; its pictures are still black (it has no step before the first start). The root settings.gradle.kts, build.gradle.kts and gradle/libs.versions.toml went with app/ (the Rust build uses android/'s own); gradlew, gradle/wrapper and gradle.properties stay. tools/words.py read app/'s strings once, and the icons were converted once from app/'s drawables (crates/app/ui/icons/README.md); to run either again, take them from the old tag.
- 17 Dec, Declan ("all yes"): **every app's backup carries the bin.** The Plenty To Do file (backups, and Your data's export) has the bin as an extra `bin` list that 0.20.4 and older builds leave out (with an empty bin the file is still 0.20.4's byte for byte); bringing one in puts each entry back in the bin with its time, skips one already here, one whose to-dos or list are live, and one that has waited 30 days, and never makes live again a to-do or list in this phone's bin (`data::tests::the_bin_goes_in_the_backup_and_comes_back_to_the_bin`). Also: Screens pictures keep showing the app already set up for first open; the privacy round's design calls are accepted as in Plenty Core's STATUS.

## Held (waiting for Declan's go): nothing

## For the Plenty Core chat

- A draggable row list · the screenshot switch answering the question (`Shared::set`) · ArrangeGrid's cards touch with no gap between rows, and one column is narrower on the right · 0.20.4's WorkManager job `PlentySyncWorker` stays scheduled after the takeover (fails quietly each time) · the accessibility tree keeps the lock screen's keys after it closes, and is empty while cards wiggle in arrange mode.
- From the handover §12: arrangeable grid, form screen, choice cards, tab bar, list widgets, Undo messages, exact alarms, the content provider door.

## For the Plenty Connect chat

- Handover §12: Standard §19.6 note, §18 and the layout sheet, page 7, §9 formats (.ics, Markdown), the listing. Nothing for the server.
