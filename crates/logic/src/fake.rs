//! A phone for tests: a fixed clock in Brisbane, and a record of what was asked.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;

use crate::phone::Note;
use plenty_shell::remind::Reminder;

use crate::phone::Phone;

/// Monday 7 December 2026, 8:00 am in Brisbane (UTC+10), in ms.
pub const MONDAY_8AM: i64 = 1_796_594_400_000;

/// The fake phone.
pub struct Fake {
    /// Now.
    pub now: Cell<i64>,
    /// The files folder, if any.
    pub files: Option<PathBuf>,
    /// The last reminders planned.
    pub reminders: RefCell<Vec<Reminder>>,
    /// Channels made.
    pub channels: RefCell<Vec<String>>,
    /// Notifications shown.
    pub notes: RefCell<Vec<Note>>,
    /// Notifications taken away.
    pub cancelled: RefCell<Vec<i32>>,
    /// Jobs asked for.
    pub jobs: RefCell<Vec<String>>,
    /// Times the widgets were drawn again.
    pub widgets: Cell<u32>,
    /// The app is on screen.
    pub open: Cell<bool>,
}

impl Default for Fake {
    fn default() -> Self {
        Fake::new()
    }
}

impl Fake {
    /// A phone at [`MONDAY_8AM`].
    pub fn new() -> Fake {
        Fake {
            now: Cell::new(MONDAY_8AM),
            files: None,
            reminders: RefCell::new(Vec::new()),
            channels: RefCell::new(Vec::new()),
            notes: RefCell::new(Vec::new()),
            cancelled: RefCell::new(Vec::new()),
            jobs: RefCell::new(Vec::new()),
            widgets: Cell::new(0),
            open: Cell::new(false),
        }
    }
}

impl Phone for Fake {
    fn now(&self) -> i64 {
        self.now.get()
    }
    fn zone(&self) -> String {
        "Australia/Brisbane".into()
    }
    fn files(&self) -> Option<PathBuf> {
        self.files.clone()
    }
    fn plan_reminders(&self, r: &[Reminder]) -> Result<(), String> {
        *self.reminders.borrow_mut() = r.to_vec();
        Ok(())
    }
    fn make_channel(&self, id: &str, _name: &str, _loud: bool) {
        self.channels.borrow_mut().push(id.into());
    }
    fn notify(&self, note: &Note) {
        self.notes.borrow_mut().push(note.clone());
    }
    fn cancel_note(&self, id: i32) {
        self.cancelled.borrow_mut().push(id);
    }
    fn widgets_changed(&self) {
        self.widgets.set(self.widgets.get() + 1);
    }
    fn run_job(&self, job: &str, _network: bool) {
        self.jobs.borrow_mut().push(job.into());
    }
    fn app_open(&self) -> bool {
        self.open.get()
    }
}
