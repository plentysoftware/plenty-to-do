# Privacy policy and agreement

Plenty To Do is free, open-source software by D Plenty, licensed under the GPL-3.0.

## The short version

- **Your lists stay on your phone.** No account, no ads, no tracking, no analytics. Nothing is ever sent to the developer.
- **You choose where they go.** Only to your own Home Assistant, and to phones you pair with on your own Wi-Fi.
- **Provided as is.** There's no warranty. Keep a backup of anything important.

## What's kept, and where

- Your lists, to-dos, reminders and settings are saved in the app's private storage on your phone.
- If automatic backups are on (they are by default), a copy is saved each day your lists change in **Documents/Plenty To Do** on your phone, keeping the newest few. These stay if you uninstall the app. Delete them in your files app whenever you like.
- Nothing of the app's is included in Android's own cloud backup or phone-to-phone transfer.

## Home Assistant (optional)

- The app talks only to the Home Assistant addresses you type, using the long-lived access token you paste.
- The token is sealed with a key kept in Android's key store on your phone. It's never in backups, exports, or anything sent to another phone.
- Plain http is only used for addresses on your home network or on Tailscale; anything else must be https, with its certificate checked.
- To-dos, ticks, due dates and notes go to and from Home Assistant. Reminders and repeats don't.

## Sharing with another device (optional)

- Lists you choose go directly from one phone to another over your local Wi-Fi. Nothing goes over the internet.
- Messages are sealed with a key the two phones share (made when one scans the other's QR code), so nobody else on the network can read or change them.
- The other phone sees the name you entered (for example "Emily's phone").

## Permissions

Each is asked the first time it's needed:

- **Notifications**: reminders, and "someone added to a list".
- **Alarms and reminders** (Android 12+): so reminders go off on time.
- **Camera**: only to scan another phone's pairing code. Nothing is recorded or saved.
- **Network**: Home Assistant and phones on your Wi-Fi.
- **Storage** (Android 9 and 10 only): backups into Documents.

## Agreement

By using Plenty To Do you agree that it's provided as is, without warranty of any kind, and that the developer isn't liable for any loss (missed reminders included). See the [GPL-3.0](LICENSE) for the full terms.

## Contact

Questions or problems: [github.com/d-plenty/plenty-to-do/issues](https://github.com/d-plenty/plenty-to-do/issues).
