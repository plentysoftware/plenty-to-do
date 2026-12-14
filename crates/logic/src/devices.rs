//! Sync with another device and Sync through a folder: plenty-sync carries To Do's `todo` records (a list by its
//! `key`, a to-do by its id, 0.20.4's shapes from the engine's `phone` module); this is To Do's side of it. Lists
//! kept on this phone only never go; deletes go to the bin; What this app sends filters both ways.

use std::sync::{Arc, Mutex, MutexGuard};

use plenty_sync::phone::core::{Core, Records, Store as PhoneStore};
use plenty_sync::phone::folder::{self, Folder, Locking, Memory};
use plenty_sync::phone::ledger::Ledger;
use serde_json::{json, Map, Value};

use crate::keep::{write_whole, Todo};

/// The ledger's file (this app's own, in `files`).
pub const LEDGER_FILE: &str = "todo-devices.json";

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

fn read_json(path: &std::path::Path) -> Value {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(Value::Null)
}

/// This phone's ledger and the folder's memory, as kept.
pub fn load(files: Option<&std::path::Path>, me: &str) -> (Ledger, Memory) {
    let v = files
        .map(|f| read_json(&f.join(LEDGER_FILE)))
        .unwrap_or(Value::Null);
    let ledger = v
        .get("ledger")
        .and_then(Ledger::from_json)
        .filter(|l| l.me == me)
        .unwrap_or_else(|| Ledger::new(me));
    let mut memory = Memory::default();
    if let Some(seen) = v.get("seen").and_then(Value::as_object) {
        memory.seen = seen
            .iter()
            .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
            .collect();
    }
    memory.written = v.get("written").and_then(Value::as_i64);
    (ledger, memory)
}

/// Keeps the ledger and the folder's memory.
pub fn save(files: Option<&std::path::Path>, ledger: &Ledger, memory: &Memory) {
    if let Some(f) = files {
        let v = json!({"ledger": ledger.to_json(), "seen": memory.seen, "written": memory.written});
        write_whole(&f.join(LEDGER_FILE), v.to_string().as_bytes());
    }
}

/// One round with the sync folder (not locked: the folder's own place keeps it; a locked folder is plenty-sync's).
/// Returns how many things changed here, or the problem in words.
pub fn folder_round(
    kept: &Arc<Mutex<Todo>>,
    dir: &dyn Folder,
    me: &str,
    name: &str,
    connect_keeps: bool,
    now: i64,
) -> Result<usize, String> {
    let files = kept
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .files()
        .map(std::path::Path::to_path_buf);
    let (ledger, mut memory) = load(files.as_deref(), me);
    let store = TodoRecords {
        kept: kept.clone(),
        connect_keeps,
        now,
    };
    let mut core = Core::new(
        ledger,
        vec![todo::sync::COLLECTION.into()],
        vec!["listId"],
        &store,
        None,
    );
    if !core.scan(now) {
        return Err(crate::w("plenty_sync_problem"));
    }
    let key_for = |_: &[u8], _: u32| None;
    let locking = Locking {
        own: None,
        key_for: &key_for,
    };
    let r = folder::round(&mut core, crate::APP, name, dir, &locking, &mut memory, now);
    save(files.as_deref(), &core.ledger, &memory);
    match r.problem.or(core.problem.clone()) {
        Some(p) => Err(p),
        None => Ok(core.changed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::MONDAY_8AM;
    use plenty_sync::phone::folder::DirFolder;

    #[test]
    fn two_phones_meet_in_a_folder() {
        let shared = tempfile::tempdir().unwrap();
        let a_files = tempfile::tempdir().unwrap();
        let b_files = tempfile::tempdir().unwrap();
        let mut a = Todo::open(Some(a_files.path()), MONDAY_8AM);
        a.store.add_item("To do", "Bins", true, MONDAY_8AM);
        let a = Arc::new(Mutex::new(a));
        let b = Arc::new(Mutex::new(Todo::open(Some(b_files.path()), MONDAY_8AM)));
        let dir = DirFolder(shared.path().to_path_buf());
        folder_round(&a, &dir, "phone-aaaa", "Phone A", false, MONDAY_8AM).unwrap();
        folder_round(&b, &dir, "phone-bbbb", "Phone B", false, MONDAY_8AM + 1000).unwrap();
        let bt = b.lock().unwrap();
        assert!(bt.store.items(None).iter().any(|i| i.title == "Bins"));
        // both phones' "To do" are one list
        assert_eq!(
            bt.store
                .lists()
                .iter()
                .filter(|l| l.name == "To do")
                .count(),
            1
        );
    }
}
