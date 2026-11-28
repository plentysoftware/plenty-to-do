# Releasing

Every release goes out the same way, with an APK on GitHub, the F-Droid repo and Obtainium.

1. Bump `version` in `package.json` and `versionCode` / `versionName` in `android/app/build.gradle`.
2. Add `fastlane/metadata/android/en-US/changelogs/<versionCode>.txt` (a few lines) and the release to `CHANGELOG.md`.
3. Build: `npm ci && npm run android:apk`.
4. Publish: `gh release create v<version> plenty-to-do.apk --title "Plenty To Do <version>" --notes-file …` (always `--latest`, never with `--prerelease`).

The release starts `.github/workflows/fdroid-repo.yml`, which rebuilds the F-Droid repo at
https://d-plenty.github.io/plenty-to-do/ from the newest five releases. Obtainium reads the
GitHub releases directly, so it needs nothing.

The F-Droid repo needs two repository secrets, set once: `FDROID_KEYSTORE` (the repo's PKCS12
keystore, base64) and `FDROID_KEYSTORE_PASS`, with the key's alias `plentytodorepo`. GitHub Pages
must be set to deploy from GitHub Actions.
