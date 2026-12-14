//! To Do's settings: every key in the handover's §7 with 0.20.4's default (`TodoApp.settingsFiles`, `TodoPrefs`,
//! `TodoBackup`), in its two files (`plenty_todo`, `plenty_todo_backup`), which ones stay on this phone
//! (`phoneOnly`), and the "Stays on this phone" note made from them.
//!
//! Two ways in, as Plenty Clock's engine:
//! - [`check`]: strict, for a settings page. A value out of range, of the wrong kind, or not allowed is refused.
//! - [`accept`]: the shared rules for settings from elsewhere (another device, a settings file, a backup): a
//!   known key with the right kind of value; a whole number out of range is brought into it; anything else is
//!   skipped.

use serde_json::{Map, Value};

use crate::words::{fill, w};

/// To Do's own settings file.
pub const FILE: &str = "plenty_todo";
/// The backup settings file.
pub const BACKUP_FILE: &str = "plenty_todo_backup";
/// The app's id, as the shared settings file names it.
pub const APP_ID: &str = "org.plentysoftware.todo";
/// The shared settings file's version.
pub const SETTINGS_VERSION: i64 = 1;

/// What kind of value a setting takes, its default and what it allows.
#[derive(Debug, Clone, Copy)]
pub enum SettingKind {
    /// A switch.
    Bool(bool),
    /// A whole number from `min` to `max`.
    Int {
        /// The default.
        default: i64,
        /// The least allowed.
        min: i64,
        /// The most allowed.
        max: i64,
    },
    /// Text that `check` allows.
    Text {
        /// The default.
        default: &'static str,
        /// What's allowed.
        check: fn(&str) -> bool,
    },
    /// A long whole number (a time in ms).
    Long(i64),
}

/// One setting.
#[derive(Debug, Clone, Copy)]
pub struct Setting {
    /// Its key, exactly as 0.20.4's.
    pub key: &'static str,
    /// The file it's kept in.
    pub file: &'static str,
    /// Its kind, default and range.
    pub kind: SettingKind,
}

impl Setting {
    /// Its default as JSON.
    pub fn default_value(&self) -> Value {
        match self.kind {
            SettingKind::Bool(b) => Value::from(b),
            SettingKind::Int { default, .. } => Value::from(default),
            SettingKind::Text { default, .. } => Value::from(default),
            SettingKind::Long(l) => Value::from(l),
        }
    }
}

const fn b(key: &'static str, file: &'static str, default: bool) -> Setting {
    Setting {
        key,
        file,
        kind: SettingKind::Bool(default),
    }
}

const fn t(key: &'static str, default: &'static str, check: fn(&str) -> bool) -> Setting {
    Setting {
        key,
        file: FILE,
        kind: SettingKind::Text { default, check },
    }
}

fn plain(v: &str, max: usize) -> bool {
    v.chars().count() <= max && !v.chars().any(|c| (c as u32) < 0x20)
}

/// The looks (`look`).
pub const LOOKS: [&str; 2] = ["sticky", "planner"];
/// The sorts (`list_sort`).
pub const SORTS: [&str; 4] = ["custom", "az", "za", "due"];
/// The tabs (`tab`).
pub const TABS: [&str; 3] = ["today", "lists", "shopping"];

/// Every setting, in 0.20.4's order.
pub const SETTINGS: &[Setting] = &[
    t("look", "sticky", |v| LOOKS.contains(&v)),
    t("list_sort", "custom", |v| SORTS.contains(&v)),
    b("grid", FILE, true),
    b("new_at_top", FILE, true),
    b("ticked_to_bottom", FILE, true),
    Setting {
        key: "day_reminder_at",
        file: FILE,
        kind: SettingKind::Int {
            default: 540,
            min: 0,
            max: 24 * 60 - 1,
        },
    },
    b("notify_changes", FILE, true),
    b("notify_new_lists", FILE, true),
    b("shopping_tab", FILE, false),
    b("share_today", FILE, true),
    b("reminders", FILE, true),
    // this phone's own
    t("tab", "today", |v| TABS.contains(&v)),
    b("welcomed", FILE, false),
    // backups
    b("daily", BACKUP_FILE, false),
    b("to_connect", BACKUP_FILE, true),
    Setting {
        key: "folder",
        file: BACKUP_FILE,
        kind: SettingKind::Text {
            default: "",
            check: |v| plain(v, 4000),
        },
    },
    Setting {
        key: "last",
        file: BACKUP_FILE,
        kind: SettingKind::Long(0),
    },
    Setting {
        key: "problem",
        file: BACKUP_FILE,
        kind: SettingKind::Text {
            default: "",
            check: |v| plain(v, 4000),
        },
    },
    // what 0.20.0 and before kept `to_connect` as
    b("server", BACKUP_FILE, true),
];

