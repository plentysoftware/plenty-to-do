20261214 · Plenty To Do design handover · 1.0.0

# Plenty To Do: design handover for the Rust rewrite

**For:** Claude Code, building Plenty To Do again in Rust on Plenty Core. **From:** the Plenty To Do design chat, 14 December 2026, after reading the repo (`main` at c33d46f, 0.20.4, and the screenshots on `ci-results` in `screens/` and `household/`), the Standard 2.4.0, the app layout sheet 1.0.0, the new-app starter 2.4.0, the Plenty Calculator design handover 1.0.0, Plenty Core's look changes 1.2.0 and the app's card. **Replaces:** `20261212 Plenty To Do rewrite handover 1.1.0.md`; move that one to `9-Old/`.

Plenty To Do is turn 3 of 14. It's the first rewrite that syncs (Plenty Connect, phone to phone, folder), shares and talks to Home Assistant, so the pieces it needs from Plenty Core (§12) are pieces later apps need too. Where this handover and `plenty-ui` disagree, fix `plenty-ui` first (Standard §17 rule 9), not the app.

## Contents

1. Read this first
2. Decisions Declan made (14 December 2026)
3. The app: what stays the same
4. Today's app against the Standard: every difference and its fix
5. The screens
6. The new features
7. Settings
8. Lists and to-dos: rules the app must keep
9. Data: what's kept, the takeover, sync, import and export
10. Inventory: the definition of done
11. Crates
12. For Plenty Core and the Plenty Connect chat
13. Order of work
14. Checks
15. Still open
16. Pictures and where the files go

---

## 1. Read this first

- **Rules that never bend:** no Claude credit anywhere (no `Co-Authored-By`, no `Claude-Session`, nothing in commits, PRs, notes, files or comments); commits as `Declan Plenty <support@plentysoftware.org>`; hold new ideas and bugs in `docs/STATUS.md` under Held until Declan says "go"; plain Australian English, "people" never "users"; every document for Declan named `YYYYMMDD Title X.Y.Z` with the same as its first line; exact copy-paste commands with real values.
- **Outline first.** Before writing code, give Declan the rewrite outline (Standard §17 rule 7): what you'll build, in what order, the crates, how long. Wait for his go. This handover is what the outline is built from.
- **Our own code.** Today's Kotlin is a guide to what the app does. Don't copy it, Fossify's or any other project's code. Record shapes, settings keys, file names and notification ids are facts the takeover and sync need, and must stay exactly as listed in §9.
- **Android first.** No iPhone work, designs or documents.
- **Click-testing** is Declan's, on his Pixel 9a. Run every code check yourself, fully.
- **Pictures:** the mock-ups are in `4-Apps/To-Do/Designs/` (list in §16), drawn in the true black theme, the default. Where a screen has no picture, today's app is the design, as §5 describes. Today's screenshots are on `ci-results` in `screens/` (no shopping list) and `household/` (joined to Plenty Connect, with the Shopping tab).

## 2. Decisions Declan made (14 December 2026)

| Decision | Why |
|---|---|
| **Four new features go into the rewrite release itself** (§6): widgets, Delete while selecting, .ics and Markdown export and import, icon shortcuts and a Quick Settings tile | Declan's call, the same exception to Standard §19.6 as Calculator, Warranty and Weather: build and check everything today's app does first, then add the new features before release. The release note says both. |
| **The Grid / One column button moves into the ⋮** on Lists and Shopping | The Standard's top bar holds only search, filter, sort, ⋮ and the cog. The top bar becomes sort · ⋮ · cog. |
| **Adding or changing a to-do is a full screen** ("New to-do" / "Change to-do") with one Save pinned at the bottom | Plenty Core has no slide-up sheet. It matches Warranty's forms (one pinned Save). Quick adds still use the "Add a to-do" bar inside a list. |
| **Widgets are new** | The design chat's starter said "widgets stay", but today's app has none (no `AppWidgetProvider` in the code or manifest). Declan chose to add them (§6.1). |
| **The outline go covers the crates** in §11 once they're tested on a real phone | Standard §17 "Our own code". |
| Approved earlier and still standing | Two looks, Sticky notes (default) and Planner, picked at first open and changeable any time. Today / Lists / Shopping, the Shopping tab only when there's a shopping list (or the setting is on); shopping lists show only in Shopping, as cards, even when there's only one. Pin, archive, hold to arrange (everything jiggles, drag to move), grid or one column, select several, search and chips. Sort: your own arrangement (Custom) by default, A to Z (tap again for Z to A), by due date. Notifications: when someone changes a list (on), when a new list is added (on). Reminders per to-do, 9:00 am for a day with no time. Home Assistant lists only through Plenty Connect, only lists an admin ticked. |

## 3. The app: what stays the same

- **Name:** Plenty To Do · home screen "To Do"
- **App ID:** `org.plentysoftware.todo` (debug `.debug`), the same release key (alias `plenty-maps`), so it updates in place.
- **Colours:** app #2A2823 · accent #F5C842 (the Sticky notes look). **Planner look:** app #2F2550 · accent #C9B8FF. Picking a look sets both colours; Make it yours can change them afterwards.
- **Icon:** `Designs/Plenty To Do.svg` (and the 512 × 512 `.png`), unchanged: a yellow sticky note with a tick on charcoal. Keep the themed one-colour icon.
- **Bottom bar:** Today / Lists / Shopping, icon and label each, the tab you're on in a filled accent pill.
- **Version:** next after 0.20.4. Use **0.21.0 (beta)** unless Declan says otherwise. `VERSION_CODE` must go up (today 30).
- **Plenty Connect:** yes (collection `todo`, §9). **Other ways to sync:** Sync with another device and Sync through a folder. **Sharing:** private, household, or chosen people (can edit / view only), or this phone only.
- **Other Plenty apps:** Plenty Clock reads what's due today through the signature-protected `content://org.plentysoftware.todo.today/due` (permission `org.plentysoftware.permission.SHARE_TODAY`). Keep the authority, permission and columns exactly.
- **Permissions:** internet, notifications, exact alarms (Alarms and reminders), start after the phone restarts, camera only to scan a code.

