//! What To Do keeps, in the app's own `files` folder:
//!
//! - `todo.json`: every list and to-do, exactly as 0.20.4 kept them (the same file, so nothing moves on the
//!   update). Written through a new file then put in place; a file that can't be read is kept aside as
//!   `todo.json.unreadable-<time>` and To Do starts again (the engine's rule, §8).
//! - `todo-app.json`: everything else: the shared settings (0.20.4's `Prefs` keys), To Do's own settings (its
//!   `plenty_todo` and `plenty_todo_backup` keys), App lock, the recycle bin and this phone's own state.
//!
//! On the first start after the update from 0.20.4 there's no `todo-app.json`: 0.20.4's settings files, bin and
//! Plenty Connect state are read once (`plenty_store::takeover`) and left where they are.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use plenty_store::takeover::{self, BinEntry, Pref};
use plenty_ui::lock::Lock;
use plenty_ui::shared::Shared;
use serde_json::{json, Map, Value};
use todo::settings::Settings;
use todo::store::Store;
use todo::sync::{Hello, Sends};

/// The file for everything but the lists.
pub const APP_FILE: &str = "todo-app.json";

/// 0.20.4's settings files the takeover reads.
pub const OLD_FILES: [&str; 6] = [
    takeover::MAIN_PREFS,
    todo::settings::FILE,
    todo::settings::BACKUP_FILE,
    "plenty_todo_sync",
    "plenty_connect_app",
    "plenty_connect",
];

/// This phone's own state: never exported, never sent.
#[derive(Debug, Clone, PartialEq)]
pub struct Own {
    /// Each list widget's list (widget id to the list's `key`, else its name).
    pub widgets: BTreeMap<i32, String>,
    /// What the last `hello` said: admin, Home Assistant and its lists.
    pub hello: Hello,
    /// Your own lists' pins and Archived have gone to the server once (0.9.0).
    pub flags_sent: bool,
    /// When the last sync finished (ms), or 0.
    pub last_sync: i64,
    /// The last sync's problem, in plain words.
    pub last_problem: Option<String>,
    /// How often to sync in the background (minutes).
    pub sync_minutes: i64,
    /// What this app sends.
    pub sends: Sends,
    /// Backups: OFF, DAILY or WEEKLY (Plenty Core's page).
    pub backup_every: String,
    /// How many backups stay in the folder (the person's choice), else Plenty Core's 7 or 4.
    pub backup_keep: Option<usize>,
    /// The list to-dos were last added to.
    pub last_list: String,
    /// Sync through a folder: the picked folder's address.
    pub sync_folder: Option<String>,
    /// The folder's last sync (ms) and problem.
    pub folder_last: i64,
    /// The folder's last problem.
    pub folder_problem: Option<String>,
    /// The phones paired for Sync with another device: (id, name, last sync, problem).
    pub paired: Vec<(String, String, i64, Option<String>)>,
    /// The first delete in the app has explained the bin.
    pub bin_explained: bool,
    /// Your person id on Plenty Connect, as last heard.
    pub person: Option<String>,
}

impl Default for Own {
    fn default() -> Self {
        Own {
            widgets: BTreeMap::new(),
            hello: Hello::default(),
            flags_sent: false,
            last_sync: 0,
            last_problem: None,
            sync_minutes: 15,
            sends: Sends::default(),
            backup_every: "OFF".into(),
            backup_keep: None,
            last_list: String::new(),
            sync_folder: None,
            folder_last: 0,
            folder_problem: None,
            paired: Vec::new(),
            bin_explained: false,
            person: None,
        }
    }
}

/// Everything To Do keeps.
#[derive(Debug, Clone)]
pub struct Todo {
    /// Every list and to-do.
    pub store: Store,
    /// To Do's own settings (`plenty_todo`, `plenty_todo_backup`).
    pub settings: Settings,
    /// The shared settings (look, accessibility, region, screenshots, the bin).
    pub shared: Shared,
    /// App lock.
    pub lock: Lock,
    /// The recycle bin, newest first.
    pub bin: Vec<BinEntry>,
    /// This phone's own.
    pub own: Own,
    /// 0.20.4's Plenty Connect details (`plenty_connect`), for the client to take over once; then empty.
    pub old_connect: BTreeMap<String, Value>,
    /// The last write failed (the phone is full): changes are kept here until one works.
    pub full: bool,
    files: Option<PathBuf>,
}

