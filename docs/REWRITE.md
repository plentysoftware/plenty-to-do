# Plenty To Do in Rust: the definition of done

Copied from `docs/handovers/20261214 Plenty To Do design handover 1.0.0.md` §10. Tick each one off against the new
app. A line is ticked only when the whole of it works in the new app; what the engine (`crates/todo`) already does
for a line is noted under it as "Engine:". The engine is the rules and data only: no screens, no phone calls, no
Plenty Core.

## Screens

- First open · Use Plenty Connect? · Pick your look · Today · Lists (both looks, grid and one column) · Shopping · Selecting and arranging · Inside a list · New to-do / Change to-do · Change list (dialog) · the sort and ⋮ menus · Send once (QR) · Settings and every page in §7 · Recycle bin · Widgets (Today, list) · the tile
  - Engine: [x] Pick your look's two looks, their words and colours (`settings::Look`) · [x] Today's three groups, labels ("Today · Monday 14 December") and empty words (`views::today`) · [x] Lists and Shopping: chips, search, sort, pinned first, the empty and no-match words, "No lists yet" (`views::notes`, `Chip`, `ListSort`) · [x] each note's count, preview, "and 2 more", Planner's "2 of 6 done" and bar, badge, pin words, spoken words (`views::summary`) · [x] the sort menu (A to Z, tapped again, Z to A) · [x] selecting: "2 selected", Pin/Unpin, Archive/Take out of Archived, Delete only for your own lists (`views::selection`) · [x] inside a list: the Done fold, its words, empty lines, the line saying where it's kept, the ⋮ (`views::list_rows`, `info_line`, `list_menu`) · [x] the smart lists Today and Upcoming (`views::Smart`) · [x] New to-do / Change to-do: When chips, time, Repeat, Remind me, List, Save, "Throw away your changes?" (`form::TodoForm`, `due::when_chips`, `remind::choices`) · [x] Change list: name checks in 0.20.4's order, colour choices, shopping, where it's kept, Home Assistant list (`form::ListForm`, `look::colour_choices`) · [x] the bottom bar's tabs (`shopping::tabs`) · [x] the widgets' content (`widget`)

## Features (from the website listing, checked against the code)

- [x] Three tabs, Today, Lists and Shopping, in a coloured bar at the bottom; Settings is the cog at the top right
  - Engine: [x] the tabs, Shopping only when there's a shopping list or the setting is on, the tab to open on (`shopping`)
  - App (built 14 Dec, not yet on the phone): `crates/app` BottomBar from `plenty_ui::tabs::Tabs`, Shopping comes and goes after every change; cog on each tab
  - Phone (15 Dec, Pixel 9a): Today, Lists, Shopping coming with the first shopping list; cog on each tab.