/// Settings that stay on this phone: never sent to your other devices, a settings file or a backup, and never
/// taken from one (0.20.4's `phoneOnly` for both files).
pub const PHONE_ONLY: [&str; 6] = ["tab", "welcomed", "folder", "last", "problem", "server"];

/// The "Stays on this phone" note's parts that stand for phone-only settings, in the note's order.
pub const STAYS_PARTS: [(&str, &[&str]); 1] =
    [("td_stays_backup_folder", &["folder", "last", "problem"])];

/// Phone-only settings the note doesn't name: which tab was open, whether first open was done, and an old name
/// for Keep a copy on Plenty Connect.
pub const STAYS_UNSAID: [&str; 3] = ["tab", "welcomed", "server"];

/// The note's parts that aren't settings: lists kept on this phone only, reminders and repeats (§8), and each
/// widget's list (§6.1).
pub const STAYS_OTHER: [&str; 3] = [
    "td_stays_local_lists",
    "td_stays_reminders",
    "td_stays_widgets",
];

/// The parts of the note, in order.
pub fn stays_on_phone_parts() -> Vec<String> {
    let mut parts: Vec<String> = vec![w("td_stays_local_lists"), w("td_stays_reminders")];
    parts.extend(STAYS_PARTS.iter().map(|(k, _)| w(k)));
    parts.push(w("td_stays_widgets"));
    parts
}

/// "Stays on this phone, never sent: lists kept on this phone only, reminders and repeats, the backup folder, and
/// each widget's list."
pub fn stays_on_phone_note() -> String {
    let parts = stays_on_phone_parts();
    let list = match parts.split_last() {
        Some((last, rest)) if !rest.is_empty() => {
            format!("{}, {} {last}", rest.join(", "), w("td_and"))
        }
        Some((last, _)) => last.clone(),
        None => String::new(),
    };
    fill("td_stays_title", &[&list])
}

/// A setting by its key.
pub fn find(key: &str) -> Option<&'static Setting> {
    SETTINGS.iter().find(|s| s.key == key)
}

/// A setting that stays on this phone.
pub fn is_phone_only(key: &str) -> bool {
    PHONE_ONLY.contains(&key)
}

/// A secret by its name, as the shared rules see one (passwords, tokens, addresses, "server"...): never written
/// to a file or sent, and never read from one.
pub fn is_secret(name: &str) -> bool {
    const ANYWHERE: [&str; 13] = [
        "password",
        "passcode",
        "passphrase",
        "pincode",
        "token",
        "secret",
        "cookie",
        "session",
        "server",
        "address",
        "keystore",
        "passkey",
        "apikey",
    ];
    let lower = name.to_lowercase();
    ANYWHERE.iter().any(|s| lower.contains(s))
}

/// Why a setting was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingError {
    /// To Do has no setting by that name.
    Unknown,
    /// The wrong kind of value.
    WrongKind,
    /// A number outside the setting's range.
    OutOfRange,
    /// Text the setting doesn't allow.
    NotAllowed,
}

fn as_whole(v: &Value) -> Option<i64> {
    let n = v.as_number()?;
    n.as_i64().or_else(|| {
        n.as_f64()
            .filter(|f| f.is_finite() && f.fract() == 0.0)
            .map(|f| f as i64)
    })
}

/// A value for a settings page: allowed exactly as it is, or refused with why.
pub fn check(key: &str, value: &Value) -> Result<Value, SettingError> {
    let s = find(key).ok_or(SettingError::Unknown)?;
    match s.kind {
        SettingKind::Bool(_) => value
            .as_bool()
            .map(Value::from)
            .ok_or(SettingError::WrongKind),
        SettingKind::Int { min, max, .. } => {
            let n = as_whole(value).ok_or(SettingError::WrongKind)?;
            if (min..=max).contains(&n) {
                Ok(Value::from(n))
            } else {
                Err(SettingError::OutOfRange)
            }
        }
        SettingKind::Text { check, .. } => {
            let v = value.as_str().ok_or(SettingError::WrongKind)?;
            if check(v) {
                Ok(Value::from(v))
            } else {
                Err(SettingError::NotAllowed)
            }
        }
        SettingKind::Long(_) => as_whole(value)
            .map(Value::from)
            .ok_or(SettingError::WrongKind),
    }
}

