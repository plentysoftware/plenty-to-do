//! Your data and Backups (0.20.4's `TodoData` and `TodoBackup`, on Plenty Core's pages):
//!
//! - **Choose what to export**: Lists and to-dos, and Settings, as the Plenty To Do file (`plenty-to-do-….json`,
//!   0.20.4's own; with Settings ticked too, Plenty Core's Export everything `.plenty` with that file inside), a
//!   calendar file (`.ics`) or Markdown (`.md`).
//! - **Choose what to import**: any of those, an Export everything file, a settings file, or text from Send once or
//!   Share as text. Always adds; nothing is removed.
//! - **Backups**: the Plenty To Do file, daily or weekly, to a folder (the newest 7 or 4 kept, or the person's
//!   choice) and a copy on Plenty Connect; locked with the backup password when one is set.

use std::collections::HashSet;
use std::io::Cursor;

use plenty_backup::everything::{self, Entry, Info, Part};
use plenty_backup::schedule::{self, Every};
use plenty_store::takeover;
use serde_json::{json, Map, Value};
use todo::data::Format;

use crate::keep::Todo;
use crate::w;

/// The format picked in Choose what to export.
pub fn format_of(i: usize) -> Format {
    match i {
        1 => Format::Ics,
        2 => Format::Markdown,
        _ => Format::Plenty,
    }
}

/// The formats' words, in order.
pub fn formats() -> Vec<String> {
    [Format::Plenty, Format::Ics, Format::Markdown]
        .iter()
        .map(|f| f.words())
        .collect()
}

/// To Do's settings file (the Kotlin's shape): the shared settings and To Do's own, never this phone's own or
/// secrets.
pub fn settings_json(t: &Todo) -> Value {
    let mut o = Map::new();
    o.insert("plenty_settings".into(), json!(1));
    o.insert("app".into(), json!(crate::APP_ID));
    o.insert("Prefs".into(), Value::Object(t.shared.to_prefs()));
    for (k, v) in t.settings.file_parts() {
        o.insert(k, v);
    }
    Value::Object(o)
}

/// Takes settings from a settings file (or a copy from Plenty Connect, or a Transfer): every shared one and every
/// To Do one the rules accept. Returns how many.
pub fn take_settings(t: &mut Todo, v: &Value) -> usize {
    let Some(o) = v.as_object() else { return 0 };
    let mut n = 0;
    if let Some(p) = o.get("Prefs").and_then(Value::as_object) {
        for (k, val) in p {
            let value = match val {
                Value::Bool(b) => plenty_ui::settings::Value::Bool(*b),
                Value::Number(x) => plenty_ui::settings::Value::Int(x.as_i64().unwrap_or(0)),
                Value::String(s) => plenty_ui::settings::Value::Text(s.clone()),
                _ => continue,
            };
            // screenshots and the lock stay this phone's
            if k == "plenty_secure_screen" || k == "plenty_screenshots_asked" {
                continue;
            }
            if t.shared.set(k, &value) {
                n += 1;
            }
        }
    }
    n + t.settings.apply_file(o).unwrap_or(0)
}

