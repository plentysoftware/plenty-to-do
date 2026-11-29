# Privacy policy

Plenty To Do is free, open-source software by D Plenty. This is what happens to your information. The same text is in the app (Settings → Privacy and agreement). See also the [agreement](TERMS.md).

_Last updated 29 November 2026._

## The short version

Your lists stay on your phone. Plenty To Do has no account, no ads, no tracking and no analytics, and nothing is ever sent to the developer.

Your lists only go where you send them: your own Home Assistant, phones you pair with on your Wi-Fi, and backup places you set up.

## What the app keeps, and where

Your lists, to-dos, reminders, repeats and settings are saved in the app's private storage on this phone.

Automatic backups (on unless you turn them off) are saved in Documents/Plenty To Do on this phone, once a day when your lists change, keeping the newest few. They stay if you uninstall the app; delete them in your files app whenever you like.

If you pick a backup folder (for example in Google Drive, OneDrive, Dropbox or Nextcloud), backups are also saved there. That service then holds a copy under its own privacy policy.

Nothing of the app's is included in Android's own cloud backup or in a phone-to-phone transfer.

## Home Assistant (optional)

The app talks only to the Home Assistant addresses you type, with the long-lived access token you paste.

The token is sealed with a key in Android's key store on this phone. It's never in backups or exports, and never sent to another phone.

Plain http is only used for addresses on your home network or on Tailscale. Anything else must be https, with its certificate checked.

What goes to and from Home Assistant: to-dos, whether they are ticked, due dates and notes. Reminders and repeats stay on this phone.

While the app is closed, it checks your Home Assistant about every 15 minutes for new items, to tell you about them.

## Nextcloud and WebDAV (optional)

Signing in with Nextcloud gives the app an app password of its own; it never sees your main password. A WebDAV password you type is used the same way.

Either is sealed in Android's key store and only sent to the server you set up. Unlinking asks Nextcloud to delete the app password.

Only backup files the app makes (named plenty-to-do-backup-…) are written or removed there.

## Sharing with another device (optional)

Lists you pick go directly from one phone to another over your own Wi-Fi. Nothing goes over the internet.

Messages are sealed with a key only the two phones have (made when one scans the other’s code), so no one else on the network can read or change them.

The other phone sees the name you entered (for example “Sam’s phone”).

## Permissions

Each is asked for the first time it’s needed, and you can say no:

- Notifications: reminders, “someone changed a list” and “a new list turned up”.

- Alarms and reminders (Android 12 and later): so reminders go off on time.

- Camera: only to scan another phone’s pairing code. Nothing is recorded or saved.

- Network: Home Assistant, Nextcloud and phones on your Wi-Fi.

- Storage (Android 8 and 9 only): backups into Documents.

## Children

The app collects nothing about anyone, children included.

## Changes and contact

If this policy changes, the new one comes with an app update and is on GitHub, with its date.

Questions: github.com/d-plenty/plenty-to-do/issues
