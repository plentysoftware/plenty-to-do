//! Sync with another device and Sync through a folder: plenty-sync carries To Do's `todo` records (a list by its
//! `key`, a to-do by its id, 0.20.4's shapes from the engine's `phone` module); this is To Do's side of it. Lists
//! kept on this phone only never go; deletes go to the bin; What this app sends filters both ways.

use std::sync::{Arc, Mutex, MutexGuard};

use plenty_sync::phone::core::{Records, Store as PhoneStore};
use plenty_sync::phone::folder::Folder;
use plenty_sync::phone::keep::Keep;
use plenty_sync::phone::runner::{self, App, Nearby, Ran};
use serde_json::{Map, Value};

use crate::keep::Todo;

/// To Do's records for plenty-sync.
pub struct TodoRecords {
    /// What's kept.
    pub kept: Arc<Mutex<Todo>>,
    /// Plenty Connect already keeps your lists in step on this phone (joined): those aren't sent this way too.
    pub connect_keeps: bool,
    /// Now (ms).
    pub now: i64,
}

impl TodoRecords {
    fn t(&self) -> MutexGuard<'_, Todo> {
        self.kept.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl PhoneStore for TodoRecords {
    fn records(&self, collection: &str) -> Result<Records, String> {
        if collection != todo::sync::COLLECTION {
            return Ok(Vec::new());
        }
        let t = self.t();
        Ok(todo::phone::records(
            &t.store,
            self.connect_keeps,
            &t.own.sends,
        ))
    }

    fn include(&self, _c: &str, _local: &str, data: &Map<String, Value>) -> bool {
        let t = self.t();
        todo::phone::include(&t.store, data, self.connect_keeps, &t.own.sends)
    }

    // the same id on every phone: a list's key, a to-do's id (0.20.4's)
    fn shared_id_of(&self, _c: &str, local: &str, _data: &Map<String, Value>) -> Option<String> {
        Some(local.to_string())
    }

    fn changed_of(&self, _c: &str, data: &Map<String, Value>) -> Option<i64> {
        data.get("updated").and_then(Value::as_i64)
    }

    fn write(
        &self,
        _c: &str,
        local: Option<&str>,
        data: &Map<String, Value>,
    ) -> Result<Option<String>, String> {
        let mut t = self.t();
        if !t.own.sends.allows_data(data) {
            return Ok(None);
        }
        Ok(todo::phone::write(&mut t.store, local, data, self.now))
    }

    fn delete(&self, _c: &str, local: &str) -> Result<(), String> {
        let mut t = self.t();
        if let Some(e) = todo::phone::delete(&mut t.store, local, self.now) {
            let now = self.now;
            t.to_bin(e, now);
        }
        Ok(())
    }
}

/// The app's key, as other phones know it (0.20.4's).
pub const APP: &str = crate::APP;
/// The background job that syncs with your other phones and the folder, at the next whole interval on the clock (so
/// paired phones meet).
pub const OTHER_JOB: &str = "other_sync";

/// To Do's side of one sync with your other phones and the folder (Plenty Core's runner), for a background job or
/// Sync now, away from the screen. Afterwards, if anything changed here: saved, reminders planned again, the
/// widgets, and Plenty Connect told (0.20.4's `TodoPhoneSync.synced`).
#[allow(clippy::too_many_arguments)]
pub fn run<'f>(
    phone: &dyn crate::phone::Phone,
    kept: &Arc<Mutex<Todo>>,
    keep: &Keep,
    nearby: &dyn Nearby,
    open_folder: &dyn Fn(&str) -> Option<Box<dyn Folder + 'f>>,
    backup_password: &dyn Fn() -> Option<String>,
    name: &str,
    joined: bool,
    listen_ms: i64,
    manual: bool,
) -> Ran {
    let now = phone.now();
    let store = TodoRecords {
        kept: kept.clone(),
        connect_keeps: joined,
        now,
    };
    let app = App {
        app: APP,
        name,
        collections: vec![todo::sync::COLLECTION.to_string()],
        store: &store,
        phone: true,
        folder: true,
        files: false,
    };
    let clock = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(now)
    };
    let ran = runner::run(
        keep,
        &app,
        nearby,
        open_folder,
        backup_password,
        listen_ms,
        manual,
        &clock,
    );
    if ran.changed > 0 {
        let mut t = kept.lock().unwrap_or_else(|e| e.into_inner());
        t.save();
        crate::remind::replan(phone, &t);
        drop(t);
        phone.widgets_changed();
        if joined {
            phone.run_job(crate::act::SYNC_JOB, true);
        }
    }
    phone.log(&format!(
        "other sync: {} changed{}",
        ran.changed,
        if ran.problem.is_some() {
            ", a problem"
        } else {
            ""
        }
    ));
    ran
}