## 4. Today's app against the Standard: every difference and its fix

| # | Where | Today | The rewrite |
|---|---|---|---|
| 1 | Settings main page | A big "⚙ Settings" title on the plain background; search bar under it; no header card | Top bar titled "Settings" with the search bar in it, then the centred header card (§7.1). As Calculator §4 #8. |
| 2 | Settings sub-pages | Top bar has only a back arrow; the header card, then the search bar | Top bar has the page's name and the search bar; the header card under it (layout sheet page 5). |
| 3 | Home Assistant row | In the first group, with Plenty Connect and Other ways to sync | In the app's own section, **Your lists**, under Lists and look. Group 1 holds only Plenty Connect and Other ways to sync (Standard §8). |
| 4 | Recycle bin page | Its own style: title in the bar, a bin icon to empty, "Tap one to bring it back" | Plenty Core's sub-page style: header card, **Bring it back** on each item, **Empty bin** in red at the bottom behind a Plenty dialog. |
| 5 | First open | Four pages with dots (Welcome · a long privacy page with "I agree, carry on" · Bring in a backup? · Join your household server?), then "Pick your look" in a box over the main screen | **One screen** (layout sheet page 7): icon, name, a 2 to 3 line promise, **Start fresh** (main), **Bring in a backup** and **Join Plenty Connect** (second), "Read the privacy policy". Then **Pick your look** as its own full step (§5.2). If the phone already joined through another Plenty app, **Use Plenty Connect?** with the household's name comes between them. |
| 6 | Today's top bar | A date line under the title ("Wednesday 9 December") | Title only: "Today". The date moves into the first label: **"Today · Monday 14 December"**. |
| 7 | Labels on Today | Capital letters ("TODAY") | Sentence case, small and grey: **Overdue** (in the late colour), **Today · …**, **Coming up**. |
| 8 | Two ways to add a list | A dashed "+ New list" note in the grid as well as the round + | The dashed note goes. One main action per screen: the round + ("New list", "New shopping list"). |
| 9 | Lists and Shopping top bar | sort · Grid/One column · cog | **sort · ⋮ · cog**. The ⋮ holds **Show as one column** (or **Show as a grid**) and **Arrange lists** (Declan, §2). |
| 10 | Selecting | Title "%d selected", a "Done" tick at the right ends it, the hint as a line under the title | **×** at the far left ends it, then "2 selected", then Pin · Colour · Archive · ⋮ (Select all · **Delete**, in red). The hint "Drag a list to move it. Tap others to select them too." sits on the background under the bar. |
| 11 | Adding or changing a to-do | A slide-up sheet | A full screen with one pinned **Save** (§5.7, Declan §2). Leaving with changes asks once ("Throw away your changes?" · Throw away / Keep editing, today's words). |
| 12 | Words | "Calm cards with a progress bar" (and "calmer Planner" in the README) | **"Plain cards with a progress bar"**. "Calm" is on the Standard's list of words not to use (§6). |
| 13 | Make it yours | "Light or dark: Follow phone", "True black in dark mode", "Theme colour", "Accent colour", "Use the Plenty Apps colours" | Plenty Core's page (§7.6): **Widgets** first (new), then **Theme** (Light / Dark / True black), **App colour**, **Accent**, **Same colours in every Plenty app**, **Home Assistant colour** (kept), then Style, Corners, Spacing, Names under the tabs (kept: To Do has a bottom bar). On takeover keep whatever the person had chosen; Follow phone shows only if carried over. |
| 14 | Words in Your data and Other ways to sync | "Move to a new phone", "Sync with your other phone", "Bring in" | Plenty Core's words: **Transfer between devices**, **Sync with another device**, **Take a copy** / **Bring in a copy**. The README's help and feature list change to match. |
| 15 | Settings row icons and the cog | The Kotlin icons (filled Send feedback, a palette, a globe for Format, the spiky gear) | Plenty Core's icons: the one-colour Plenty Connect logo, a paintbrush for Make it yours, a ruler for Format, an outline Send feedback, the plain six-tooth gear. Every main-page row has its accent icon. |
| 16 | Backups kept | The newest 10 | The newest **8**, as Standard §9 and Plenty Core's backups. Existing backup files stay readable. Say "The newest 8 backups are kept there." |
| 17 | About | Privacy in the middle; Fossify credited | Version (tap to copy) · Made by Plenty Software · GPL-3.0 · Source code · What's new · Credits · **Privacy last**. Credits: each crate (§11). No Fossify: none of its code is in the rewrite. |
| 18 | Notifications page | Reminders note in the card | Kept. Android's notification settings stay the last row (Standard §8). |

## 5. The screens

**The frame every screen shares:** the top bar in the app colour, edge to edge, curved bottom corners, behind the status bar; rounded cards on the plain background; the bottom bar on Today, Lists and Shopping only; no light/dark toggle anywhere. Everything comes from `plenty-ui`. Nothing is typed into the app.

### 5.1 First open (`Designs/20261214 Plenty To Do First open.png`)

- The icon, "Plenty To Do", and: "Your lists stay on this phone. Nothing is sent anywhere unless you choose Plenty Connect, and there are no ads, no tracking and no account."
- **Start fresh** (main, accent) · **Bring in a backup** (outlined) · **Join Plenty Connect** (outlined, with the Plenty Connect logo) · "Read the privacy policy" (opens `https://apps.plentysoftware.org/privacy/` in the browser and stays on the screen, as Plenty Core does).
- **Use Plenty Connect?** comes next when another Plenty app on the phone has joined (Plenty Core's join step, with the household's name and what To Do syncs: "To-dos", today's word).
- Then **Pick your look** (§5.2), then Today.
- Permissions are asked for only when needed: notifications the first time a reminder is set or a notification switch is turned on (today's words: "Reminders need notifications. Turn them on in the phone's settings for Plenty To Do."); the camera when a code is scanned.
- First open is done once and remembered (`welcomed`, this phone's own).

### 5.2 Pick your look (`…Pick your look.png`)

- Title "Pick your look". Line: "How your lists show. You can change this any time in Settings › Lists and look."
- Two big choice cards, each with a small preview: **Sticky notes** ("Each list a coloured sticky note, on charcoal and yellow") and **Planner** ("Plain cards with a progress bar, on plum and lavender"). The chosen one has an accent outline and a tick. Sticky notes is chosen to start.
- **Carry on** (main). Picking sets the look and its two colours.
- Screen readers: each card is one button, "Sticky notes. Each list a coloured sticky note. Selected".

### 5.3 Today (`…Today.png`)

- **Top bar:** "Today" · cog. Search bar "Search to-dos" (searches every list's open to-dos; no match: "No to-dos match").
- **Overdue** (label in the late colour; the detail line in the late colour too, with the word "Due"), **Today · Monday 14 December**, **Coming up**. Each to-do is a card: the tick circle, the title, a detail line (list · time or day · repeat · first line of notes, joined with " · "), an **HA** badge for lists kept in step with Home Assistant. Done ones today stay, ticked and crossed out, detail "List · Done".
- Empty: "Nothing due today. Tap + to add something." Nothing at all due: "Nothing due. Nice." (today's words).
- Tap the circle: tick or untick (a repeating to-do brings the next one: "Done. The next one is added."). Tap the card: Change to-do. View-only lists: "View only: you can see this list. Ask whoever shared it if you need to change it."
- **+** (main): New to-do, due today, in the last list used.
- Shopping lists are left out of Today.

### 5.4 Lists and Shopping (`…Lists sticky notes.png`, `…Lists Planner.png`, `…Shopping.png`, `…Lists options menu.png`)

- **Top bar:** "Lists" (or "Shopping") · sort · ⋮ · cog. Search bar "Search lists" / "Search shopping". Chips: **All · Pinned · Shared · Archived** (Shopping: All · Pinned · Archived).
- **Sort menu** (the shared ⋮-style menu with a tick on the current one): Custom · A to Z (tap again: Z to A) · Due date. Remembered.
- **⋮ menu:** Show as one column (or Show as a grid) · Arrange lists.
- **Grid** of two columns (one column if chosen; tablets and sideways: more columns). Pinned lists first.
- **Sticky notes look:** each list a note in its colour (eight pale colours, or picked; dark ink), name in bold, a pin at the top right (48dp, "Pin House" / "Unpin House"), "4 to do" (or "All done", "Nothing on it yet"), up to a few open to-dos with small empty boxes, "and 2 more", then a badge: **HA** (Home Assistant colour), **Household**, or **Shared**.
- **Planner look:** the same content on plain cards (#1E1C25 with a faint border in true black), "2 of 6 done" and a progress bar in the accent, round tick circles.
- **Empty and no match** (today's words): "No lists match your search." · "No pinned lists. Tap the pin on a list to keep it at the top." · "No shared lists yet. Lists you share through Plenty Connect, and Home Assistant's lists, show here." · "Nothing in Archived. To tuck a list away, open it and pick Archive from its menu, or hold it and tap Archive." No lists at all (the layout sheet's empty screen): "No lists yet" · "Lists you make, and lists people share with you, show up here." · **Make a list**.
- **+** (main): New list / New shopping list (the Change list dialog, §5.8).
- **Hold** a list: selecting (§5.5).

### 5.5 Selecting and arranging (`…Selecting.png`, `…Selecting Delete and Undo.png`)

- Hold a list: it's selected, everything jiggles (not with Less motion on), and the top bar shows **× · "1 selected" · Pin · Colour · Archive · ⋮**.
- Tap other lists to add them. Drag a list to move it (Custom order). If the sort isn't Custom, dragging asks "Switch to Custom to arrange them yourself?" · Switch to Custom / Cancel (today's words).
- **Pin** (or Unpin when all are pinned) · **Colour** (Automatic, Colour 1 to 8) · **Archive** (or Take out of Archived): "2 moved to Archived" · **⋮:** Select all · **Delete** (new, §6.2).
- Screen readers: each list offers Move earlier and Move later; the long-press action is called "Arrange".
- × or Back ends selecting.

### 5.6 Inside a list (`…Inside a list.png`)

- **Top bar:** back · the list's name · Change list (pencil) · ⋮ (Send once · Share as text · Share · Archive · Clear done ones · Delete list, in red). Smart lists show no Change list, Archive, Clear done ones or Delete.
- Under the bar, one line saying where it's kept, with its badge: "Kept in step with Home Assistant through Plenty Connect." · "Shared through Plenty Connect: …" · "The household's list, from Plenty Connect. Everyone it's shared with sees the same to-dos." · "This list is only on this phone: not backed up or synced." · "Shared by Sarah: can edit".
- Open to-dos as cards (in their order; drag to move), then **"Done (2), tap to hide"** with the done ones crossed out, when Move ticked to-dos to the bottom is on. Off: they stay where they are, crossed out.
- Empty: "Nothing here yet. Type below to add your first to-do."
- **Add a to-do** bar at the bottom (a text box and an accent + button, "Add"), above the keyboard. New to-dos go at the top or bottom (setting).
- Delete list asks: "Delete the list "House" and every to-do in it?" · Delete (red) / Cancel. It goes to the bin.
- View-only list: no add bar, the line "This list is view only".

### 5.7 New to-do and Change to-do (`…Change to-do.png`)

- **Top bar:** back · "New to-do" / "Change to-do" · ⋮ (Move to list · Share this to-do · Delete, in red).
- **What needs doing** (text box, focused on a new one) · **Notes**.
- **When:** chips Today · Tomorrow · This weekend · Pick a date · No date.
- A card of rows: **Time** (All day, or a time; "Add a time too?") · **Repeat** (No repeat, Every day, Weekdays, Every week, Every fortnight, Every month, Every year) · **Remind me** (Off, At the time, 10 min before, 1 hour before; for a day with no time: "On the day, 9:00 am") · **List**.
- **Save** pinned full-width at the bottom (the screen's one main action). "Give it a name first" when the title is empty.
- Leaving with changes asks once: "Throw away your changes?" · Throw away / Keep editing.

### 5.8 Change list (dialog, as today)

The shared Plenty dialog, which scrolls with its title and buttons always in view: **List name** · **Colour** (Automatic and the eight colours, each spoken "Colour 3") · **Shopping list** switch · **Where it's kept** (Plenty Core's share sheet: On your account, Shared with family (everyone or chosen people, each can edit or view only), This phone only) · **Home Assistant list** (None, or one an admin ticked) · Cancel / OK. Problems: "Give it a name first" · "There's already a list with that name" · "That name is too long. Keep it under 200 characters."

### 5.9 Notifications (no picture)

- **Reminder** (channel `due`): the to-do's title, its list, **Done** (ticks it; a repeat brings the next). Tap opens the list.
- **List changed** (channel `changes`): one quiet notification per list someone else changed, "House was changed" · "Added 2 to-dos", updated without buzzing again, cleared when the app opens. **New list:** "New list: Garden" · "Tap to open it". Only while the app is closed, checked as often as Plenty Connect syncs.

### 5.10 Widgets and shortcuts (new, §6.1 and §6.4) (`…Widgets and shortcuts.png`)

## 6. The new features

Build after the rest checks out (§13).

### 6.1 Widgets (shell layouts, Rust behind them)

- **Today widget** (resizable, 4 × 2 to start): a header in the app colour, "Today" · "Monday 14 December · 3 to do", and a + (New to-do). Then overdue and today's open to-dos with their circles (tap to tick, from the widget), then done ones crossed out. Tap a title: Change to-do. Empty: "Nothing due today."
- **List widget:** pick a list when it's added (shopping lists too). The list's name and "9 to do", its open to-dos with boxes to tick. Tap the name: the list. In the Sticky notes look it's the note's colour.
- **Widget style** (Make it yours): Match the app (default), Light, Dark (Plenty Core's choices).
- Each widget's choice of list is this phone's own and never exported. Widgets update after every change and after each sync.
- View-only lists can be shown but not ticked.

### 6.2 Delete while selecting

- ⋮ › **Delete** while lists are selected. No dialog: they go to the bin with "2 lists moved to the bin · Undo" (Standard §5.3: prefer Undo). The first delete in the app explains the bin once (Plenty Core's pattern).
- Lists you don't own (shared with you, or household lists if you aren't an admin) can't be deleted: Delete is left out of the ⋮ when any of them is selected, and a line says "You can only delete lists you made."

### 6.3 .ics and Markdown, in and out

- **Your data › Choose what to export** gains two formats beside today's own file: **Calendar file (.ics)**: every to-do as a `VTODO` (`SUMMARY`, `DESCRIPTION` for notes, `DUE` with or without a time, `STATUS:COMPLETED` and `COMPLETED` when done, `RRULE` for repeats, `CATEGORIES` = the list's name); **Markdown (.md)**: a `# List name` heading for each list, then `- [ ] to-do` / `- [x] to-do`, notes indented under it.
- **Choose what to import** takes .ics (`VTODO` only; events are skipped and counted), Markdown in the same shape, and today's plain text ("[ ] milk" lines). Imports always add (Standard): a list named by `CATEGORIES` or a heading is matched by name, otherwise made; nothing is removed. It says what it did: "Added the list Garden with 4 to-dos" · "Added 12 to-dos".
- Limits as today: 5,000 lines, titles 2,000 characters, list names 200; files over 5 MB refused in plain words. Never crash on a bad file.

### 6.4 Icon shortcuts and the Quick Settings tile

- Hold the icon: **New to-do** (opens New to-do, due today) and **Shopping** (opens the Shopping tab, or a new shopping list if there's none). Shortcut ids `new_todo` and `shopping`.
- **Quick Settings tile** "New to-do": opens New to-do.
- A line about them in Make it yours › Widgets: "Hold the To Do icon for New to-do and Shopping. The Quick Settings tile opens a new to-do."

## 7. Settings

### 7.1 The main page (`Designs/20261214 Plenty To Do Settings main page.png`)

Built by `plenty-ui`'s shared main page, in the fixed order. Top bar: back arrow, "Settings", search bar "Search settings". Header card: the checklist icon, **To Do**, "Your lists, reminders, syncing, your data and how To Do looks". No words under rows; accent icons; › on rows that open a page.

1. **Plenty Connect** · **Other ways to sync**
2. **Your data** · **Backups** · **Recycle bin**
3. **Your lists** (label): **Lists and look** (checklist icon) · **Home Assistant** (home icon)
4. **Notifications**
5. **Permissions**
6. **Look and feel** (label): **Make it yours** · **Accessibility** · **Language and region** · **Format**
7. **Privacy and security**
8. ~~Advanced~~: none
9. **Help and About** (label): **Help** · **Send feedback** · **About**

Android's app-settings button opens Settings at the main page (the exported `SettingsEntry` alias with `APPLICATION_PREFERENCES`; the settings screen itself not exported).

### 7.2 Lists and look (`…Settings Lists and look.png`)

Header: "Lists and look" · "How your lists look and how they're sorted, and what happens inside a list".

| Section | Row | Values · default | Key | ⓘ / short line |
|---|---|---|---|---|
| — | Look | Sticky notes / Planner · **Sticky notes** | `look` (`sticky`, `planner`) | Sticky notes: each list a coloured sticky note, on charcoal and yellow. Planner: plain cards with a progress bar, on plum and lavender. Picking one sets its colours; change them any time in Make it yours. |
| | Sort | Custom / A to Z / Z to A / Due date · **Custom** | `list_sort` (`custom`, `az`, `za`, `due`) | Custom is your own order: hold a note and drag it. Pinned lists always stay on top. |
| | View | Grid / One column · **Grid** | `grid` (true) | — |
| Inside a list | New to-dos go | At the top / At the bottom · **At the top** | `new_at_top` (true) | — |
| | Move ticked to-dos to the bottom | switch · **on** | `ticked_to_bottom` | On: ticked ones drop into a Done fold at the bottom. Off: they stay where they are, crossed out. |
| Shopping | Always show the Shopping tab | switch · **off** · line "It shows by itself once there's a shopping list" | `shopping_tab` | The Shopping tab shows by itself once there's a shopping list (like Home Assistant's shopping list). Turn this on to have it before then. |

### 7.3 Home Assistant (`…Settings Home Assistant.png`)

Header: "Home Assistant" · "Keep lists in step with Home Assistant's to-do lists, through Plenty Connect".
- **Home Assistant** row with its state: "Needs Plenty Connect" (tap: the Plenty Connect page) · "Not linked on your server" (tap: a dialog with how to link it) · "Linked, 3 lists".
- **Home Assistant lists:** each list an admin ticked, with the list it's kept in step with here, or "Not here". Tap: opens that list.
- The note: "An admin picks which Home Assistant lists come through, on your Plenty Connect server. To link one of your lists, open it, tap Change list and pick the Home Assistant list."

### 7.4 Notifications

Header: "Notifications" · "Reminders when a to-do is due, and a quiet note when someone changes your lists".

| Section | Row | Default | Key |
|---|---|---|---|
| Reminders | Remind me | **on** | `reminders` |
| | Reminder time for a day | **9:00 am** | `day_reminder_at` (minutes, 540) |
| | Note: "Reminders still come after the phone restarts. The next 40 due to-dos are set at a time." | | |
| List changes | When someone changes a list | **on** | `notify_changes` |
| | When a new list is added | **on** | `notify_new_lists` |
| Android | Notification settings (last row) | | |

Each switch's ⓘ keeps today's words. Turning one on asks for notifications if needed.

### 7.5 Permissions

Plenty Core's page: Notifications ("Reminders when a to-do is due, and a quiet note when someone changes one of your lists."), Alarms and reminders (today's words about arriving on the minute), Camera ("Only to scan a QR code: moving your data, sending a list once, joining Plenty Connect or pairing another device. No photos are taken or kept.").

### 7.6 Make it yours (`…Settings Make it yours.png`)

Plenty Core's page with To Do's rows: **Widgets** (Add the Today widget · Add a list widget · Widget style · the shortcuts line) · **Theme** · **App colour** · **Accent** · **Same colours in every Plenty app** · **Home Assistant colour** (#18BCF2, the badge colour) · **Style** · **Corners** · **Spacing** · **Names under the tabs**.

### 7.7 The shared pages, as they apply here

- **Plenty Connect:** Plenty Core's page, with what To Do syncs: "To-dos" (`todo`). Sync now, background sync, the encrypted link, Disconnect this app, Leave the server.
- **Other ways to sync:** Sync with another device (pair once by QR code, 6-digit check, encrypted, same Wi-Fi) · Sync through a folder. Lists kept on this phone only never go.
- **Your data:** Choose what to export (tick boxes: **Lists and to-dos · Settings · Plenty Connect details**; formats: Plenty To Do file, .ics, Markdown) · Choose what to import · Transfer between devices · On this phone: What's stored · Reset all settings (red). Reset leaves lists alone.
- **Backups:** Back up now ("No backups yet" / "Last backup: …") · Back up every day (off; `daily`) · Folder ("Any folder on this phone or a cloud folder. The newest 8 backups are kept there.") · Keep a copy on Plenty Connect (on; `to_connect`; only when joined) · Password for backups · Restore from a backup ("Lists and to-dos you don't have are added back; nothing you have now is removed."). Backups named `plenty-to-do-YYYY-MM-DD-HHmm.json`.
- **Recycle bin:** deleted lists (with their to-dos), deleted to-dos and cleared done ones, each brought back whole, 30 days (`…Settings Recycle bin.png`).
- **Privacy and security:** App lock · Hide from screenshots · **Other Plenty apps:** Share what's due today (on; `share_today`; today's ⓘ) · **What leaves this phone:** today's note.
- **Language and region / Format:** shared. Dates and times in Format's style ("Monday 14 December", "6:00 pm").
- **Help:** the repo's `#help`. **Send feedback:** shared. **About:** §4 #17.

## 8. Lists and to-dos: rules the app must keep

- **Lists are known by name** on the server and in files. Names are unique on the phone; a clash with someone else's list gets a suffix on this phone only (" · Household", " · Sarah"). Each list also has its own `key`, the same on your other devices (Sync with another device, folder sync).
- **Shopping lists** (`kind: "shopping"`, sent as `shopping: true`) show only in Shopping, never in Lists or Today.
- **Default list** "To do" is made once, not again on a reinstall or a rejoin (a bug fixed in 0.9.0: keep the fix).
- **Due:** a time (`due`, ms) or a day with no time (`dueDate`, "YYYY-MM-DD"). Overdue is before today; Today is today; Coming up is after.
- **Repeats** (daily, weekdays, weekly, fortnightly, monthly, yearly) are this phone's own: ticking one adds the next. Month ends roll to the last day of a shorter month.
- **Reminders:** at the due time minus `remindBefore` (0, 10 or 60 minutes); a day with no time reminds at the day reminder time. The next 40 are set at a time; set again after a restart, an update, a time-zone or clock change, and when exact alarms are allowed. Reminders and repeats never sync; due dates do (and go to Home Assistant).
- **Pinned and archived:** your own lists keep them on Plenty Connect; others' lists keep them on this phone. They come back on a new phone (a bug fixed in 0.9.0: keep the fix).
- **View-only lists** can't be changed anywhere: not in the list, Today, widgets or the editor.
- **Sorting:** Custom (your order, by drag), A to Z, Z to A, by due date (soonest first, no date last). Pinned first always.
- **Limits:** list names 200 characters; titles 2,000; 5,000 lines in a text import. A full phone keeps changes in memory and says "Your phone is full, so your latest changes aren't saved yet. Free up some space and they will be."
- **The store never loses data:** a file it can't read is kept aside as `todo.json.unreadable-<time>`, and writes go through a temporary file.

## 9. Data: what's kept, the takeover, sync, import and export

**What today's app keeps** (the takeover reads these once, checks them, and moves them into Plenty Core's store):

| Where | Holds | Kept? |
|---|---|---|
| `files/todo.json` | every list (`TodoList`: name, color, share, haList, order, kind, pinned, archived, serverId, owner, local, nameSuffix, rev, dirty, deleted, was, key) and to-do (`TodoItem`: id, list, title, done, due, dueDate, notes, order, remind, remindBefore, repeat, by, updated, rev, dirty, deleted, share, ha, haList, listId), including deletions not yet sent | Yes, every field, including the ones waiting to sync |
| `plenty_todo` | the settings in §7 (keys as listed), plus `tab` and `welcomed` | Settings: yes. `tab`, `welcomed`: this phone's own (`phoneOnly`) |
| `plenty_todo_backup` | `daily`, `to_connect`, plus `folder`, `last`, `problem`, `server` | `daily`, `to_connect`: settings. The rest: this phone's own |
| Shared bin entries | kinds `todo_list` and `todo` | Plenty Core's bin takeover; keep these kinds so old entries can be brought back |
| Plenty Connect, pairing, folder sync, backup password, app lock | the shared code's own files | Plenty Core's takeover (as Calculator: nobody rejoins or pairs again) |

After the takeover: reminders are set again, the widget(s) drawn, and a sync runs if joined.

**Plenty Connect (protocol v1 unchanged, Standard §19):** collection `todo`. Records: each to-do, and lists made on the server or by an admin as records with `data.kind: "list"` (name, colour, share, shopping, pinned, archived). Send null to clear; keep fields you don't understand. Check `hello.features`, never version numbers. Household lists belong to all admins together. A server refusal shows its reason in plain words; refused changes are kept, never lost (a bug fixed in 0.9.0: keep the fix). Leaving the server keeps lists on the phone and remembers each list's old record id (`was`), so rejoining the same server takes them back without copies.

**Sync with another device and folder sync:** the `todo` collection through `plenty-sync`, deletions to the bin, lists kept on this phone only filtered out. Must keep working with a phone still on the Kotlin app (Standard §19.3).

**The app's own format stays readable both ways:** `plenty-to-do-YYYY-MM-DD-HHmm.json` (today's `exportJson`, the same as a backup). Old files must import into the new app, and new files into 0.20.4. Text from Send once or Share as text ("House\n[ ] Bins\n[x] Water the garden") comes in as a new list.

**Settings file:** the shared readable JSON. Rules: `look` is `sticky` or `planner`; `list_sort` is one of `custom`, `az`, `za`, `due`.

## 10. Inventory: the definition of done

Copy this into `docs/REWRITE.md` and tick each one off against the new app.

**Screens:** First open · Use Plenty Connect? · Pick your look · Today · Lists (both looks, grid and one column) · Shopping · Selecting and arranging · Inside a list · New to-do / Change to-do · Change list (dialog) · the sort and ⋮ menus · Send once (QR) · Settings and every page in §7 · Recycle bin · Widgets (Today, list) · the tile.

**Features (from the website listing, checked against the code):**
- [ ] Three tabs, Today, Lists and Shopping, in a coloured bar at the bottom; Settings is the cog at the top right
- [ ] Two looks, Sticky notes or Planner, picked when you start and changeable any time
- [ ] Lists as notes: a grid of colourful lists you can pin, archive and arrange by dragging; select several; search; chips
- [ ] Due dates and reminders: dates, times, reminders before they're due, repeats, a Done button on the notification
- [ ] Shopping lists get their own tab, ticked items sliding to the bottom
- [ ] Shared lists: the household or chosen people (can edit or view only) through Plenty Connect, or this phone only
- [ ] Home Assistant lists through Plenty Connect, both ways
- [ ] Your other device: Sync with another device (QR, encrypted, Wi-Fi) or through a folder
- [ ] Plenty Clock reads what's due today; off in Privacy and security
- [ ] Notifications when someone changes a list and when a new list is added
- [ ] Plenty Connect: join, sync every 15 minutes or as picked and soon after changes, Sync now, leave
- [ ] Your data and Backups: choose what to export and import (settings too), Transfer between devices, daily backups to a folder and the server, restore adds
- [ ] Make it yours and Accessibility (every shared setting honoured)
- [ ] Privacy and security: App lock, Hide from screenshots
- [ ] For tinkerers: settings as readable JSON, What's stored
- [ ] Send once (a list as a QR code), Share as text, Share this to-do, Clear done ones, Move to list
- [ ] Send feedback: email or GitHub
- [ ] **New:** Today widget · list widget · Widget style · Delete while selecting with Undo · .ics and Markdown export and import · New to-do and Shopping shortcuts · Quick Settings tile

**Permissions:** internet · notifications · exact alarms · start after restart · camera (scanning only). Nothing else.

**Notifications:** reminders (`due`, with Done) · list changes (`changes`).

**Other apps:** the `today` provider for Plenty Clock, signature-protected.

## 11. Crates

These are candidates. Test each on the Pixel 9a, run `cargo deny`, credit each in About and the README, and name them in the outline.

| Job | Crate | Licence | Notes |
|---|---|---|---|
| Dates, repeats, "This weekend", time zones | `jiff` | MIT or Unlicense | Calendar-correct adding of days, weeks, months and years; local times that follow the phone's zone. Pure Rust. Use Plenty Core's if it already has one (rule 9). |
| .ics in and out | `icalendar` | MIT or Apache-2.0 | Reading and writing `VTODO`. Check it reads Nextcloud Tasks and Tasks.org exports, and that bad files give problems, not panics. Our own small reader/writer if it falls short (say which in the outline). |
| Markdown in and out | our own code | — | Only headings and `- [ ]` lines: no crate needed. |
| JSON (store, export, records) | `serde`, `serde_json` | MIT or Apache-2.0 | Already in Plenty Core. |
| Sync, sharing, backups, bin, Move, QR | Plenty Core | GPL-3.0 | `plenty-sync`, `plenty-backup`, `plenty-ui`: never the app's own. |

## 12. For Plenty Core and the Plenty Connect chat

**Plenty Core first (Standard §17 rule 9), because other apps need them too:**
1. `plenty-ui` **arrangeable grid**: a grid or column of cards that you hold to select, drag to reorder (with the jiggle, off with Less motion), with Move earlier and Move later for screen readers, under a selection top bar (× · count · actions · ⋮). Notes, Recipes and Wallet will use it. This is the hard part of the app.
2. `plenty-ui` **form screen** with one Save pinned at the bottom and "Throw away your changes?" on leaving (shared with Warranty).
3. `plenty-ui` **choice cards** for first-open steps that can't wait (To Do's look; Budget's way of keeping track).
4. `plenty-ui` **bottom bar** that can gain or lose a tab while open (Shopping appears when the first shopping list does).
5. `plenty_shell::widget` **list widgets**: a scrolling list of rows with a tick button each, worked through Rust, and widget setup (pick a list).
6. **Undo messages** on any page ("2 lists moved to the bin · Undo").
7. The shell's **exact alarms** and reminders that survive a restart, update, time-zone and clock change, with a Done action on the notification.
8. The **content provider door** for other Plenty apps (To Do's `today`), signature-protected, read-only.

**For the Plenty Connect chat** (it owns the Standard, the layout sheet and the listings):
1. Standard §19.6: note Declan's exception for Plenty To Do (four new features in the rewrite release).
2. Standard §18 and the layout sheet: To Do now has widgets, shortcuts and a tile; its top bar on Lists and Shopping is sort · ⋮ · cog.
3. Layout sheet page 7: first open's choices that can't wait come as their own full step after the one screen (To Do's Pick your look), not a box over the app.
4. Standard §9 "Export/import": add .ics `VTODO` and Markdown to the formats named.
5. `apps.py` and the website listing: add widgets, the shortcuts and tile, Delete while selecting, and .ics and Markdown to To Do's feature list when 0.21.0 is released; "calmer" becomes "plainer" in the Planner line.
6. Nothing for the server: protocol v1 and the `todo` collection stay as they are.

## 13. Order of work

1. **Outline** to Declan (crates, order, time); wait for go.
2. **Plenty Core gaps** in §12 first, each with tests, in a new Plenty Core release.
3. **The store and rules** in §8, with test vectors (today's unit tests as a guide to the cases: `TodoStoreTest`, `TodoDataTest`, `TodoSyncStoreTest`, `TodoPhoneSyncTest`).
4. **Today, Lists, Shopping**, both looks, search, chips, sort, the ⋮.
5. **Selecting and arranging.**
6. **Inside a list**, the to-do screen, the Change list dialog, Send once and Share.
7. **Reminders and notifications.**
8. **Plenty Connect, sharing and Home Assistant**, then Sync with another device and folder sync.
9. **Settings**, every page in §7.
10. **Data:** the takeover (§9), export and import both ways, Backups, Transfer between devices, the bin.
11. **Shell:** the `today` provider for Plenty Clock.
12. **Check against the inventory (§10)** with every check green, before any new feature.
13. **The new features** (§6).
14. **Release 0.21.0 (beta)** when every check passes. Release note: "Rewritten in Rust on Plenty Core. Everything is where it was, with home-screen widgets (Today and a list), shortcuts and a Quick Settings tile, Delete when you've selected lists, and .ics and Markdown export and import." Then the wrap-up, STATUS and the card.

## 14. Checks

- **Unit tests** for the store, due dates, repeats (month ends, weekdays), sorting, reminders' times, import and export (old files in, new files read by the old app's rules; .ics and Markdown round trips; bad files refused in words), and the takeover.
- **Build, screens** (all six: phone, small phone, tablet, sideways, large text, dim dark), in both looks and with the Shopping tab on and off. Read every screenshot, because this is its first release on Plenty Core.
- **Household check** (debug and release): an old phone's lists come back; a work phone's stay its own; a list shared view only can't be changed; a household list shows on both; Home Assistant lists show their badge.
- **Mixed household:** a Rust phone and a Kotlin phone (0.20.4) on the same account, through Plenty Connect and through Sync with another device: lists, to-dos, deletions, pins and archives agree both ways.
- **Takeover test:** install 0.20.4, join a test server, make lists in both kinds (one shopping, one household, one this phone only), to-dos with times, days, repeats and notes, pins and archives, items in the bin, a backup folder, App lock, Planner look; update to the new app; everything is there, reminders still come, nobody rejoins.
- **Reminder check:** a reminder at a set minute comes on time with exact alarms allowed; after a restart; after a time-zone change; Done on the notification ticks it and a repeat brings the next.
- **Accessibility:** every icon and tick spoken; notes read as one item with their badges and pin; Move earlier / later; 48dp targets; contrast (dark ink on every note colour, the late colour, the accent in both looks) in all three themes; largest text with nothing cut off.

## 15. Still open

- **"Phone" in the pairing and Move steps** ("Pair a phone", "Scan another phone's code", "Send to a phone nearby"): Plenty Core left these for a design chat. Talk's design chat chose "device" wording; if Plenty Core has changed them by then, To Do uses Plenty Core's words.
- **Backups keep 8, not 10** (§4 #16): the Standard's number. Say so in the release note only if Declan asks.
- **The rest of the Plenty icon set** (back, more, plus, search and the app's own: today, lists, cart, pin, colour, archive): the mock-ups use plain drawings in the family's line style. Use Plenty Core's set when a design chat has drawn it; until then convert today's app icons with `tools/icons/convert.py --from`.

## 16. Pictures and where the files go

**Declan puts these in the inbox:**
- This handover → `/srv/plenty-inbox/4-Apps/To-Do/Handovers/`
- The pictures → `/srv/plenty-inbox/4-Apps/To-Do/Designs/`
- `20261212 Plenty To Do rewrite handover 1.1.0.md` → `/srv/plenty-inbox/9-Old/`

Claude Code then updates the card (`README.md`) and adds a line to `Inbox-log.md`.

**The pictures** (390 px wide at 2×, true black theme):

| Picture | Shows |
|---|---|
| `20261214 Plenty To Do First open.png` | First open, one screen (§5.1) |
| `20261214 Plenty To Do Pick your look.png` | The look step (§5.2) |
| `20261214 Plenty To Do Today.png` | Today, title only, date in the label (§5.3) |
| `20261214 Plenty To Do Lists sticky notes.png` | Lists, Sticky notes, sort · ⋮ · cog, no dashed note (§5.4) |
| `20261214 Plenty To Do Lists Planner.png` | Lists, Planner look (§5.4) |
| `20261214 Plenty To Do Lists options menu.png` | The ⋮ with Show as one column and Arrange lists (§5.4) |
| `20261214 Plenty To Do Shopping.png` | Shopping (§5.4) |
| `20261214 Plenty To Do Selecting.png` | Selecting: × at the left, Pin, Colour, Archive, ⋮ (§5.5) |
| `20261214 Plenty To Do Selecting Delete and Undo.png` | The ⋮ with Delete, and the Undo message (§6.2) |
| `20261214 Plenty To Do Inside a list.png` | A list with the Done fold and the add bar (§5.6) |
| `20261214 Plenty To Do Change to-do.png` | The to-do screen with the pinned Save (§5.7) |
| `20261214 Plenty To Do Widgets and shortcuts.png` | Today widget, list widgets (Match the app, Light), the icon's shortcuts (§6.1, §6.4) |
| `20261214 Plenty To Do Settings main page.png` | The main page in its fixed order, Home Assistant under Your lists (§7.1) |
| `20261214 Plenty To Do Settings Lists and look.png` | A sub-page: header card, values, switches (§7.2) |
| `20261214 Plenty To Do Settings Home Assistant.png` | Home Assistant (§7.3) |
| `20261214 Plenty To Do Settings Make it yours.png` | Make it yours with Widgets first (§7.6) |
| `20261214 Plenty To Do Settings Recycle bin.png` | The bin in the sub-page style (§7.7) |

The live design canvas these came from is Declan's, in Claude ("Plenty To Do design").