- [x] Two looks, Sticky notes or Planner, picked when you start and changeable any time
  - Engine: [x] `look` (`sticky`, `planner`), its colours (#2A2823/#F5C842, #2F2550/#C9B8FF), the eight note colours and a list's automatic colour from its name (Java's hash, as 0.20.4)
  - App: Pick your look (ChoiceScreen) after first open, Settings › Lists and look › Look; picking sets both colours (`act::pick_look`); the grid draws notes or Planner cards
  - Phone (15 Dec, Pixel 9a): Sticky notes fresh; Planner taken over from 0.20.4.
- [ ] Lists as notes: a grid of colourful lists you can pin, archive and arrange by dragging; select several; search; chips
  - Engine: [x] pin, archive, recolour, Custom order (`Store::set_list_flags`, `reorder_lists`) · [x] grid shows 3 to-dos, one column 2 · [x] search by name or any to-do's title or notes · [x] All · Pinned · Shared · Archived
  - App: ArrangeGrid with pin, hold to select, drag (Custom only; otherwise "Switch to Custom…"), Move earlier/later, Pin · Colour · Archive · ⋮ (Select all, Delete), search, chips, sort menu, ⋮ (one column/grid, Arrange lists)
  - Phone (15 Dec, Pixel 9a): pin, sort (A to Z, Z to A, pinned first), one column, hold to select, Move later ("Moved to 4 of 5"), Archive ("2 moved to Archived"), Select all and Delete, search by a to-do. Not checked: dragging (adb could not drag) and Colour from the bar.
- [ ] Due dates and reminders: dates, times, reminders before they're due, repeats, a Done button on the notification
  - Engine: [x] `due` (ms) and `dueDate` ("YYYY-MM-DD"), overdue / today / coming up, "Today 5:30 pm", "Mon, 8 Dec" (`due`) · [x] the six repeats, month ends rolling back, never in the past, wall-clock time across daylight saving (`repeat`) · [x] reminders at the time less 0, 10 or 60 minutes, a day at 9:00 am (the setting), the next 40 (`remind::plan`) · [x] the reminder notification: title, list, Mark done, 0.20.4's id · [x] ticking a repeat brings the next ("Done. The next one is added.")
  - App: New to-do / Change to-do (FormScreen, When chips, Time, Repeat, Remind me, List, Save pinned, Throw away your changes?); reminders through `plenty_shell::remind` with Mark done (`done:<id>`), `due` channel made first, planned at every start, after each change and sync, and on the shell's Reset; 0.20.4's receiver name kept
  - Phone (15 Dec, Pixel 9a): reminders on time with the app closed, Mark done, a weekly repeat bringing the next, notifications asked for at the first reminder, the time picker in 24-hour. Not checked: after a restart or a time-zone change (not allowed overnight).
- [x] Shopping lists get their own tab, ticked items sliding to the bottom
  - Engine: [x] `kind: "shopping"`, sent as `shopping: true` (and `type: "shopping"` for older servers) · [x] left out of Lists, Today, the smart lists and Plenty Clock's read-out · [x] Home Assistant's shopping list comes in as one (`todo.shopping_list`, "shop" in its name, Plenty Recipes' item ids) · [x] the Shopping shortcut
  - App: Shopping tab, New shopping list, ticked ones in the Done fold; the Shopping shortcut
  - Phone (15 Dec, Pixel 9a): its own tab, Groceries from 0.20.4 there and not in Lists.
- [ ] Shared lists: the household or chosen people (can edit or view only) through Plenty Connect, or this phone only
  - Engine: [x] reading `share` (`private`, `household`, `household:view;…`, `people:…`) · [x] who can change, share and delete (`access`) · [x] view-only lists can't be changed anywhere (list, Today, widgets, editor) · [x] household names that clash get " · Household" / " · Sarah" / " (2)" here only · [x] lists this phone only never sent
  - App: Change list's Where it's kept opens Plenty Core's ShareSheet (account / family with people and rights / this phone only); view-only lists can't be ticked or changed (cards, widgets, editor)
  - Phone (15 Dec, Pixel 9a): a household list made on the server arrives; Where it's kept carried over from 0.20.4. Not checked: a view-only list.
- [ ] Home Assistant lists through Plenty Connect, both ways
  - Engine: [x] `hello.homeAssistant` read, admin-ticked lists become lists once and stay unlinked if you unlink one · [x] to-dos carry `ha` and `haList` · [x] Settings › Home Assistant: "Needs Plenty Connect" / "Not linked on your server" / "Linked, 3 lists", each list with "Not linked here"
  - App: Settings › Home Assistant (status, the ticked lists and where they're kept here, how to link), Change list's Home Assistant list, HA badges
  - Phone (15 Dec, Pixel 9a): not checked (no Home Assistant on the test server).
- [ ] Your other device: Sync with another device (QR, encrypted, Wi-Fi) or through a folder
  - Engine: [x] 0.20.4's records both ways (a list by key, a to-do by id), which lists go, both phones' "To do" become one, deletes to the bin, reminders and repeats stay each phone's (`phone`)
  - App: Sync with another device and Sync through a folder on Plenty Core's runner (`plenty_sync::phone::runner`), as Clock: pairing by QR code, the paired phones, sister apps' pairings, Sync now, Unpair; the folder with its lock (backup password, its own, none); To Do's records with 0.20.4's ids (`devices.rs`, `othersync.rs`)
  - Phone (15 Dec, Pixel 9a): Sync through a folder both ways: with 0.20.4 (it read the Rust files) and a second "phone" on the computer (`devices::tests::a_pretend_phone_on_this_computer`), locked with its own password; taken over from 0.20.4. Sync with another device: the pages and the QR code show; pairing needs a second phone, not checked.
- [ ] Plenty Clock reads what's due today; off in Privacy and security
  - Engine: [x] the rows, authority, path, permission, columns and type exactly as 0.20.4 (`today`)
  - App: `TodoTodayProvider` (PlentyTable stub) at `${applicationId}.today`, SHARE_TODAY, 0.20.4's type and columns; Privacy › Share what's due today
  - Phone (15 Dec, Pixel 9a): not checked: debug builds can't hold SHARE_TODAY (the release Weather on the phone owns it).
- [x] Notifications when someone changes a list and when a new list is added
  - Engine: [x] one quiet note per list ("House was changed" · "Tap to open it"), "New list: Garden", 0.20.4's ids, none on the first sync or while open (`notify`)
  - App: after each background sync while the app is closed (`connect::notify_after`); cleared when the app opens
  - Phone (15 Dec, Pixel 9a): "Family errands was changed · Tap to open it" after a background sync with the app closed.
- [x] Plenty Connect: join, sync every 15 minutes or as picked and soon after changes, Sync now, leave
  - Engine: [x] collection `todo`; list records (`data.kind: "list"`) and to-do records both ways, unknown fields kept, null clears (`record`) · [x] the changes sent, answers read (kept, conflict, wait, refused), problems summed up "(2 more changes weren't kept either.)" (`sync`) · [x] every store rule of 0.20.4's sync: unsent changes win, refused changes come back, leaving remembers `was`, joining again or a reinstall takes lists back without copies, an old install's records come back once (`Store`)
  - App: Plenty Connect page (Plenty Core's), scan or paste a link, the join screen, Use Plenty Connect? at first open (code from another joined app), Sync now, every 15 minutes or as picked (WorkManager), soon after each change, Leave / Leave the server, What this app sends (three switches), the restore of an old install's records, the settings copy; the family door answers other Plenty apps; 0.20.4's join details taken over (`client::take_over`) so nobody rejoins
  - Phone (15 Dec, Pixel 9a): still joined after the takeover; Sync now; a household list in; the join link (plentyconnect://join) opens the join screen.
- [ ] Your data and Backups: choose what to export and import (settings too), Transfer between devices, daily backups to a folder and the server, restore adds
  - Engine: [x] `plenty-to-do-YYYY-MM-DD-HHmm.json` byte for byte as 0.20.4 (test vectors both ways) · [x] import adds, never removes, pins and Archived carried, server records remembered · [x] the newest 8 backups kept · [x] files over 5 MB refused in words · [x] the bin's entries (`todo_list`, `todo`) as 0.20.4 made them, brought back whole
  - App: Choose what to export (Lists and to-dos, Settings; Plenty To Do file / .ics / Markdown), Choose what to import (ticks for an Export everything file), Transfer between devices (Take a copy, share, phone nearby over Wi-Fi, scan, from a file), What's stored, Reset all settings; Backups (folder, how often, keep, password, copy on Plenty Connect, Back up now, Restore), daily or weekly in the background sync job
  - Phone (15 Dec, Pixel 9a): import of a 0.20.4 backup ("Added 12 to-dos"), .ics export, backup folder and Back up now. Not checked: Transfer between devices (needs a second phone), Restore.
- [ ] Make it yours and Accessibility (every shared setting honoured)
  - Engine: [x] spoken words for notes, rows, ticks, pins and colours
  - App: Plenty Core's pages, Widgets first (Add the Today widget, Add a list widget, Widget style, the shortcuts line)
  - Phone (15 Dec, Pixel 9a): not gone through on the phone.
- [x] Privacy and security: App lock, Hide from screenshots
  - App: App lock (lock_glue), Hide from screenshots with the one-time question
  - Phone (15 Dec, Pixel 9a): App lock with 0.20.4's PIN, Hide from screenshots staying off once turned off.
- [ ] For tinkerers: settings as readable JSON, What's stored
  - Engine: [x] every key, default, range and file (`plenty_todo`, `plenty_todo_backup`); phone-only ones and secrets never sent or taken; the settings file's parts (`settings`)
  - App: settings file in Export everything (Settings ticked) and as its own file; What's stored
  - Phone (15 Dec, Pixel 9a): not gone through on the phone.
- [x] Send once (a list as a QR code), Share as text, Share this to-do, Clear done ones, Move to list
  - Engine: [x] the list as text ("[ ] Bins (Tomorrow)", notes indented) and back as a new list, due dates taken off but never the to-do's own brackets (`text`) · [x] Clear done ones to the bin · [x] Move to list ("Moved to House")
  - App: a list's ⋮: Send once (QR, Wi-Fi when big, else the share sheet), Share as text, Share, Archive, Clear done ones, Delete list; a to-do's menu (hold) and the form's ⋮: Move to list, Share this to-do, Delete
  - Phone (15 Dec, Pixel 9a): Send once (QR), Share as text, Clear done ones (with the bin), Move earlier; Move to list and Share this to-do after the hang fix.
- [ ] Send feedback: email or GitHub
  - App: Plenty Core's actions
  - Phone (15 Dec, Pixel 9a): not gone through on the phone.
- [ ] **New:** Today widget · list widget · Widget style · Delete while selecting with Undo · .ics and Markdown export and import · New to-do and Shopping shortcuts · Quick Settings tile
  - Engine: [x] the widgets' content (`widget`) · [x] Delete only when every list is yours, "2 lists moved to the bin" · [x] .ics `VTODO` both ways (our own reader and writer; events skipped and counted) and Markdown both ways, lists matched by name (`ics`, `markdown`, `data`) · [x] shortcut ids `new_todo`, `shopping`
  - App: TodayWidget and ListWidget (list picked at setup through PlentyWidgetSetup), Widget style, Delete while selecting with Undo, .ics/.md both ways, shortcuts `new_todo` and `shopping`, the NewTodoTile
  - Phone (15 Dec, Pixel 9a): shortcuts registered and opening New to-do; Delete while selecting with Undo; .ics export. Not checked: the widgets and the tile (would change Declan's home screen).
- [ ] **New for every syncing app:** What this app sends, and the Stays on this phone note
  - Engine: [x] three switches (Lists and their to-dos · Shopping lists · To Do's settings) and the filter every sync path uses (`sync::Sends`) · [x] the note, made from `phoneOnly` (a test checks they agree)
  - App: Plenty Connect page's three switches and the Stays on this phone note

**Permissions:** internet · notifications · exact alarms · start after restart · camera (scanning only). Nothing else.

**Notifications:** reminders (`due`, with Done) · list changes (`changes`).
  - Engine: [x] both channel ids and their content

**Other apps:** the `today` provider for Plenty Clock, signature-protected.
  - Engine: [x] its rows and every fixed name

## The rules the engine must keep (handover §8)

- [x] Lists known by name, unique whatever the case; each with its own `key` · [x] shopping lists only in Shopping · [x] the default list made once · [x] due and dueDate, overdue / today / coming up · [x] repeats this phone's own, month ends roll back · [x] reminders less 0/10/60 min, a day at the day reminder time, 40 at a time · [x] pins and Archived: yours on Plenty Connect, others' here · [x] view-only lists can't be changed · [x] Custom, A to Z, Z to A, by due date (no date last), pinned first · [x] limits 200 / 2,000 / 5,000 · [x] "Your phone is full…" (the word; the store keeps changes in memory) · [x] a file it can't read kept aside as `todo.json.unreadable-<time>`