/// An export: (file name, media type, bytes), or None when nothing was ticked.
pub fn export(
    t: &Todo,
    format: Format,
    with_data: bool,
    with_settings: bool,
    local: jiff::civil::DateTime,
    now_ms: i64,
) -> Option<(String, String, Vec<u8>)> {
    let mut file = todo::data::export(&t.store, format, local);
    if format == Format::Plenty {
        file.text = with_bin(t, file.text);
    }
    if format != Format::Plenty || !with_settings {
        if !with_data {
            if with_settings {
                let name = file.file_name.replace(".json", "-settings.json");
                let name = if name.ends_with(".json") {
                    name
                } else {
                    format!(
                        "{}-settings.json",
                        name.rsplit_once('.').map_or(name.as_str(), |x| x.0)
                    )
                };
                return Some((
                    name,
                    "application/json".into(),
                    settings_json(t).to_string().into_bytes(),
                ));
            }
            return None;
        }
        return Some((file.file_name, file.mime.into(), file.text.into_bytes()));
    }
    let day = format!(
        "{:04}-{:02}-{:02}",
        local.year(),
        local.month(),
        local.day()
    );
    let data = file.text.into_bytes();
    let data_name = format!("data/{}", file.file_name);
    let settings = settings_json(t).to_string().into_bytes();
    let mut parts = Vec::new();
    if with_data {
        parts.push(Part::new(
            everything::DATA,
            &[everything::DATA],
            move || Ok(Entry::bytes(&data_name, data)),
        ));
    }
    parts.push(Part::new(
        everything::SETTINGS,
        &[everything::SETTINGS],
        move || Ok(Entry::bytes("settings.json", settings)),
    ));
    let info = Info {
        app: crate::APP_ID.into(),
        app_name: w("app_name"),
        version: Some(crate::VERSION.into()),
        made: now_ms,
    };
    let mut out = Cursor::new(Vec::new());
    everything::write(&mut out, parts, &info).ok()?;
    Some((
        everything::file_name("lists", &day),
        "application/octet-stream".into(),
        out.into_inner(),
    ))
}

/// What a file holds, for Choose what to import's ticks: (lists and to-dos, settings). None: not one To Do reads.
pub fn holds(bytes: &[u8]) -> (bool, bool) {
    let mut data = Vec::new();
    if let Ok(Some(o)) = everything::open(Cursor::new(bytes), &mut data) {
        return (!data.is_empty(), o.files.contains_key("settings.json"));
    }
    if let Ok(Value::Object(o)) = serde_json::from_slice::<Value>(bytes) {
        if o.contains_key("plenty_settings") {
            return (false, true);
        }
    }
    (true, false)
}

/// Brings a file in (Choose what to import, Restore, Transfer between devices): only the parts ticked. Returns
/// what happened in words, or why it couldn't.
pub fn import(
    t: &mut Todo,
    bytes: &[u8],
    with_data: bool,
    with_settings: bool,
    now_ms: i64,
    zone: &jiff::tz::TimeZone,
) -> Result<String, String> {
    let mut data = Vec::new();
    if let Ok(Some(o)) = everything::open(Cursor::new(bytes), &mut data) {
        let mut said = Vec::new();
        if with_data && !data.is_empty() {
            said.push(import_data(t, &data, now_ms, zone)?);
        }
        if with_settings {
            if let Some(s) = o
                .files
                .get("settings.json")
                .and_then(|b| serde_json::from_slice::<Value>(b).ok())
            {
                let n = take_settings(t, &s);
                said.push(
                    plenty_ui::words::word("plenty_everything_did_settings")
                        .replace("%1$d", &n.to_string()),
                );
            }
        }
        return Ok(if said.is_empty() {
            plenty_ui::words::word("plenty_everything_nothing").to_string()
        } else {
            said.join("\n")
        });
    }
    if let Ok(v @ Value::Object(_)) = serde_json::from_slice::<Value>(bytes) {
        if v.get("plenty_settings").is_some() {
            if !with_settings {
                return Ok(plenty_ui::words::word("plenty_everything_nothing").to_string());
            }
            let n = take_settings(t, &v);
            return Ok(plenty_ui::words::word("plenty_everything_did_settings")
                .replace("%1$d", &n.to_string()));
        }
    }
    if !with_data {
        return Ok(plenty_ui::words::word("plenty_everything_nothing").to_string());
    }
    import_data(t, bytes, now_ms, zone)
}

/// Whether a file is locked with a password (a backup or a copy).
pub fn is_locked(bytes: &[u8]) -> bool {
    plenty_crypto::locked::is_locked(bytes)
}

/// Backups: how often (OFF, DAILY, WEEKLY).
pub fn every(t: &Todo) -> Every {
    Every::from_name(&t.own.backup_every)
}

/// How many stay in the folder.
pub fn keep(t: &Todo) -> usize {
    schedule::default_keep(every(t), t.own.backup_keep)
}