/// The next background sync with your other phones and the folder, at the next whole interval on the clock, if
/// anything is set up.
pub fn schedule(phone: &dyn crate::phone::Phone, keep: &Keep, minutes: i64) {
    if keep.is_set_up(phone.now()) {
        let ms = runner::delay_to_slot(phone.now(), minutes.max(15));
        phone.run_later(OTHER_JOB, ms / 1000);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::fake::{Fake, MONDAY_8AM};
    use plenty_sync::phone::folder::DirFolder;
    use std::net::{Ipv4Addr, SocketAddr};

    struct Sealer;
    impl plenty_sync::phone::keep::Sealer for Sealer {
        fn seal(&self, plain: &[u8]) -> Result<Vec<u8>, String> {
            let mut out = vec![7u8; 12];
            out.extend(plain.iter().map(|b| b ^ 0x5a));
            out.extend([0u8; 16]);
            Ok(out)
        }
        fn open(&self, sealed: &[u8]) -> Option<Vec<u8>> {
            let body = sealed.get(12..sealed.len().checked_sub(16)?)?;
            Some(body.iter().map(|b| b ^ 0x5a).collect())
        }
    }

    struct NoWifi;
    impl Nearby for NoWifi {
        fn local_address(&self) -> Option<Ipv4Addr> {
            None
        }
        fn advertise(&self, _names: &[String], _port: u16) -> Box<dyn Send> {
            Box::new(())
        }
        fn look(&self, _names: &[String], _wait_ms: i64) -> Vec<(String, SocketAddr)> {
            Vec::new()
        }
    }

    fn round(phone: &Fake, k: &Arc<Mutex<Todo>>, keep: &Keep, shared: &std::path::Path) -> Ran {
        let dir = shared.to_path_buf();
        let open =
            move |_: &str| -> Option<Box<dyn Folder>> { Some(Box::new(DirFolder(dir.clone()))) };
        run(
            phone,
            k,
            keep,
            &NoWifi,
            &open,
            &|| Some("both phones".into()),
            "Phone",
            false,
            0,
            true,
        )
    }

    #[test]
    fn two_phones_meet_in_a_folder_with_the_switches_honoured() {
        let shared = tempfile::tempdir().unwrap();
        let a_files = tempfile::tempdir().unwrap();
        let b_files = tempfile::tempdir().unwrap();
        let a_keep = Keep::new(a_files.path().join("plenty_sync"), Box::new(Sealer));
        let b_keep = Keep::new(b_files.path().join("plenty_sync"), Box::new(Sealer));
        let addr = shared.path().to_string_lossy().to_string();
        a_keep.set_folder(Some(&addr), Some("Sync"));
        b_keep.set_folder(Some(&addr), Some("Sync"));
        let mut a = Todo::open(Some(a_files.path()), MONDAY_8AM);
        a.store.add_item("To do", "Bins", true, MONDAY_8AM);
        let mut g = todo::record::TodoList::new("Groceries");
        g.kind = todo::record::KIND_SHOPPING.into();
        a.store.add_list(g);
        a.store.add_item("Groceries", "Milk", true, MONDAY_8AM);
        let a = Arc::new(Mutex::new(a));
        let mut b = Todo::open(Some(b_files.path()), MONDAY_8AM);
        // shopping lists are switched off on B: neither sent nor taken
        b.own.sends.shopping = false;
        let b = Arc::new(Mutex::new(b));
        let phone = Fake::new();
        let r = round(&phone, &a, &a_keep, shared.path());
        assert_eq!(r.problem, None);
        phone.now.set(MONDAY_8AM + 1000);
        let r = round(&phone, &b, &b_keep, shared.path());
        assert_eq!(r.problem, None);
        assert!(r.changed > 0);
        let bt = b.lock().unwrap();
        assert!(bt.store.items(None).iter().any(|i| i.title == "Bins"));
        assert!(!bt.store.items(None).iter().any(|i| i.title == "Milk"));
        // both phones' "To do" are one list
        assert_eq!(
            bt.store
                .lists()
                .iter()
                .filter(|l| l.name == "To do")
                .count(),
            1
        );
        // the reminders were planned again after the change
        assert!(phone.widgets.get() > 0);
    }

    /// A second phone on this computer, for checking the folder sync against a real phone: the folder copied from
    /// the phone (`TODO_FOLDER`), this pretend phone's own files (`TODO_PEER`), the folder's own password
    /// (`TODO_FOLDER_PW`). Run with `--ignored --nocapture`; it prints what it has after the round.
    #[test]
    #[ignore]
    fn a_pretend_phone_on_this_computer() {
        let (Ok(folder), Ok(peer), Ok(pw)) = (
            std::env::var("TODO_FOLDER"),
            std::env::var("TODO_PEER"),
            std::env::var("TODO_FOLDER_PW"),
        ) else {
            return;
        };
        let peer = std::path::PathBuf::from(peer);
        std::fs::create_dir_all(&peer).unwrap();
        let keep = Keep::new(peer.join("plenty_sync"), Box::new(Sealer));
        keep.set_folder(Some(&folder), Some("TodoSyncTest"));
        keep.set_lock(plenty_sync::phone::keep::Lock::Own);
        keep.set_folder_password(Some(&pw)).unwrap();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        let mut t = Todo::open(Some(&peer), now);
        if !t
            .store
            .items(None)
            .iter()
            .any(|i| i.title == "From the computer")
        {
            t.store.add_item("To do", "From the computer", true, now);
            t.save();
        }
        let k = Arc::new(Mutex::new(t));
        let phone = Fake::new();
        phone.now.set(now);
        let dir = std::path::PathBuf::from(&folder);
        let open =
            move |_: &str| -> Option<Box<dyn Folder>> { Some(Box::new(DirFolder(dir.clone()))) };
        let r = run(
            &phone,
            &k,
            &keep,
            &NoWifi,
            &open,
            &|| None,
            "Computer",
            false,
            0,
            true,
        );
        println!("ran: {r:?}");
        for i in k.lock().unwrap().store.items(None) {
            println!("to-do: {} | {} | done {}", i.list, i.title, i.done);
        }
    }
}