/// A setting from elsewhere as To Do can use it: the right kind of value, a whole number brought into range (a
/// fraction cut short), text only if allowed; `None` for anything else.
pub fn accept(key: &str, value: &Value) -> Option<Value> {
    let s = find(key)?;
    match s.kind {
        SettingKind::Bool(_) => value.as_bool().map(Value::from),
        SettingKind::Int { min, max, .. } => {
            let n = value.as_number()?;
            let n = n
                .as_i64()
                .or_else(|| n.as_f64().map(|f| if f.is_nan() { 0 } else { f as i64 }))?;
            Some(Value::from(n.clamp(min, max)))
        }
        SettingKind::Text { check, .. } => value.as_str().filter(|v| check(v)).map(Value::from),
        SettingKind::Long(_) => value.as_i64().map(Value::from),
    }
}

/// The settings on this phone: only the ones changed from their defaults are kept.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings {
    values: Map<String, Value>,
}

impl Settings {
    /// No setting changed.
    pub fn new() -> Self {
        Settings::default()
    }

    /// From 0.20.4's two settings files (the takeover): every known value is accepted as [`accept`] would.
    /// `to_connect` falls back to the `server` 0.20.0 kept, as 0.20.4 read it.
    pub fn from_files(todo: &Map<String, Value>, backup: &Map<String, Value>) -> Self {
        let mut s = Settings::new();
        for (file, values) in [(FILE, todo), (BACKUP_FILE, backup)] {
            for (k, v) in values {
                if find(k).is_some_and(|st| st.file == file) {
                    if let Some(ok) = accept(k, v) {
                        s.values.insert(k.clone(), ok);
                    }
                }
            }
        }
        if !s.values.contains_key("to_connect") {
            if let Some(old) = s.values.get("server").cloned() {
                s.values.insert("to_connect".into(), old);
            }
        }
        s.values.remove("server");
        s
    }

    /// The values set (not defaults).
    pub fn values(&self) -> &Map<String, Value> {
        &self.values
    }

    /// A setting's value, or its default.
    pub fn get(&self, key: &str) -> Option<Value> {
        self.values
            .get(key)
            .cloned()
            .or_else(|| find(key).map(Setting::default_value))
    }

    /// A switch's value (false for a key that isn't a switch).
    pub fn bool(&self, key: &str) -> bool {
        match find(key).map(|s| s.kind) {
            Some(SettingKind::Bool(d)) => {
                self.values.get(key).and_then(Value::as_bool).unwrap_or(d)
            }
            _ => false,
        }
    }

    /// A whole number's value, always in its range (0 for a key that isn't a number).
    pub fn int(&self, key: &str) -> i64 {
        match find(key).map(|s| s.kind) {
            Some(SettingKind::Int { default, min, max }) => self
                .values
                .get(key)
                .and_then(Value::as_i64)
                .unwrap_or(default)
                .clamp(min, max),
            Some(SettingKind::Long(d)) => self.values.get(key).and_then(Value::as_i64).unwrap_or(d),
            _ => 0,
        }
    }

    /// A text setting's value ("" for a key that isn't text).
    pub fn text(&self, key: &str) -> String {
        match find(key).map(|s| s.kind) {
            Some(SettingKind::Text { default, check }) => self
                .values
                .get(key)
                .and_then(Value::as_str)
                .filter(|v| check(v))
                .unwrap_or(default)
                .to_string(),
            _ => String::new(),
        }
    }

    /// Changes a setting from a settings page ([`check`]): refused values change nothing.
    pub fn set(&mut self, key: &str, value: &Value) -> Result<(), SettingError> {
        let v = check(key, value)?;
        self.values.insert(key.to_string(), v);
        Ok(())
    }

    /// Back to its default.
    pub fn reset(&mut self, key: &str) {
        self.values.remove(key);
    }

    /// Reset all settings (Your data): this phone's own stay; lists are left alone.
    pub fn reset_all(&mut self) {
        self.values.retain(|k, _| is_phone_only(k));
    }

    /// Settings from another device, a settings file or a backup: only To Do's, each [`accept`]ed; never this
    /// phone's own or anything secret. Returns how many were taken.
    pub fn apply(&mut self, values: &Map<String, Value>) -> usize {
        let mut n = 0;
        for (k, v) in values {
            if is_phone_only(k) || is_secret(k) {
                continue;
            }
            if let Some(ok) = accept(k, v) {
                self.values.insert(k.clone(), ok);
                n += 1;
            }
        }
        n
    }