/// How often, from the page (the `daily` setting follows, so it reaches your other devices as 0.20.4's).
pub fn set_every(t: &mut Todo, v: &str) {
    t.own.backup_every = v.to_string();
    let _ = t
        .settings
        .set("daily", &Value::Bool(Every::from_name(v) != Every::Off));
}

/// Whether a scheduled backup is due now: one is set, and there's somewhere for it to go.
pub fn due(t: &Todo, joined: bool, now_ms: i64) -> bool {
    let somewhere =
        !t.settings.text("folder").is_empty() || (joined && t.settings.bool("to_connect"));
    somewhere && schedule::due(every(t), t.settings.int("last"), now_ms)
}

/// A backup: (name, bytes), the Plenty To Do file.
pub fn backup(t: &Todo, local: jiff::civil::DateTime) -> (String, Vec<u8>) {
    let f = todo::data::export(&t.store, Format::Plenty, local);
    (f.file_name, with_bin(t, f.text).into_bytes())
}

/// The Plenty To Do file with the recycle bin in it (Declan, 17 December 2026: every app's backup carries the bin),
/// as an extra `bin` list that 0.20.4 and older builds leave out. With nothing in the bin it's 0.20.4's file byte
/// for byte.
fn with_bin(t: &Todo, text: String) -> String {
    if t.bin.is_empty() {
        return text;
    }
    let bin = Value::Array(t.bin.iter().map(crate::keep::bin_json).collect());
    match text.trim_end().strip_suffix('}') {
        Some(head) if head.trim_end().ends_with('{') => format!("{head}\"bin\":{bin}}}"),
        Some(head) => format!("{head},\"bin\":{bin}}}"),
        None => text,
    }
}

/// Lists and to-dos waiting in this phone's bin, by to-do id and list name, so bringing a file in never makes them
/// live again.
fn binned(t: &Todo, now_ms: i64) -> (HashSet<String>, HashSet<String>) {
    let mut items = HashSet::new();
    let mut lists = HashSet::new();
    for e in &t.bin {
        if let Some(c) = todo::bin::BinCopy::from_text(&e.data, now_ms) {
            items.extend(c.items.into_iter().map(|i| i.id));
            lists.extend(c.list.map(|l| l.name));
        }
    }
    (items, lists)
}

/// Brings a file's lists and to-dos in, leaving out what's in this phone's bin; then the file's bin goes back to
/// the bin.
fn import_data(
    t: &mut Todo,
    bytes: &[u8],
    now_ms: i64,
    zone: &jiff::tz::TimeZone,
) -> Result<String, String> {
    let file = (bytes.len() <= todo::data::MAX_IMPORT_BYTES)
        .then(|| serde_json::from_slice::<Value>(bytes).ok())
        .flatten()
        .filter(Value::is_object);
    let Some(mut v) = file else {
        return todo::data::import(&mut t.store, bytes, now_ms, zone).map_err(|e| e.words());
    };
    let (items, lists) = binned(t, now_ms);
    if let Some(a) = v.get_mut("items").and_then(Value::as_array_mut) {
        a.retain(|i| {
            !i.get("id")
                .and_then(Value::as_str)
                .is_some_and(|id| items.contains(id))
        });
    }
    if let Some(a) = v.get_mut("lists").and_then(Value::as_array_mut) {
        a.retain(|l| {
            !l.get("name")
                .and_then(Value::as_str)
                .is_some_and(|n| lists.contains(n) && t.store.list(n).is_none())
        });
    }
    let said = todo::data::import(&mut t.store, v.to_string().as_bytes(), now_ms, zone)
        .map_err(|e| e.words())?;
    bin_back(t, &v, now_ms);
    Ok(said)
}

