<p align="center">
  <img src="assets/logo.svg" width="112" alt="Plenty To Do icon">
</p>

<h1 align="center">Plenty To Do</h1>

<p align="center">
  <strong>Just to-do lists.</strong><br>
  A free, open-source Android app for simple to-do lists that stay on your phone.<br>
  Works offline, syncs with Home Assistant if you have it, and shares lists phone to phone over Wi-Fi.
</p>

<p align="center">
  <img alt="Beta 0.1.0" src="https://img.shields.io/badge/status-beta%200.1.0-F5C842">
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
  <a href="#questions">Questions</a> ·
  <a href="BUILD.md">Build it</a> ·
  <a href="PRIVACY.md">Privacy</a>
</p>

| | | | |
|:-:|:-:|:-:|:-:|
| <img src="docs/screenshots/1-lists.png" width="200" alt="Lists as sticky notes"> | <img src="docs/screenshots/2-house.png" width="200" alt="The House list"> | <img src="docs/screenshots/3-todo.png" width="200" alt="Editing a to-do: date, time, reminder and repeat"> | <img src="docs/screenshots/4-shopping.png" width="200" alt="The Shopping tab"> |
| Your lists | A list | Dates, reminders, repeats | Shopping |
| <img src="docs/screenshots/5-today.png" width="200" alt="Today across every list"> | <img src="docs/screenshots/6-planner.png" width="200" alt="The Planner look"> | <img src="docs/screenshots/7-dark.png" width="200" alt="Dark mode, true black"> | <img src="docs/screenshots/8-home-assistant.png" width="200" alt="Home Assistant settings"> |
| Today | The Planner look | Dark mode | Home Assistant |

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
- **Due dates, reminders and repeats.** Today, tomorrow, this weekend or any day, with a time if you like. Reminders work with the app closed and no internet, with Done and "In 1 hour" right on the notification. Repeating to-dos come back on their next day when ticked.
- **Today.** What's overdue, what's on today and the week ahead, across every list. And search.
- **Shopping.** Mark a list as a shopping list (or sync Home Assistant's) and a Shopping tab appears: a plain tick-off list. Type `milk, bread, eggs` to add three at once.
- **Backups.** A copy in Documents/Plenty To Do each day your lists change (it survives uninstalling), plus export and import, either replacing what's there or adding alongside it.
- **Local first.** Everything is on your phone and works with no signal. Home Assistant and other phones are optional extras that keep in step when they can.
- **Accessibility.** Larger text, bold text and less movement, from the Aa button on the first screen or Settings → Accessibility. TalkBack works throughout.

## Home Assistant

Link Home Assistant and its to-do lists (Local To-do, Shopping List, and any other to-do integration) show up in the app, marked **HA**. Add, tick, edit or remove something on either side and it turns up on the other.

- **Sync all lists** is on by default, so a new list you make in Home Assistant appears in the app by itself. Turn it off to pick just some.
- Due dates (and times) and notes go both ways, where the Home Assistant list can keep them.
- Reminders and repeats are kept on each phone. Tick a repeating to-do and Home Assistant just sees its date move on.
- A home address and an optional away address (Nabu Casa, a Cloudflare tunnel, Tailscale…). It tries home first.
- With the app closed, it checks about every 15 minutes and tells you when someone else adds something ("New on House: Mow the lawn").
- It uses a long-lived access token (your name in Home Assistant → Security → Long-lived access tokens). The token is sealed in Android's key store, never put in backups, and only sent to the addresses you typed. Plain http is only allowed to addresses on your home network or Tailscale.

## Sharing between phones

Settings → Share with a device. One phone shows a QR code, the other scans it, and the lists you tick keep in step between the two whenever both have the app open on the same Wi-Fi. No internet, no account, no server: everything goes straight between the phones, sealed with a key only those two have (XChaCha20-Poly1305).

If both phones are linked to Home Assistant, they already share its lists through it. A phone without Home Assistant can get them through one that has it.

## Questions

**Does it need the internet?** No. Home Assistant needs your network (or its away address), sharing needs the same Wi-Fi, and everything else works offline.

**Where's my data?** On your phone, in the app's own storage, and in Documents/Plenty To Do if automatic backups are on. See [PRIVACY.md](PRIVACY.md).

**Something's wrong, or you'd like something added?** [Open an issue](https://github.com/d-plenty/plenty-to-do/issues).

## Build it

See [BUILD.md](BUILD.md). It's a Capacitor app (TypeScript and React, with a little Java for Android's side).

## Licence

GPL-3.0. Provided as is, with no warranty. Parts of the Android side (the Wi-Fi bridge, the key store helper) come from the same author's [Restock](https://github.com/d-plenty/Restock).