    /// The settings that go elsewhere: those set here, sorted by key, without this phone's own or secrets.
    pub fn snapshot(&self) -> Map<String, Value> {
        let mut keys: Vec<&String> = self
            .values
            .keys()
            .filter(|k| !is_phone_only(k) && !is_secret(k))
            .collect();
        keys.sort();
        keys.into_iter()
            .filter_map(|k| self.values.get(k).map(|v| (k.clone(), v.clone())))
            .collect()
    }

    /// To Do's part of the shared readable settings file: each file's settings, sorted, by file name.
    pub fn file_parts(&self) -> Map<String, Value> {
        let snap = self.snapshot();
        let mut out = Map::new();
        for file in [FILE, BACKUP_FILE] {
            let part: Map<String, Value> = snap
                .iter()
                .filter(|(k, _)| find(k).is_some_and(|s| s.file == file))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            out.insert(file.into(), Value::Object(part));
        }
        out
    }

    /// The parts of a shared settings file (`{"plenty_settings":1, "plenty_todo":{…}, …}`) To Do takes. Not a
    /// settings file: `None`.
    pub fn apply_file(&mut self, file: &Map<String, Value>) -> Option<usize> {
        let v = crate::json::opt_i64(file, "plenty_settings")?;
        if !(1..=SETTINGS_VERSION).contains(&v) {
            return None;
        }
        let mut n = 0;
        for name in [FILE, BACKUP_FILE] {
            if let Some(part) = file.get(name).and_then(Value::as_object) {
                let mine: Map<String, Value> = part
                    .iter()
                    .filter(|(k, _)| find(k).is_some_and(|s| s.file == name))
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();
                n += self.apply(&mine);
            }
        }
        Some(n)
    }

    /// Settings › Lists and look: the look.
    pub fn look(&self) -> Look {
        Look::parse(&self.text("look"))
    }

    /// Settings › Notifications: the reminder time for a day (minutes after midnight).
    pub fn day_reminder_at(&self) -> i64 {
        self.int("day_reminder_at")
    }
}

/// The two looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// Each list a coloured sticky note, on charcoal and yellow (the default).
    Sticky,
    /// Plain cards with a progress bar, on plum and lavender.
    Planner,
}

impl Look {
    /// From its key (anything else: Sticky notes).
    pub fn parse(key: &str) -> Look {
        if key == "planner" {
            Look::Planner
        } else {
            Look::Sticky
        }
    }