impl Default for Todo {
    fn default() -> Self {
        Todo::fresh(None)
    }
}

fn obj(v: Option<&Value>) -> Map<String, Value> {
    v.and_then(Value::as_object).cloned().unwrap_or_default()
}

fn plain(prefs: &BTreeMap<String, Pref>) -> Map<String, Value> {
    prefs.iter().map(|(k, v)| (k.clone(), v.plain())).collect()
}

fn bin_json(b: &BinEntry) -> Value {
    json!({"id": b.id, "kind": b.kind, "title": b.title, "detail": b.detail, "at": b.at, "data": b.data})
}

/// Writes a file whole: a new file first, then put in place.
pub fn write_whole(path: &Path, bytes: &[u8]) -> bool {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes).is_ok() && std::fs::rename(&tmp, path).is_ok()
}

impl Todo {
    /// A new phone: the list "To do", every setting at its default.
    pub fn fresh(files: Option<PathBuf>) -> Todo {
        Todo {
            store: Store::fresh(),
            settings: Settings::new(),
            shared: Shared::default(),
            lock: Lock::from_prefs(&Map::new()),
            bin: Vec::new(),
            own: Own::default(),
            old_connect: BTreeMap::new(),
            full: false,
            files,
        }
    }

    /// The app's `files` folder.
    pub fn files(&self) -> Option<&Path> {
        self.files.as_deref()
    }

    /// Opens what's kept in `files` (taking over from 0.20.4 the first time), or a fresh start.
    pub fn open(files: Option<&Path>, now_ms: i64) -> Todo {
        let Some(dir) = files else {
            return Todo::fresh(None);
        };
        let mut t = Todo::fresh(Some(dir.to_path_buf()));
        t.store = read_store(dir, now_ms);
        match std::fs::read_to_string(dir.join(APP_FILE))
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        {
            Some(Value::Object(o)) => t.read_app(&o),
            _ => {
                if let Some(app_dir) = dir.parent() {
                    t.take_over(app_dir);
                }
                t.save_app();
            }
        }
        t
    }

