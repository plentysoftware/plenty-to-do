<p align="center">
  <img src="assets/logo.svg" width="112" alt="Plenty To Do icon">
</p>

<h1 align="center">Plenty To Do</h1>

<p align="center">
  <strong>Just to-do lists. Free · No ads · No account.</strong><br>
  A free, open-source Android app for simple to-do lists that stay on your phone.<br>
  Works offline, syncs with Home Assistant if you have it, and shares lists phone to phone over Wi-Fi.
</p>

<p align="center">
  <img alt="Beta 0.3.1" src="https://img.shields.io/badge/status-beta%200.3.1-F5C842">
  <img alt="Android 8.0 or newer" src="https://img.shields.io/badge/Android-8.0%2B-2A2823">
  <img alt="Licence: GPL-3.0" src="https://img.shields.io/badge/licence-GPL--3.0-2A2823">
  <img alt="No account, no ads, no tracking" src="https://img.shields.io/badge/no%20account%20·%20no%20ads%20·%20no%20tracking-grey">
</p>

<p align="center">
  <a href="https://github.com/d-plenty/plenty-to-do/releases/latest/download/plenty-to-do.apk"><img alt="Download the APK from GitHub" src="docs/badge-download-apk.svg" height="54"></a>
  <a href="https://d-plenty.github.io/plenty-to-do/"><img alt="Get it from Plenty To Do's own F-Droid repo" src="docs/badge-fdroid-repo.svg" height="54"></a>
  <a href="https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/d-plenty/plenty-to-do"><img alt="Get it on Obtainium" src="https://raw.githubusercontent.com/ImranR98/Obtainium/main/assets/graphics/badge_obtainium.png" height="62"></a>
</p>

<p align="center">
  <a href="#get-it">Get it</a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#home-assistant">Home Assistant</a> ·
  <a href="#sharing-between-phones">Sharing between phones</a> ·
  <a href="#backups">Backups</a> ·
  <a href="#accessibility">Accessibility</a> ·
  <a href="#questions">Questions</a> ·
  <a href="BUILD.md">Build it</a> ·
  <a href="PRIVACY.md">Privacy</a> ·
  <a href="TERMS.md">Agreement</a>
</p>

| | | |
|:-:|:-:|:-:|
| <img src="docs/screenshots/1-lists.png" width="240" alt="Lists as sticky notes"> | <img src="docs/screenshots/2-house.png" width="240" alt="The House list"> | <img src="docs/screenshots/3-todo.png" width="240" alt="Editing a to-do: date, time, reminder and repeat"> |
| Your lists | A list | Dates, reminders, repeats |
| <img src="docs/screenshots/4-shopping.png" width="240" alt="Shopping lists as notes"> | <img src="docs/screenshots/5-groceries.png" width="240" alt="A shopping list"> | <img src="docs/screenshots/6-today.png" width="240" alt="Today across every list"> |
| Shopping | A shopping list | Today |
| <img src="docs/screenshots/7-planner.png" width="240" alt="The Planner look"> | <img src="docs/screenshots/8-dark.png" width="240" alt="Dark mode, true black"> | <img src="docs/screenshots/9-backups.png" width="240" alt="Backups to Documents, a cloud folder or Nextcloud"> |
| The Planner look | Dark mode | Backups |
| <img src="docs/screenshots/10-arrange.png" width="240" alt="Hold a note to arrange or select several"> | <img src="docs/screenshots/11-sort.png" width="240" alt="Sort and view: your own order, A to Z, due date and more"> | |
| Hold to arrange | Sort and view | |

<sub>Screenshots with made-up lists.</sub>

## Get it

Three ways, all the same APK signed with the same key, so you can switch between them:

- **GitHub:** [download plenty-to-do.apk](https://github.com/d-plenty/plenty-to-do/releases/latest/download/plenty-to-do.apk) and open it on your phone (Android asks you to allow installing from your browser or files app the first time).
- **F-Droid:** add [Plenty To Do's own F-Droid repo](https://d-plenty.github.io/plenty-to-do/) (it works in F-Droid, Droid-ify and Neo Store), then search for Plenty To Do. Updates come through F-Droid.
- **Obtainium:** [add it to Obtainium](https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/d-plenty/plenty-to-do) and it installs each new GitHub release as it comes out.

Android 8.0 or newer. No Google Play services needed.

An iPhone and iPad version will follow once the Android one is settled.

## What it does

- **Lists, simply.** Make as many as you like. Type and press Enter to add; tick to finish; Undo if you slip.
- **Two looks.** *Sticky notes* (the default: bright notes on a clean board) or *Planner* (calm cards in plum and lavender). Pick in setup, change any time.
- **Your colours.** Change the note colour and the top bar colour; the app icon follows. Light, dark or the same as the phone, with true black on by default.
- **Due dates, reminders and repeats.** Today, tomorrow, this weekend or any day, with a time if you like. Reminders work with the app closed and no internet: at the time, a while before, or at a set time of your choosing (on the day or the day before), with Done and "In 1 hour" right on the notification. Repeating to-dos come back on their next day when ticked.
- **Notes your way.** Pin a note to keep it at the top. Sort by your own order, A to Z (or Z to A), due date, most to do or recently changed; grid or list. Hold a note and they jiggle: drag one where you want it, or tap several to pin, recolour, archive or delete them together.
- **Archive.** Put a list out of the way without losing it. It keeps syncing and its reminders still go off.
- **Your own order of to-dos.** A list can go by due date or your order: hold a to-do to move it.
- **Today.** What's overdue, what's on today and the week ahead, across every list. And search, with filters (overdue, has a date, reminder, repeats, shopping, Home Assistant, done).
- **Shopping.** Mark a list as a shopping list (or sync Home Assistant's) and a Shopping tab appears, with your shopping lists as notes (even just one): plain tick-off lists, kept in your own order. Shopping lists only show there, never twice. Type `milk, bread, eggs` to add three at once.
- **Settings you can search.** Type "dark", "backup" or "token" in the Settings bar.
- **Local first.** Everything is on your phone and works with no signal. Home Assistant and other phones are optional extras that keep in step when they can.

## Home Assistant

Link Home Assistant and its to-do lists (Local To-do, Shopping List, and any other to-do integration) show up in the app, marked **HA**. Add, tick, edit or remove something on either side and it turns up on the other.

- **Sync all lists** is on by default, so a new list you make in Home Assistant appears in the app by itself. Turn it off to pick just some.
- Due dates (and times) and notes go both ways, where the Home Assistant list can keep them.
- Reminders and repeats are kept on each phone. Tick a repeating to-do and Home Assistant just sees its date move on.
- A home address and an optional away address (Nabu Casa, a Cloudflare tunnel, Tailscale…). It tries home first.
- With the app closed, it checks about every 15 minutes and tells you when someone else changes a list, in one notification per list that updates quietly ("2 new, 1 ticked on Shopping list"), and when a new list turns up. Each can be turned off, and tapping one opens that list.
- It uses a long-lived access token (your name in Home Assistant → Security → Long-lived access tokens). The token is sealed in Android's key store, never put in backups, and only sent to the addresses you typed. Plain http is only allowed to addresses on your home network or Tailscale.

## Sharing between phones

Settings → Share with a device. One phone shows a QR code, the other scans it, and the lists you tick keep in step between the two whenever both have the app open on the same Wi-Fi. No internet, no account, no server: everything goes straight between the phones, sealed with a key only those two have (XChaCha20-Poly1305).

If both phones are linked to Home Assistant, they already share its lists through it. A phone without Home Assistant can get them through one that has it.

## Backups

Backups happen once a day when your lists change, to every place you set up, each keeping the newest few:

- **Documents/Plenty To Do** on the phone: on from the start, nothing to set up, and it stays if the app is uninstalled.
- **A cloud folder**: Android's folder picker shows Google Drive, OneDrive, Dropbox, Nextcloud and others when their apps are installed.
- **Nextcloud or WebDAV**, straight from the app: sign in with Nextcloud once (the app gets an app password of its own, never yours), or type a WebDAV address, user name and password.

**Export** and **import** show a tick list: pick the lists, your settings and Home Assistant's address. Importing always goes alongside what's on the phone, unless you tick "Clear this phone first and start fresh". Backups never hold the Home Assistant token, the Nextcloud password or paired phones' keys.

## Accessibility

Plenty To Do is built to **WCAG 2.2 level AA**, the standard the Australian Government's Digital Service Standard and the Australian Human Rights Commission's guidance under the Disability Discrimination Act point to. Accessibility is a button on the very first screen and a page in Settings:

- **Text size** on top of your phone's own: Normal, Large, Larger, Largest. Nothing gets cut off.
- **Bold text**, **High contrast**, **Easier reading spacing** (more space between letters, words and lines, which can help with dyslexia) and **Underline links**.
- **Bigger buttons**: every button and tick box finger-sized or bigger.
- **Less motion**: no tilted notes, sliding or popping (also when your phone asks for less motion).
- **Messages stay longer**: messages and their Undo stay three times as long.
- Your own colours are adjusted where needed so words and ticks always have enough contrast.
- Works with **TalkBack** and your phone's own display settings. Every button says what it does, and colour is never the only way something is shown.
- **Checked with an automatic audit** (axe) on every screen for each release, in light and dark, both looks and odd custom colours. An automatic audit doesn't catch everything, so if something is hard to use, please [say so](https://github.com/d-plenty/plenty-to-do/issues).

## Questions

**Does it need the internet?** No. Home Assistant needs your network (or its away address), sharing needs the same Wi-Fi, and everything else works offline.

**Where's my data?** On your phone, in the app's own storage, and in your backup places. See the [privacy policy](PRIVACY.md) and the [agreement](TERMS.md).

**Something's wrong, or you'd like something added?** [Open an issue](https://github.com/d-plenty/plenty-to-do/issues).

## Build it

See [BUILD.md](BUILD.md). It's a Capacitor app (TypeScript and React, with a little Java for Android's side).

## Licence

GPL-3.0. Provided as is, with no warranty. Parts of the Android side (the Wi-Fi bridge, the key store helper) come from the same author's [Restock](https://github.com/d-plenty/Restock).