    /// Its key.
    pub fn key(self) -> &'static str {
        match self {
            Look::Sticky => "sticky",
            Look::Planner => "planner",
        }
    }

    /// The app and accent colours picking it sets (#2A2823 and #F5C842; #2F2550 and #C9B8FF).
    pub fn colours(self) -> (u32, u32) {
        match self {
            Look::Sticky => (0xFF2A_2823, 0xFFF5_C842),
            Look::Planner => (0xFF2F_2550, 0xFFC9_B8FF),
        }
    }

    /// Its name and line on Pick your look.
    pub fn words(self) -> (String, String) {
        match self {
            Look::Sticky => (w("td_look_sticky_name"), w("td_look_sticky_line")),
            Look::Planner => (w("td_look_planner"), w("td_look_planner_line")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn every_key_and_default_from_0_20_4() {
        let expected = json!({
            "look": "sticky", "list_sort": "custom", "grid": true, "new_at_top": true, "ticked_to_bottom": true,
            "day_reminder_at": 540, "notify_changes": true, "notify_new_lists": true, "shopping_tab": false,
            "share_today": true, "reminders": true, "tab": "today", "welcomed": false,
            "daily": false, "to_connect": true, "folder": "", "last": 0, "problem": "", "server": true
        });
        let mine: Map<String, Value> = SETTINGS
            .iter()
            .map(|s| (s.key.to_string(), s.default_value()))
            .collect();
        assert_eq!(Value::Object(mine), expected);
        let backup: Vec<&str> = SETTINGS
            .iter()
            .filter(|s| s.file == BACKUP_FILE)
            .map(|s| s.key)
            .collect();
        assert_eq!(
            backup,
            ["daily", "to_connect", "folder", "last", "problem", "server"]
        );
    }

    #[test]
    fn the_note_and_the_phone_only_list_agree() {
        for k in PHONE_ONLY {
            let named = STAYS_PARTS.iter().any(|(_, keys)| keys.contains(&k));
            assert!(named ^ STAYS_UNSAID.contains(&k), "{k}");
        }
        for (_, keys) in STAYS_PARTS {
            for k in keys {
                assert!(is_phone_only(k));
            }
        }
        assert_eq!(
            stays_on_phone_note(),
            "Stays on this phone, never sent: lists kept on this phone only, reminders and repeats, the backup folder, and each widget's list."
        );
        for k in STAYS_OTHER {
            assert!(crate::words::has(k));
        }
    }

    #[test]
    fn checking_and_accepting() {
        assert_eq!(check("look", &json!("planner")), Ok(json!("planner")));
        assert_eq!(check("look", &json!("calm")), Err(SettingError::NotAllowed));
        assert_eq!(check("list_sort", &json!("due")), Ok(json!("due")));
        assert_eq!(check("grid", &json!("yes")), Err(SettingError::WrongKind));
        assert_eq!(
            check("day_reminder_at", &json!(1440)),
            Err(SettingError::OutOfRange)
        );
        assert_eq!(check("day_reminder_at", &json!(480.0)), Ok(json!(480)));
        assert_eq!(check("nope", &json!(1)), Err(SettingError::Unknown));
        assert_eq!(accept("day_reminder_at", &json!(5000)), Some(json!(1439)));
        assert_eq!(accept("day_reminder_at", &json!(-3.7)), Some(json!(0)));
        assert_eq!(accept("list_sort", &json!("sideways")), None);
        assert_eq!(accept("grid", &json!(1)), None);
    }

    #[test]
    fn what_goes_and_what_stays() {
        let mut s = Settings::new();
        s.set("look", &json!("planner")).unwrap();
        s.set("tab", &json!("lists")).unwrap();
        s.set("daily", &json!(true)).unwrap();
        s.set("folder", &json!("content://tree/x")).unwrap();
        assert_eq!(
            Value::Object(s.snapshot()),
            json!({"daily": true, "look": "planner"})
        );
        assert_eq!(
            Value::Object(s.file_parts()),
            json!({"plenty_todo": {"look": "planner"}, "plenty_todo_backup": {"daily": true}})
        );
        let mut other = Settings::new();
        let n = other.apply(
            &json!({"look": "planner", "tab": "shopping", "server": false, "x": 1, "daily": true})
                .as_object()
                .cloned()
                .unwrap(),
        );
        assert_eq!(n, 2);
        assert_eq!(other.text("tab"), "today");
        assert_eq!(other.look(), Look::Planner);
        s.reset_all();
        assert_eq!(s.text("look"), "sticky");
        assert_eq!(s.text("tab"), "lists");
        assert_eq!(s.text("folder"), "content://tree/x");
        // a settings file
        let file = json!({"plenty_settings": 1, "app": APP_ID, "Prefs": {"look": "planner"},
                          "plenty_todo": {"list_sort": "az", "daily": true}, "plenty_todo_backup": {"daily": true}});
        let mut t = Settings::new();
        assert_eq!(t.apply_file(file.as_object().unwrap()), Some(2));
        assert_eq!((t.text("list_sort"), t.look()), ("az".into(), Look::Sticky));
        assert_eq!(
            t.apply_file(json!({"plenty_settings": 2}).as_object().unwrap()),
            None
        );
        assert_eq!(t.apply_file(json!({}).as_object().unwrap()), None);
    }

    #[test]
    fn the_takeover_reads_both_files() {
        let todo = json!({"look": "planner", "day_reminder_at": 480, "welcomed": true, "tab": "shopping", "odd": 1});
        let backup =
            json!({"server": false, "folder": "content://x", "last": 1_797_206_400_000_i64});
        let s = Settings::from_files(todo.as_object().unwrap(), backup.as_object().unwrap());
        assert_eq!(s.day_reminder_at(), 480);
        assert!(s.bool("welcomed"));
        assert!(!s.bool("to_connect"));
        assert_eq!(s.int("last"), 1_797_206_400_000);
        assert!(s.values().get("server").is_none());
        let s = Settings::from_files(&Map::new(), &Map::new());
        assert!(s.bool("to_connect"));
        assert_eq!(Look::Planner.colours(), (0xFF2F_2550, 0xFFC9_B8FF));
        assert_eq!(Look::Sticky.words().0, "Sticky notes");
    }
}