    fn read_app(&mut self, o: &Map<String, Value>) {
        let set = obj(o.get("settings"));
        self.settings = Settings::from_files(&set, &set);
        self.shared = Shared::from_prefs(&obj(o.get("Prefs")));
        self.lock = Lock::from_prefs(&obj(o.get("lock")));
        self.bin = o
            .get("bin")
            .map(|b| takeover::read_bin(&b.to_string()).unwrap_or_default())
            .unwrap_or_default();
        let p = obj(o.get("phone"));
        let own = &mut self.own;
        if let Some(w) = p.get("widgets").and_then(Value::as_object) {
            own.widgets = w
                .iter()
                .filter_map(|(k, v)| Some((k.parse().ok()?, v.as_str()?.to_string())))
                .collect();
        }
        let b = |k: &str, d: bool| p.get(k).and_then(Value::as_bool).unwrap_or(d);
        let i = |k: &str| p.get(k).and_then(Value::as_i64);
        let s = |k: &str| {
            p.get(k)
                .and_then(Value::as_str)
                .filter(|v| !v.is_empty())
                .map(str::to_string)
        };
        own.hello = Hello {
            admin: b("admin", false),
            ha_connected: b("ha", false),
            ha_lists: p
                .get("ha_lists")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|e| {
                            Some((
                                e.get(0)?.as_str()?.to_string(),
                                e.get(1)?.as_str()?.to_string(),
                            ))
                        })
                        .collect()
                })
                .unwrap_or_default(),
        };
        own.flags_sent = b("flags_sent", false);
        own.last_sync = i("last_sync").unwrap_or(0);
        own.last_problem = s("last_problem");
        own.sync_minutes = i("sync_minutes").unwrap_or(15);
        own.sends = Sends {
            lists: b("send_lists", true),
            shopping: b("send_shopping", true),
            settings: b("send_settings", true),
        };
        own.backup_every = s("backup_every").unwrap_or_else(|| "OFF".into());
        own.backup_keep = i("backup_keep").and_then(|n| usize::try_from(n).ok());
        own.last_list = s("last_list").unwrap_or_default();
        own.sync_folder = s("sync_folder");
        own.folder_last = i("folder_last").unwrap_or(0);
        own.folder_problem = s("folder_problem");
        own.paired = p
            .get("paired")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|e| {
                        Some((
                            e.get("id")?.as_str()?.to_string(),
                            e.get("name")?.as_str()?.to_string(),
                            e.get("last").and_then(Value::as_i64).unwrap_or(0),
                            e.get("problem").and_then(Value::as_str).map(str::to_string),
                        ))
                    })
                    .collect()
            })
            .unwrap_or_default();
        own.bin_explained = b("bin_explained", false);
        own.person = s("person");
    }

    /// 0.20.4's settings, bin and Plenty Connect state, from its folder (`/data/data/org.plentysoftware.todo`).
    pub fn take_over(&mut self, app_dir: &Path) {
        let left = takeover::read_left(app_dir, &OLD_FILES);
        let get = |n: &str| left.prefs.get(n).map(plain).unwrap_or_default();
        let prefs = get(takeover::MAIN_PREFS);
        let todo_prefs = get(todo::settings::FILE);
        let backup = get(todo::settings::BACKUP_FILE);
        self.shared = Shared::from_prefs(&prefs);
        // App lock carries over, so someone who had it on stays locked
        self.lock = Lock::from_prefs(&prefs);
        self.settings = Settings::from_files(&todo_prefs, &backup);
        // someone who used 0.20.4 has seen its first open
        let used = !todo_prefs.is_empty() || !prefs.is_empty() || !self.store.items.is_empty();
        if used {
            let _ = self.settings.set("welcomed", &Value::Bool(true));
        }
        if self.settings.bool("daily") {
            self.own.backup_every = "DAILY".into();
        }
        let sync = get("plenty_todo_sync");
        let own = &mut self.own;
        own.hello.admin = sync.get("admin").and_then(Value::as_bool).unwrap_or(false);
        own.hello.ha_connected = sync.get("ha").and_then(Value::as_bool).unwrap_or(false);
        own.hello.ha_lists = sync
            .get("ha_lists")
            .and_then(Value::as_array)
            .map(|a| {
                let mut l: Vec<(String, String)> = a
                    .iter()
                    .filter_map(Value::as_str)
                    .filter_map(|e| e.split_once('\t'))
                    .map(|(e, n)| (e.to_string(), n.to_string()))
                    .collect();
                l.sort();
                l
            })
            .unwrap_or_default();
        own.flags_sent = sync
            .get("flags_sent")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let app = get("plenty_connect_app");
        own.sync_minutes = app
            .get("sync_minutes")
            .and_then(Value::as_i64)
            .filter(|m| plenty_ui::settings::INTERVALS.contains(m))
            .unwrap_or(15);
        own.last_sync = app.get("last_sync").and_then(Value::as_i64).unwrap_or(0);
        own.last_problem = app
            .get("last_problem")
            .and_then(Value::as_str)
            .map(str::to_string);
        // 0.20.4 had one switch for the whole collection
        if app.get("send_todo").and_then(Value::as_bool) == Some(false) {
            own.sends.lists = false;
            own.sends.shopping = false;
        }
        self.old_connect = left
            .prefs
            .get("plenty_connect")
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.plain())).collect())
            .unwrap_or_default();
        if let Some(Ok(b)) = &left.bin {
            self.bin = b
                .iter()
                .filter(|e| e.kind == todo::bin::BIN_LIST || e.kind == todo::bin::BIN_ITEM)
                .cloned()
                .collect();
        }
    }

    /// Whether first open is done (`welcomed`, this phone's own).
    pub fn welcomed(&self) -> bool {
        self.settings.bool("welcomed")
    }

    /// Writes both files. False when either couldn't be written (the phone is full).
    pub fn save(&mut self) -> bool {
        let a = self.save_store();
        let b = self.save_app();
        a && b
    }

    /// Writes the lists (`todo.json`).
    pub fn save_store(&mut self) -> bool {
        let Some(dir) = self.files.clone() else {
            return true;
        };
        let ok = write_whole(
            &dir.join(todo::store::FILE_NAME),
            self.store.store_text().as_bytes(),
        );
        self.full = !ok;
        ok
    }

    /// Writes everything else (`todo-app.json`).
    pub fn save_app(&mut self) -> bool {
        let Some(dir) = self.files.clone() else {
            return true;
        };
        let own = &self.own;
        let phone = json!({
            "widgets": own.widgets.iter().map(|(k, v)| (k.to_string(), json!(v))).collect::<Map<String, Value>>(),
            "admin": own.hello.admin,
            "ha": own.hello.ha_connected,
            "ha_lists": own.hello.ha_lists.iter().map(|(e, n)| json!([e, n])).collect::<Vec<_>>(),
            "flags_sent": own.flags_sent,
            "last_sync": own.last_sync,
            "last_problem": own.last_problem,
            "sync_minutes": own.sync_minutes,
            "send_lists": own.sends.lists,
            "send_shopping": own.sends.shopping,
            "send_settings": own.sends.settings,
            "backup_every": own.backup_every,
            "backup_keep": own.backup_keep,
            "last_list": own.last_list,
            "sync_folder": own.sync_folder,
            "folder_last": own.folder_last,
            "folder_problem": own.folder_problem,
            "paired": own.paired.iter().map(|(id, n, l, p)| json!({"id": id, "name": n, "last": l, "problem": p})).collect::<Vec<_>>(),
            "bin_explained": own.bin_explained,
            "person": own.person,
        });
        let o = json!({
            "version": 1,
            "settings": Value::Object(self.settings.values().clone()),
            "Prefs": Value::Object(self.shared.to_prefs()),
            "lock": Value::Object(self.lock.to_prefs()),
            "bin": self.bin.iter().map(bin_json).collect::<Vec<_>>(),
            "phone": phone,
        });
        let ok = write_whole(&dir.join(APP_FILE), o.to_string().as_bytes());
        if !ok {
            self.full = true;
        }
        ok
    }

    /// Puts an engine bin entry in the bin (or, with the bin off, nowhere). Returns its id.
    pub fn to_bin(&mut self, e: todo::bin::BinEntry, now_ms: i64) -> Option<String> {
        if !self.shared.use_bin {
            return None;
        }
        let id = format!("{}-{now_ms}-{}", e.kind, self.bin.len());
        self.bin.insert(
            0,
            BinEntry {
                id: id.clone(),
                kind: e.kind.into(),
                title: e.name,
                detail: e.detail,
                at: now_ms,
                data: e.data,
            },
        );
        Some(id)
    }

    /// Empties out entries older than 30 days.
    pub fn tidy_bin(&mut self, now_ms: i64) {
        let keep = todo::bin::KEEP_DAYS * 24 * 60 * 60 * 1000;
        self.bin.retain(|b| now_ms - b.at < keep);
    }

    /// Brings a bin entry back whole; true when it was there.
    pub fn restore_from_bin(&mut self, id: &str, now_ms: i64) -> bool {
        let Some(pos) = self.bin.iter().position(|b| b.id == id) else {
            return false;
        };
        let e = self.bin.remove(pos);
        if let Some(copy) = todo::bin::BinCopy::from_text(&e.data, now_ms) {
            self.store.restore_from_bin(&copy, now_ms);
        }
        true
    }
}