/// Puts a file's bin entries back in the bin with the time each was deleted: never live, never twice (one with the
/// same id in the bin, or whose to-dos or list are live here, stays out), and not once it has waited 30 days. How
/// many.
fn bin_back(t: &mut Todo, file: &Value, now_ms: i64) -> usize {
    let Some(b) = file.get("bin").filter(|_| t.shared.use_bin) else {
        return 0;
    };
    let mut n = 0;
    for e in takeover::read_bin(&b.to_string()).unwrap_or_default() {
        let here = t.bin.iter().any(|h| h.id == e.id);
        let live = todo::bin::BinCopy::from_text(&e.data, now_ms).is_some_and(|c| {
            c.items.iter().any(|i| t.store.item(&i.id).is_some())
                || c.list
                    .is_some_and(|l| !l.key.is_empty() && t.store.list_by_key(&l.key).is_some())
        });
        let ours = e.kind == todo::bin::BIN_LIST || e.kind == todo::bin::BIN_ITEM;
        if here || live || !ours || now_ms - e.at >= 30 * 86_400_000 {
            continue;
        }
        t.bin.push(e);
        n += 1;
    }
    t.bin.sort_by_key(|e| std::cmp::Reverse(e.at));
    n
}

/// Notes how a backup went: its time, or its problem.
pub fn noted(t: &mut Todo, made: &Result<(), String>, now_ms: i64) {
    match made {
        Ok(()) => {
            let _ = t.settings.set("last", &json!(now_ms));
            let _ = t.settings.set("problem", &json!(""));
        }
        Err(e) => {
            let _ = t.settings.set("problem", &json!(e));
        }
    }
}

/// The Backups page (Plenty Core's).
pub fn backups_page(
    t: &Todo,
    password: bool,
    joined: bool,
    now_ms: i64,
    folder_name: Option<String>,
) -> plenty_ui::settings::Page {
    let problem = t.settings.text("problem");
    let mut p = plenty_ui::settings::backups(&plenty_ui::settings::Backups {
        folder: folder_name,
        every: t.own.backup_every.clone(),
        password,
        joined,
        to_connect: t.settings.bool("to_connect"),
        last: t.settings.int("last"),
        now: now_ms,
        problem: (!problem.is_empty()).then_some(problem),
        keep: keep(t),
    });
    // Restore from a backup, with 0.20.4's words
    p.sections.push(plenty_ui::settings::make::section(
        None,
        vec![plenty_ui::settings::make::action(
            &w("tb_restore"),
            Some(&w("tb_restore_info")),
            "td_restore",
            None,
            false,
        )],
    ));
    p
}

/// A picked folder's name from its address (`…/tree/primary%3ADocuments%2FBackups` is "Backups").
pub fn folder_name(tree: &str) -> String {
    let id = tree.rsplit('/').next().unwrap_or(tree);
    let id = id
        .replace("%3A", ":")
        .replace("%2F", "/")
        .replace("%20", " ");
    let name = id.rsplit(['/', ':']).find(|s| !s.is_empty()).unwrap_or("");
    if name.is_empty() || name == "primary" {
        "Phone storage".into()
    } else {
        name.to_string()
    }
}

