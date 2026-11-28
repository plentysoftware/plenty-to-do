# Building Plenty To Do

This builds the Android APK from the terminal. You don't need Android Studio.

If you already build [Restock](https://github.com/d-plenty/Restock) on this computer, skip straight to [Build the APK](#build-the-apk): Plenty To Do uses the same Node.js, Java 21 and Android tools.

Otherwise, follow steps 1–4 of [Restock's BUILD.md](https://github.com/d-plenty/Restock/blob/main/BUILD.md) once (Node.js 22+, Java 21 in `~/Android/jdk`, Google's Android command-line tools in `~/Android/Sdk`, and the platform pieces). It takes about 20 minutes.

## Build the APK

```bash
git clone https://github.com/d-plenty/plenty-to-do.git
cd plenty-to-do
npm ci
npm run android:apk
```

The APK is `android/app/build/outputs/apk/release/app-release.apk`. Copy it to your phone and open it.

The first build downloads Gradle and the Android libraries, so it takes a few minutes; after that it's about a minute.

## A debug build

```bash
npm run android:apk-debug
```

It installs as a separate app (`family.plenty.todo.debug`, called Plenty To Do), so it never replaces the real one. The APK is in `android/app/build/outputs/apk/debug/`.

## Testing your changes

```bash
npm run typecheck
npm run lint
npm test
npm run dev
```

`npm run dev` opens the app in a browser (Wi-Fi sharing and notifications only work on a phone).

## Signing

Without a key of its own, a release build is signed with this computer's debug key: fine for your own phone, but an APK built on another computer won't install over it. To sign with a key that stays the same, put a `signing.properties` in `~/.plenty-to-do/`:

```
storeFile=/home/you/.plenty-to-do/plenty-to-do.jks
storePassword=…
keyAlias=plenty-to-do
keyPassword=…
```

Make the key once with:

```bash
mkdir -p ~/.plenty-to-do
keytool -genkeypair -v -keystore ~/.plenty-to-do/plenty-to-do.jks -alias plenty-to-do -keyalg RSA -keysize 4096 -validity 36500
```

Keep the `.jks` file and its password safe and private: every future update has to be signed with it.

## The app icons

The 32 launcher icons (note colour × bar colour) and the notification icon are made by `npm run icons`, which also writes their entries into `AndroidManifest.xml`. Run it after changing `tools/make-icons.mjs`.

## How it's put together

- `src/lib/`: the data (`store.ts`, saved by `persist.ts`), Home Assistant (`haSync.ts` for a round, `ha.ts` for the calls and timing), sharing between phones (`lan.ts`, `merge.ts`, `seal.ts`), reminders, backups and colours.
- `src/ui/`: the screens.
- `android/app/src/main/java/family/plenty/todo/`: Android's side: Home Assistant requests and the sealed token (`HomeAssistant.java`, `Keys.java`), the background check (`HaCheckWorker.java`), the Wi-Fi bridge (`LanBridge.java`), the icon switcher (`AppIcons.java`), and the plugin that joins them to the app (`PlentyNativePlugin.java`).
