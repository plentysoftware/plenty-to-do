# screens-tablet: cancelled

- commit: c5e8827d7af55c06ec6b8db4752e46a6f8544a8c
- ref: main
- run: https://github.com/plentysoftware/plenty-to-do/actions/runs/52193717180
- time: 2026-12-28T00:46:06Z

## Errors
```
```
## End of the log
```
> Task :app:generateDebugGlobalSynthetics
> Task :app:compileDebugKotlin NO-SOURCE
> Task :app:compileDebugJavaWithJavac
> Task :app:compressDebugJavaRes NO-SOURCE
> Task :shell:compressDebugJavaRes NO-SOURCE
> Task :app:mergeDebugJavaResource
> Task :app:desugarDebugFileDependencies
> Task :app:checkDebugDuplicateClasses
> Task :shell:writeDebugAarMetadata
> Task :shell:bundleLibRuntimeToDirDebug
> Task :app:mapDebugSourceSetPaths
> Task :app:checkDebugAarMetadata
> Task :app:compileDebugNavigationResources
> Task :app:createDebugCompatibleScreenManifests
> Task :app:extractDeepLinksDebug
> Task :shell:extractDeepLinksDebug

> Task :shell:processDebugManifest
/home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:108:9-109:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:108 to replace other declarations but no other declaration present

> Task :app:mergeDebugResources

> Task :app:processDebugMainManifest
/home/runner/work/plenty-to-do/plenty-to-do/android/app/src/main/AndroidManifest.xml:16:37-70 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.

> Task :app:mergeLibDexDebug
> Task :app:processDebugManifest
> Task :shell:mapDebugSourceSetPaths
> Task :app:processDebugManifestForPackage
> Task :shell:compileDebugLibraryResources
> Task :app:mergeDebugJniLibFolders
> Task :shell:mergeDebugJniLibFolders
> Task :shell:mergeDebugNativeLibs NO-SOURCE
> Task :shell:copyDebugJniLibsProjectOnly
> Task :app:validateSigningDebug
> Task :app:writeDebugAppMetadata
> Task :app:writeDebugSigningConfigVersions
> Task :app:mergeDebugNativeLibs
> Task :shell:checkDebugAarMetadata
> Task :shell:stripDebugDebugSymbols NO-SOURCE
> Task :shell:copyDebugJniLibsProjectAndLocalJars

> Task :app:stripDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libplenty_to_do.so. Run with --info option to learn more.

> Task :app:processDebugResources
> Task :app:mergeExtDexDebug
> Task :shell:extractDebugAnnotations
> Task :app:dexBuilderDebug
> Task :shell:extractDeepLinksForAarDebug
> Task :shell:mergeDebugGeneratedProguardFiles
> Task :app:mergeProjectDexDebug
> Task :shell:mergeDebugConsumerProguardFiles
> Task :shell:prepareDebugArtProfile
> Task :shell:prepareLintJarForPublish
> Task :shell:mergeDebugJavaResource
> Task :shell:syncDebugLibJars
> Task :shell:bundleDebugAar
> Task :shell:assembleDebug

> Task :app:packageDebug
There are no .so files available to package in the APK for armeabi-v7a.
There are no .so files available to package in the APK for arm64-v8a.

> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1798417361425.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-to-do/plenty-to-do/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 55s
63 actionable tasks: 63 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
walk: tablet: Settings › Plenty Connect
walk: tablet: Settings › Plenty Connect › Join Plenty Connect
walk: tablet: Settings › Other ways to sync
walk: tablet: Settings › Other ways to sync › Sync with another device, Off
walk: tablet: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: tablet: Settings › Other ways to sync › Sync through a folder, Off
walk: tablet: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: tablet: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: tablet: Settings › Your data
walk: tablet: Settings › Your data › Choose what to export
walk: tablet: Settings › Your data › Choose what to import
walk: tablet: Settings › Your data › Transfer between devices
walk: tablet: Settings › Your data › Transfer between devices › Save to a folder
walk: tablet: Settings › Your data › Transfer between devices › Share
walk: tablet: Settings › Your data › Transfer between devices › Send to a device nearby
walk: tablet: Settings › Your data › Transfer between devices › From a file
walk: tablet: Settings › Your data › What's stored
walk: tablet: Settings › Backups
walk: tablet: Settings › Backups › Backup folder, Not chosen
walk: tablet: Settings › Backups › How often, Off
walk: tablet: Settings › Backups › Keep, The newest 7
walk: tablet: Settings › Backups › Password for backups
walk: tablet: Settings › Backups › Cancel
walk: tablet: Settings › Backups › Back up now, Never
walk: tablet: Settings › Backups › Restore from a backup
walk: tablet: Settings › Recycle bin
walk: tablet: Settings › Recycle bin › Use the recycle bin
walk: tablet: Settings › Recycle bin › Cancel
walk: tablet: Settings › Lists and look
walk: tablet: Settings › Lists and look › Look, Sticky notes
walk: tablet: Settings › Lists and look › Sort, Custom
walk: tablet: Settings › Lists and look › View, Grid
walk: tablet: Settings › Lists and look › New to-dos go, At the top
walk: tablet: Settings › Lists and look › Move ticked to-dos to the bottom
walk: tablet: Settings › Lists and look › Always show the Shopping tab. It shows by itself once there's a shopping list
walk: tablet: Settings › Lists and look › Always show the Shopping tab
walk: tablet: Settings › Home Assistant
walk: tablet: Settings › Home Assistant › Home Assistant, Needs Plenty Connect
```