/// What's stored, for its dialog: lists, to-dos, the bin.
pub fn whats_stored(t: &Todo) -> String {
    let lists = t.store.lists();
    let shopping = lists.iter().filter(|l| l.is_shopping()).count();
    let items = t.store.items(None);
    let done = items.iter().filter(|i| i.done).count();
    format!(
        "{} lists ({} shopping)\n{} to-dos ({} done)\n{} in the recycle bin\n{} reminders and repeats set",
        lists.len(),
        shopping,
        items.len(),
        done,
        t.bin.len(),
        items.iter().filter(|i| i.remind && i.due.is_some()).count()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::MONDAY_8AM;

    fn at() -> jiff::civil::DateTime {
        jiff::civil::date(2026, 12, 14).at(9, 30, 0, 0)
    }

    #[test]
    fn export_everything_comes_back() {
        let zone = jiff::tz::TimeZone::UTC;
        let mut t = Todo::default();
        t.store.add_item("To do", "Bins", true, MONDAY_8AM);
        t.settings.set("look", &json!("planner")).unwrap();
        t.shared.choices.bold = true;
        let (name, _, bytes) = export(&t, Format::Plenty, true, true, at(), MONDAY_8AM).unwrap();
        assert!(name.ends_with(".plenty"));
        assert_eq!(holds(&bytes), (true, true));
        let mut back = Todo::default();
        let said = import(&mut back, &bytes, true, true, MONDAY_8AM, &zone).unwrap();
        assert!(said.contains("Added 1 to-dos"), "{said}");
        assert_eq!(back.settings.text("look"), "planner");
        assert!(back.shared.choices.bold);
        // only the data ticked: the settings stay
        let mut only = Todo::default();
        import(&mut only, &bytes, true, false, MONDAY_8AM, &zone).unwrap();
        assert_eq!(only.settings.text("look"), "sticky");
    }

    #[test]
    fn the_bin_goes_in_the_backup_and_comes_back_to_the_bin() {
        let zone = jiff::tz::TimeZone::UTC;
        let mut t = Todo::default();
        t.store.add_item("To do", "Bins", true, MONDAY_8AM);
        let milk = t.store.add_item("To do", "Milk", true, MONDAY_8AM);
        let e = t.store.delete(&milk.id, MONDAY_8AM + 1000).unwrap();
        let id = t.to_bin(e, MONDAY_8AM + 1000).unwrap();
        let (_, bytes) = backup(&t, at());
        let mut back = Todo::default();
        import(&mut back, &bytes, true, false, MONDAY_8AM + 2000, &zone).unwrap();
        let live: Vec<String> = back
            .store
            .items(None)
            .into_iter()
            .map(|i| i.title)
            .collect();
        assert_eq!(live, vec!["Bins".to_string()], "the binned one isn't live");
        assert_eq!(back.bin.len(), 1, "back in the bin");
        assert_eq!(back.bin[0].id, id);
        assert_eq!(
            back.bin[0].at,
            MONDAY_8AM + 1000,
            "with the time it was deleted"
        );
        import(&mut back, &bytes, true, false, MONDAY_8AM + 3000, &zone).unwrap();
        assert_eq!(back.store.items(None).len(), 1);
        assert_eq!(back.bin.len(), 1, "never twice");
        // a month on, it stays out
        let mut late = Todo::default();
        import(
            &mut late,
            &bytes,
            true,
            false,
            MONDAY_8AM + 1000 + 30 * 86_400_000,
            &zone,
        )
        .unwrap();
        assert!(late.bin.is_empty());
    }

    #[test]
    fn the_plain_file_is_0204s() {
        let mut t = Todo::default();
        t.store.add_item("To do", "Bins", true, MONDAY_8AM);
        let (name, mime, bytes) =
            export(&t, Format::Plenty, true, false, at(), MONDAY_8AM).unwrap();
        assert_eq!(name, "plenty-to-do-2026-12-14-0930.json");
        assert_eq!(mime, "application/json");
        assert_eq!(bytes, t.store.export_text().into_bytes());
        let (name, _, _) = export(&t, Format::Ics, true, false, at(), MONDAY_8AM).unwrap();
        assert!(name.ends_with(".ics"));
        assert!(export(&t, Format::Ics, false, false, at(), MONDAY_8AM).is_none());
    }

    #[test]
    fn backups_follow_plenty_core() {
        let mut t = Todo::default();
        assert!(!due(&t, false, MONDAY_8AM));
        set_every(&mut t, "DAILY");
        assert!(t.settings.bool("daily"));
        assert_eq!(keep(&t), 7);
        t.settings
            .set("folder", &json!("content://x/tree/primary%3AB"))
            .unwrap();
        assert!(due(&t, false, MONDAY_8AM));
        noted(&mut t, &Ok(()), MONDAY_8AM);
        assert!(!due(&t, false, MONDAY_8AM + 1000));
        set_every(&mut t, "WEEKLY");
        assert_eq!(keep(&t), 4);
        assert_eq!(
            folder_name("content://x/tree/primary%3ADocuments%2FBackups"),
            "Backups"
        );
    }

    #[test]
    fn rubbish_is_words() {
        let mut t = Todo::default();
        assert!(import(
            &mut t,
            b"\xff\x00junk",
            true,
            true,
            0,
            &jiff::tz::TimeZone::UTC
        )
        .is_err());
    }
}
