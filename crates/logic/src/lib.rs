//! Plenty To Do's app logic, with no screens: what the Slint app (`crates/app`) and the shell's hooks (reminders,
//! notification buttons, widgets, the today door, background jobs) all use.
//!
//! - [`phone::Phone`]: everything the logic asks of the phone (the shell on Android, a fake in tests).
//! - [`keep`]: what's kept (0.20.4's `todo.json` as it is, and `todo-app.json` for the rest), and the takeover of
//!   0.20.4's settings, bin and Plenty Connect state.
//! - [`act`]: every change people make (tick, add, move, pin, archive, delete with Undo...), each followed by saving,
//!   reminders planned again, the widgets drawn again and a sync soon.
//! - [`remind`]: reminders planned through `plenty_shell::remind`, Mark done, and the shell's reminder events.
//! - [`connect`]: one round with Plenty Connect (hello, Home Assistant, lists, to-dos, everyone else's changes) and
//!   the quiet notifications after it.
//! - [`data`]: Your data (export and import in every format, Export everything), Backups and Restore.
//! - [`devices`]: Sync with another device and through a folder (plenty-sync's phone store for To Do's records).
//! - [`pages`]: To Do's own Settings pages and what the shared ones need.
//! - [`widgets`]: the Today and list widgets, the tile's and shortcuts' places.
//! - [`door`]: the today table Plenty Clock reads.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod act;
pub mod connect;
pub mod data;
pub mod devices;
pub mod door;
pub mod keep;
pub mod pages;
pub mod phone;
pub mod remind;
pub mod widgets;

#[cfg(test)]
pub mod fake;

/// A word: To Do's own (the engine's words), else Plenty Core's.
pub fn w(key: &str) -> String {
    if todo::words::has(key) {
        todo::words::w(key)
    } else {
        plenty_ui::words::word(key).to_string()
    }
}

/// A word with its blanks filled (`%s`, `%1$s`, `%d`).
pub fn fill(key: &str, args: &[&str]) -> String {
    todo::words::fill_text(&w(key), args)
}

/// A counted word (`key#one` or `key#other`).
pub fn count(key: &str, n: i64) -> String {
    todo::words::count(key, n)
}

/// The app's own colours: the Sticky notes look (0.20.4's `plenty_default_bar` and `plenty_default_accent`).
pub const BAR: u32 = 0x2A2823;
/// The app's accent.
pub const ACCENT: u32 = 0xF5C842;
/// The app's name in the collection, the Keystore key and backups (`todo`).
pub const APP: &str = "todo";
/// The app's ID.
pub const APP_ID: &str = "org.plentysoftware.todo";
/// The version.
pub const VERSION: &str = "0.22.0";
