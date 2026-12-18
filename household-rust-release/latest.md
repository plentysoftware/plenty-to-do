# household-rust-release: failure

- commit: 2d4a155fca4c316437eeefc0d8168aa603fd2de3
- ref: rust
- run: https://github.com/plentysoftware/plenty-to-do/actions/runs/50377806835
- time: 2026-12-18T20:16:53Z

## Errors
```
error: could not compile `plenty-to-do` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android

--
FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:buildRust' (registered in build file 'app/build.gradle.kts').
> Process 'command 'bash'' finished with non-zero exit value 101

* Try:
> Run with --stacktrace option to get the stack trace.
```
## End of the log
```
   Compiling stringprep v0.1.5
   Compiling pdf-writer v0.16.0
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/plenty-to-do/slint/internal/backends/android-activity)
   Compiling ureq-proto v0.7.2
   Compiling scrypt v0.12.0
   Compiling skia-safe v0.157.0
   Compiling clru v0.6.3
   Compiling hashlink v0.10.0
   Compiling brotli-decompressor v5.0.3
   Compiling webpki-roots v1.0.12
   Compiling symphonia-bundle-flac v0.6.1
   Compiling symphonia-format-isomp4 v0.6.1
   Compiling symphonia-codec-aac v0.6.1
   Compiling accesskit_consumer v0.39.3
   Compiling symphonia-bundle-mp3 v0.6.1
   Compiling symphonia-codec-pcm v0.6.1
   Compiling aes v0.9.4
   Compiling ecb v0.2.1
   Compiling cbc v0.2.1
   Compiling md-5 v0.11.0
   Compiling glow v0.18.0
   Compiling fallible-iterator v0.3.0
   Compiling fallible-streaming-iterator v0.1.9
   Compiling weezl v0.2.1
   Compiling rangemap v1.9.0
   Compiling utf8-zero v0.8.1
   Compiling ureq v3.6.0
   Compiling lopdf v0.48.0
   Compiling rusqlite v0.37.0
   Compiling symphonia v0.6.1
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-to-do/plenty-to-do/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling age v0.13.0
   Compiling plenty-pdf v0.33.0 (/home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-pdf)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-to-do/slint/internal/backends/selector)
   Compiling plenty-protocol v0.33.0 (/home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-protocol)
   Compiling md-5 v0.10.6
   Compiling qrcode v0.15.0
   Compiling jiff-tzdb v0.1.10
   Compiling plenty-photo v0.33.0 (/home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-photo)
   Compiling jiff-core v0.1.8
   Compiling plenty-ui v0.33.0 (/home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-ui)
   Compiling jiff v0.2.46
   Compiling plenty-privacy v0.33.0 (/home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-privacy)
   Compiling plenty-audio v0.33.0 (/home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-audio)
   Compiling plenty-sync v0.33.0 (/home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-sync)
   Compiling plenty-store v0.33.0 (/home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-store)
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-to-do/slint/api/rs/build)
   Compiling plenty-backup v0.33.0 (/home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-backup)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling plenty-shell v0.33.0 (/home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-shell)
   Compiling plenty-to-do v0.22.0 (/home/runner/work/plenty-to-do/plenty-to-do/crates/app)
   Compiling todo v0.22.0 (/home/runner/work/plenty-to-do/plenty-to-do/crates/todo)
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-to-do/slint/api/rs/macros)
   Compiling slint v1.20.0 (/home/runner/work/plenty-to-do/slint/api/rs/slint)
   Compiling todo-logic v0.22.0 (/home/runner/work/plenty-to-do/plenty-to-do/crates/logic)
warning: plenty-to-do@0.22.0: The property 'rotation-angle' has been deprecated: Please use 'transform-rotation' instead
warning: plenty-to-do@0.22.0:     --> /home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-ui/ui/plenty.slint:6304:175
warning: plenty-to-do@0.22.0:      |
warning: plenty-to-do@0.22.0: 6304 | ...px; height: 16px; y: (parent.height - self.height) / 2; rotation-angle: 90deg; accessible-role: none; }
warning: plenty-to-do@0.22.0:      |                                                            ^^^^^^^^^^^^^^
warning: plenty-to-do@0.22.0:      |
warning: plenty-to-do@0.22.0: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-to-do@0.22.0:     --> /home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-ui/ui/plenty.slint:6377:13
warning: plenty-to-do@0.22.0:      |
warning: plenty-to-do@0.22.0: 6377 |             viewport-height: rows.preferred-height;
warning: plenty-to-do@0.22.0:      |             ^^^^^^^^^^^^^^^
error[E0599]: no method named `invoke_take_back_focus` found for reference `&slint_generatedTodoWindow::TodoWindow` in the current scope
   --> src/lib.rs:736:9
    |
736 |     win.invoke_take_back_focus();
    |         ^^^^^^^^^^^^^^^^^^^^^^
    |
help: there is a method `invoke_fo_backup` with a similar name
    |
736 -     win.invoke_take_back_focus();
736 +     win.invoke_fo_backup();
    |

For more information about this error, try `rustc --explain E0599`.
warning: plenty-to-do@0.22.0: The property 'rotation-angle' has been deprecated: Please use 'transform-rotation' instead
warning: plenty-to-do@0.22.0:     --> /home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-ui/ui/plenty.slint:6304:175
warning: plenty-to-do@0.22.0:      |
warning: plenty-to-do@0.22.0: 6304 | ...px; height: 16px; y: (parent.height - self.height) / 2; rotation-angle: 90deg; accessible-role: none; }
warning: plenty-to-do@0.22.0:      |                                                            ^^^^^^^^^^^^^^
warning: plenty-to-do@0.22.0:      |
warning: plenty-to-do@0.22.0: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-to-do@0.22.0:     --> /home/runner/work/plenty-to-do/plenty-to-do/plenty-core/crates/plenty-ui/ui/plenty.slint:6377:13
warning: plenty-to-do@0.22.0:      |
warning: plenty-to-do@0.22.0: 6377 |             viewport-height: rows.preferred-height;
warning: plenty-to-do@0.22.0:      |             ^^^^^^^^^^^^^^^
error: could not compile `plenty-to-do` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android

> Task :app:buildRust FAILED
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_2-1797624704929.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-to-do/plenty-to-do/android/build/reports/problems/problems-report.html

FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:buildRust' (registered in build file 'app/build.gradle.kts').
> Process 'command 'bash'' finished with non-zero exit value 101

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD FAILED in 4m 27s
1 actionable task: 1 executed
```
