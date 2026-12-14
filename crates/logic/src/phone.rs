//! What To Do's logic asks of the phone. On Android the app's `android.rs` answers through Plenty Core's shell
//! (`plenty_shell::remind`, `notify`, `widget`, `background`); in tests, [`crate::fake`] answers and remembers what
//! was asked. Everything has a harmless default, so a fake only writes what a test looks at.

use std::path::PathBuf;

use plenty_shell::remind::Reminder;

/// One notification (the shell's `notify::Note`, which exists on Android only).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Note {
    /// The app's own number for it: showing the same number again replaces it.
    pub id: i32,
    /// The channel.
    pub channel: String,
    /// Its title.
    pub title: String,
    /// Its words.
    pub text: String,
    /// Up to three buttons: (id, words).
    pub actions: Vec<(String, String)>,
}

/// The phone, as To Do's logic sees it.
pub trait Phone {
    /// Now, in ms since 1970.
    fn now(&self) -> i64;
    /// The phone's time zone (an IANA name, "Australia/Brisbane").
    fn zone(&self) -> String;
    /// The app's own `files` folder (None: nothing is kept, as on a computer).
    fn files(&self) -> Option<PathBuf>;
    /// Sets every reminder at once, taking away any other (the shell's `remind::plan`).
    fn plan_reminders(&self, _reminders: &[Reminder]) -> Result<(), String> {
        Ok(())
    }
    /// Makes a notification channel (made again each start: Android keeps the person's choices).
    fn make_channel(&self, _id: &str, _name: &str, _loud: bool) {}
    /// Shows a notification.
    fn notify(&self, _note: &Note) {}
    /// Takes a notification away.
    fn cancel_note(&self, _id: i32) {}
    /// Whether To Do may show notifications at all.
    fn notifications_allowed(&self) -> bool {
        true
    }
    /// Whether Android lets reminders come on the minute ("Alarms and reminders").
    fn exact_allowed(&self) -> bool {
        true
    }
    /// Draws the home-screen widgets again.
    fn widgets_changed(&self) {}
    /// The icon's shortcuts (id, words, icon, place).
    fn set_shortcuts(&self, _list: &[(String, String, String, String)]) {}
    /// Runs To Do's background job `job` soon (a sync after a change), on a network when `network`.
    fn run_job(&self, _job: &str, _network: bool) {}
    /// Runs To Do's background job `job` once, in about `secs` seconds (the next sync with your other phones).
    fn run_later(&self, _job: &str, _secs: i64) {}
    /// Runs the job every so many minutes (Plenty Connect's background sync), or stops it with 0.
    fn every(&self, _job: &str, _minutes: i64) {}
    /// Whether the app is open on the screen now (list-change notifications wait until it isn't).
    fn app_open(&self) -> bool {
        false
    }
    /// A line in the phone's log: ids and counts only.
    fn log(&self, _line: &str) {}
}

/// The phone's time zone, as jiff knows it (UTC when the name isn't known).
pub fn tz(phone: &dyn Phone) -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::get(&phone.zone()).unwrap_or(jiff::tz::TimeZone::UTC)
}

/// The phone's local date and time now.
pub fn local_now(phone: &dyn Phone) -> jiff::civil::DateTime {
    jiff::Timestamp::from_millisecond(phone.now())
        .unwrap_or(jiff::Timestamp::UNIX_EPOCH)
        .to_zoned(tz(phone))
        .datetime()
}

/// Makes To Do's two channels with 0.20.4's ids (`due` loud, `changes` quiet), before anything is planned or shown.
pub fn make_channels(phone: &dyn Phone) {
    phone.make_channel(todo::remind::CHANNEL, &crate::w("td_channel"), true);
    phone.make_channel(
        todo::notify::CHANNEL,
        &crate::w("td_channel_changes"),
        false,
    );
}
