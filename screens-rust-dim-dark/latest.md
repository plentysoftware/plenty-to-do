# screens-rust-dim-dark: success

- commit: b50b9eecf35e685dc52431dafd9675ea24d1d4c8
- ref: rust
- run: https://github.com/plentysoftware/plenty-to-do/actions/runs/49854187636
- time: 2026-12-16T17:19:35Z

## Errors
```
```
## End of the log
```
   Compiling plenty-sync v0.13.0 (/home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-sync)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling rusqlite v0.37.0
   Compiling slint-build v1.20.0 (/home/runner/work/_temp/slint/api/rs/build)
   Compiling plenty-to-do v0.21.0 (/home/runner/work/plenty-to-do/plenty-to-do/crates/app)
   Compiling plenty-store v0.13.0 (/home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-store)
   Compiling plenty-shell v0.13.0 (/home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-shell)
   Compiling todo v0.21.0 (/home/runner/work/plenty-to-do/plenty-to-do/crates/todo)
   Compiling plenty-backup v0.13.0 (/home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-backup)
   Compiling slint-macros v1.20.0 (/home/runner/work/_temp/slint/api/rs/macros)
   Compiling slint v1.20.0 (/home/runner/work/_temp/slint/api/rs/slint)
   Compiling todo-logic v0.21.0 (/home/runner/work/plenty-to-do/plenty-to-do/crates/logic)
    Finished `release` profile [optimized] target(s) in 3m 53s
     Copying libraries to /home/runner/work/plenty-to-do/plenty-to-do/crates/app/jniLibs

> Task :app:preBuild
> Task :app:preDebugBuild
> Task :app:mergeDebugNativeDebugMetadata NO-SOURCE
> Task :app:generateDebugResources
> Task :app:packageDebugResources
> Task :shell:preBuild UP-TO-DATE
> Task :shell:preDebugBuild UP-TO-DATE
> Task :shell:processDebugNavigationResources
> Task :app:processDebugNavigationResources
> Task :shell:generateDebugResources
> Task :shell:packageDebugResources
> Task :shell:parseDebugLocalResources
> Task :app:javaPreCompileDebug
> Task :shell:javaPreCompileDebug
> Task :app:generateDebugAssets UP-TO-DATE
> Task :shell:generateDebugAssets UP-TO-DATE
> Task :app:parseDebugLocalResources
> Task :shell:mergeDebugAssets
> Task :shell:generateDebugRFile
> Task :app:generateDebugRFile
> Task :app:mergeDebugAssets
> Task :shell:compileDebugKotlin NO-SOURCE

> Task :shell:compileDebugJavaWithJavac
Note: Some input files use or override a deprecated API.
Note: Recompile with -Xlint:deprecation for details.

> Task :app:compressDebugAssets
> Task :shell:bundleLibCompileToJarDebug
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
> Task :app:mergeLibDexDebug
> Task :shell:mapDebugSourceSetPaths
> Task :shell:compileDebugLibraryResources
> Task :app:mergeDebugResources

> Task :shell:processDebugManifest
/home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:79:9-80:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:79 to replace other declarations but no other declaration present

> Task :app:mergeDebugJniLibFolders

> Task :app:processDebugMainManifest
/home/runner/work/plenty-to-do/plenty-to-do/android/app/src/main/AndroidManifest.xml:16:37-70 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.

> Task :app:processDebugManifest
> Task :shell:mergeDebugJniLibFolders
> Task :app:processDebugManifestForPackage
> Task :shell:mergeDebugNativeLibs NO-SOURCE
> Task :shell:copyDebugJniLibsProjectOnly
> Task :app:processDebugResources
> Task :app:mergeExtDexDebug
> Task :app:validateSigningDebug
> Task :app:dexBuilderDebug
> Task :app:mergeProjectDexDebug
> Task :app:writeDebugAppMetadata
> Task :app:writeDebugSigningConfigVersions
> Task :app:mergeDebugNativeLibs

> Task :app:stripDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libplenty_to_do.so. Run with --info option to learn more.

> Task :app:packageDebug
> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
> Task :app:checkDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run-1797440679153.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-to-do/plenty-to-do/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 5m 40s
53 actionable tasks: 53 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
Screen: dim-dark, 1080x2400, text 1x

## dark (not true black)

- dark (not true black): main screen: opened Planner. Plain cards with a progress bar, on plum and lavender
- Settings > Start fresh: opened a new screen

## The icon on the home screen

13 problems
```