/// Reads `todo.json`: missing is a fresh start; unreadable is kept aside and a fresh start.
pub fn read_store(dir: &Path, now_ms: i64) -> Store {
    let path = dir.join(todo::store::FILE_NAME);
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Store::fresh();
    };
    match Store::read(&text, now_ms) {
        Ok(s) => s,
        Err(_) => {
            let _ = std::fs::rename(&path, dir.join(todo::store::unreadable_name(now_ms)));
            Store::fresh()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn old_app() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        let root = d.path();
        std::fs::create_dir_all(root.join("shared_prefs")).unwrap();
        std::fs::create_dir_all(root.join("files")).unwrap();
        std::fs::write(
            root.join("shared_prefs/Prefs.xml"),
            "<map><boolean name=\"plenty_bold\" value=\"true\" /><int name=\"plenty_theme_mode\" value=\"2\" /></map>",
        )
        .unwrap();
        std::fs::write(
            root.join("shared_prefs/plenty_todo.xml"),
            "<map><string name=\"look\">planner</string><boolean name=\"welcomed\" value=\"true\" /><int name=\"day_reminder_at\" value=\"480\" /><string name=\"tab\">lists</string></map>",
        )
        .unwrap();
        std::fs::write(
            root.join("shared_prefs/plenty_todo_backup.xml"),
            "<map><boolean name=\"daily\" value=\"true\" /><string name=\"folder\">content://x/tree/primary%3AB</string></map>",
        )
        .unwrap();
        std::fs::write(
            root.join("shared_prefs/plenty_todo_sync.xml"),
            "<map><boolean name=\"admin\" value=\"true\" /><boolean name=\"ha\" value=\"true\" /><set name=\"ha_lists\"><string>todo.shopping_list\tShopping list</string></set><boolean name=\"flags_sent\" value=\"true\" /></map>",
        )
        .unwrap();
        std::fs::write(
            root.join("shared_prefs/plenty_connect_app.xml"),
            "<map><int name=\"sync_minutes\" value=\"60\" /><long name=\"last_sync\" value=\"5\" /><boolean name=\"send_todo\" value=\"false\" /></map>",
        )
        .unwrap();
        std::fs::write(
            root.join("shared_prefs/plenty_connect.xml"),
            "<map><string name=\"server\">abc</string></map>",
        )
        .unwrap();
        std::fs::write(
            root.join("files/todo.json"),
            r#"{"lists":[{"name":"House","color":0,"share":"private","order":1,"pinned":true}],"items":[{"id":"a1","list":"House","title":"Bins","done":false,"order":0.0,"updated":1}],"since":0}"#,
        )
        .unwrap();
        std::fs::write(root.join("files/plenty_recycle_bin.json"), r#"[{"id":"b1","kind":"todo","title":"Milk","at":1,"data":"{}"},{"id":"b2","kind":"note","at":2}]"#).unwrap();
        d
    }

    #[test]
    fn takes_over_0204_once_and_keeps_its_files() {
        let d = old_app();
        let files = d.path().join("files");
        let t = Todo::open(Some(&files), 10);
        assert!(t.welcomed());
        assert!(t.shared.choices.bold);
        assert_eq!(t.settings.text("look"), "planner");
        assert_eq!(t.settings.day_reminder_at(), 480);
        assert_eq!(t.own.backup_every, "DAILY");
        assert!(t.own.hello.admin && t.own.hello.ha_connected);
        assert_eq!(t.own.hello.ha_lists.len(), 1);
        assert_eq!(t.own.sync_minutes, 60);
        assert!(!t.own.sends.lists && !t.own.sends.shopping);
        assert_eq!(
            t.old_connect.get("server").and_then(Value::as_str),
            Some("abc")
        );
        assert_eq!(t.bin.len(), 1, "only To Do's kinds");
        assert!(t.store.list("House").is_some_and(|l| l.pinned));
        // 0.20.4's files stay where they were, and the new file is made
        assert!(d.path().join("shared_prefs/plenty_todo.xml").exists());
        assert!(files.join(APP_FILE).exists());
        // the second start reads the new file
        let again = Todo::open(Some(&files), 20);
        assert_eq!(again.settings.text("look"), "planner");
        assert_eq!(again.own.hello.ha_lists, t.own.hello.ha_lists);
        assert!(again.old_connect.is_empty());
    }

    #[test]
    fn a_new_phone_starts_fresh() {
        let d = tempfile::tempdir().unwrap();
        let files = d.path().join("files");
        std::fs::create_dir_all(&files).unwrap();
        let t = Todo::open(Some(&files), 10);
        assert!(!t.welcomed());
        assert!(t.store.list("To do").is_some());
    }

    #[test]
    fn keeps_and_reads_back() {
        let d = tempfile::tempdir().unwrap();
        let files = d.path().join("files");
        std::fs::create_dir_all(&files).unwrap();
        let mut t = Todo::open(Some(&files), 10);
        t.store.add_item("To do", "Bins", true, 5);
        t.own.widgets.insert(7, "k1".into());
        t.own.paired.push(("p1".into(), "Pixel".into(), 3, None));
        t.lock.on = true;
        let e = t.store.delete_list("To do", 6).unwrap();
        t.to_bin(e, 6);
        assert!(t.save());
        let back = Todo::open(Some(&files), 10);
        assert_eq!(back.own.widgets.get(&7).map(String::as_str), Some("k1"));
        assert_eq!(back.own.paired.len(), 1);
        assert!(back.lock.on);
        assert_eq!(back.bin.len(), 1);
        let mut back = back;
        let id = back.bin[0].id.clone();
        assert!(back.restore_from_bin(&id, 20));
        assert_eq!(back.store.items(Some("To do")).len(), 1);
    }

    #[test]
    fn an_unreadable_file_is_kept_aside() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("todo.json"), "not json").unwrap();
        let s = read_store(d.path(), 99);
        assert!(s.list("To do").is_some());
        assert!(d.path().join(todo::store::unreadable_name(99)).exists());
    }
}
