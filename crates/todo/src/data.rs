//! Your data for To Do: export and import, both ways (0.20.4's `TodoData` and `TodoBackup`).
//!
//! - **The app's own file** `plenty-to-do-YYYY-MM-DD-HHmm.json`: byte for byte 0.20.4's `exportJson` (the same as
//!   a backup). Old files come in here, and files from here go into 0.20.4. Bringing one in adds what you don't
//!   have and removes nothing.
//! - **Calendar (.ics)** and **Markdown (.md)**, new in the rewrite: lists matched by name, otherwise made.
//! - **Text** from Send once or Share as text comes in as a new list.
//!
//! Files over 5 MB are refused in plain words; a bad file never crashes.

use jiff::civil::DateTime;
use jiff::tz::TimeZone;

use crate::record::TodoList;
use crate::store::{same_name, Store};
use crate::words::{count, fill, w};

/// The biggest file looked at.
pub const MAX_IMPORT_BYTES: usize = 5 * 1024 * 1024;
/// Backups and exports start with this.
pub const FILE_PREFIX: &str = "plenty-to-do-";

/// A file to export.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// The app's own file (also a backup).
    Plenty,
    /// A calendar file.
    Ics,
    /// Markdown.
    Markdown,
}

impl Format {
    /// Its file name's ending.
    pub fn extension(self) -> &'static str {
        match self {
            Format::Plenty => "json",
            Format::Ics => "ics",
            Format::Markdown => "md",
        }
    }

    /// Its media type.
    pub fn mime(self) -> &'static str {
        match self {
            Format::Plenty => "application/json",
            Format::Ics => "text/calendar",
            Format::Markdown => "text/markdown",
        }
    }

    /// Its words in Choose what to export.
    pub fn words(self) -> String {
        w(match self {
            Format::Plenty => "td_format_plenty",
            Format::Ics => "td_format_ics",
            Format::Markdown => "td_format_md",
        })
    }
}

/// An export: its file name, type and what's in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Export {
    /// `plenty-to-do-2026-12-14-0930.json`
    pub file_name: String,
    /// Its media type.
    pub mime: &'static str,
    /// What's in it.
    pub text: String,
}

/// The file name for an export or backup made at `at` (the phone's local time).
pub fn file_name(at: DateTime, format: Format) -> String {
    format!(
        "{FILE_PREFIX}{:04}-{:02}-{:02}-{:02}{:02}.{}",
        at.year(),
        at.month(),
        at.day(),
        at.hour(),
        at.minute(),
        format.extension()
    )
}

/// An export made at `at`.
pub fn export(store: &Store, format: Format, at: DateTime) -> Export {
    let text = match format {
        Format::Plenty => store.export_text(),
        Format::Ics => crate::ics::export(store),
        Format::Markdown => crate::markdown::export(store),
    };
    Export {
        file_name: file_name(at, format),
        mime: format.mime(),
        text,
    }
}

/// The backups in a folder to remove: all but the newest `keep` of To Do's (by name). `keep` is Plenty Core's
/// (`plenty_backup::schedule::default_keep`: 7 for once a day, 4 for once a week, or the person's choice).
pub fn backups_to_remove(names: &[String], keep: usize) -> Vec<String> {
    let mut ours: Vec<&String> = names
        .iter()
        .filter(|n| n.starts_with(FILE_PREFIX))
        .collect();
    ours.sort();
    ours.reverse();
    ours.into_iter().skip(keep).cloned().collect()
}

/// Why a file couldn't be brought in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportError {
    /// Not a file To Do can read: "That file isn't a Plenty To Do backup."
    NotBackup,
    /// Over 5 MB.
    TooBig,
}

impl ImportError {
    /// In plain words.
    pub fn words(self) -> String {
        match self {
            ImportError::NotBackup => w("tb_not_backup"),
            ImportError::TooBig => w("td_import_too_big"),
        }
    }
}

/// A to-do read from a calendar file or Markdown.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ImportTodo {
    /// What needs doing.
    pub title: String,
    /// Ticked.
    pub done: bool,
    /// Notes.
    pub notes: Option<String>,
    /// When it's due (ms).
    pub due: Option<i64>,
    /// The day it's due with no time.
    pub due_date: Option<String>,
    /// Its repeat key.
    pub repeat: Option<String>,
    /// Its id in the file (a calendar's `UID`), kept when it's a safe one not already here.
    pub id: Option<String>,
}

/// To-dos for one list, by its name.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ImportGroup {
    /// The list's name (matched whatever its case).
    pub name: String,
    /// Its to-dos, in order.
    pub items: Vec<ImportTodo>,
}

/// What adding groups did.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Added {
    /// Lists made.
    pub new_lists: Vec<String>,
    /// To-dos added.
    pub todos: usize,
    /// Events left out (calendar files).
    pub skipped: usize,
}

impl Added {
    /// "Added the list Garden with 4 to-dos" (one new list holding them all), else "Added 12 to-dos"; and how many
    /// events were left out.
    pub fn words(&self) -> String {
        let main = match self.new_lists.as_slice() {
            [one] => fill("td_imported_list", &[one, &self.todos.to_string()]),
            _ => fill("td_imported", &[&self.todos.to_string()]),
        };
        if self.skipped > 0 {
            format!(
                "{main}. {}",
                count("td_import_skipped", self.skipped as i64)
            )
        } else {
            main
        }
    }
}

fn safe_id(id: &str) -> bool {
    !id.is_empty() && id.chars().count() <= 64 && !id.chars().any(char::is_control)
}

/// Adds read to-dos: each into the list of its name (whatever the case), or a new list; at the bottom, in order.
/// Nothing is removed.
pub fn add_groups(store: &mut Store, groups: Vec<ImportGroup>, now_ms: i64) -> Added {
    let mut added = Added::default();
    for g in groups {
        let name = g.name.trim();
        if name.is_empty() || name.starts_with('\u{0}') || g.items.is_empty() {
            continue;
        }
        let here = store
            .lists()
            .into_iter()
            .find(|l| same_name(&l.name, name))
            .map(|l| l.name);
        let list = match here {
            Some(n) => n,
            None => {
                store.add_list(TodoList::new(name));
                added.new_lists.push(name.to_string());
                name.to_string()
            }
        };
        for t in g.items {
            let mut item = store.add_item(&list, &t.title, false, now_ms);
            let id = item.id.clone();
            if let Some(uid) = t.id.filter(|u| safe_id(u) && store.raw_item(u).is_none()) {
                item.id = uid;
            }
            item.done = t.done;
            item.notes = t.notes;
            item.due = t.due;
            item.due_date = t.due_date;
            item.repeat = if item.due.is_some() { t.repeat } else { None };
            if let Some(slot) = store.items.iter_mut().find(|i| i.id == id) {
                *slot = item;
            }
            added.todos += 1;
        }
    }
    added
}

/// Brings in any file Choose what to import takes, and says what it did ("Added 12 to-dos"). `bytes` are the
/// file's; `existing` is changed in place.
pub fn import(
    store: &mut Store,
    bytes: &[u8],
    now_ms: i64,
    tz: &TimeZone,
) -> Result<String, ImportError> {
    if bytes.len() > MAX_IMPORT_BYTES {
        return Err(ImportError::TooBig);
    }
    let text = String::from_utf8_lossy(bytes);
    let text = text.trim_start_matches('\u{feff}');
    let start = text.trim_start();
    if start.starts_with('{') {
        let v: serde_json::Value =
            serde_json::from_str(text).map_err(|_| ImportError::NotBackup)?;
        let o = v.as_object().ok_or(ImportError::NotBackup)?;
        if !o.contains_key("lists") && !o.contains_key("items") {
            return Err(ImportError::NotBackup);
        }
        let file = Store::read(text, now_ms).map_err(|_| ImportError::NotBackup)?;
        let before = store.items(None).len();
        store.import_store(&file, now_ms);
        let n = store.items(None).len().saturating_sub(before);
        return Ok(fill("td_imported", &[&n.to_string()]));
    }
    if let Some(cal) = crate::ics::read(text, tz) {
        let mut added = add_groups(store, cal.groups, now_ms);
        added.skipped = cal.skipped;
        return Ok(added.words());
    }
    if text.lines().any(|l| l.trim_start().starts_with("# ")) {
        if let Some(groups) = crate::markdown::read(text) {
            return Ok(add_groups(store, groups, now_ms).words());
        }
    }
    crate::text::import_text(store, text, now_ms, tz).ok_or(ImportError::NotBackup)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_797_206_400_000;

    #[test]
    fn file_names_and_backups_kept() {
        let at = jiff::civil::date(2026, 12, 4).at(9, 5, 0, 0);
        assert_eq!(
            file_name(at, Format::Plenty),
            "plenty-to-do-2026-12-04-0905.json"
        );
        assert_eq!(
            file_name(at, Format::Ics),
            "plenty-to-do-2026-12-04-0905.ics"
        );
        assert_eq!(
            export(&Store::fresh(), Format::Markdown, at).mime,
            "text/markdown"
        );
        let names: Vec<String> = (1..=11)
            .map(|d| format!("plenty-to-do-2026-12-{d:02}-0900.json"))
            .chain(["other.json".to_string()])
            .collect();
        assert_eq!(
            backups_to_remove(&names, 8),
            [
                "plenty-to-do-2026-12-03-0900.json",
                "plenty-to-do-2026-12-02-0900.json",
                "plenty-to-do-2026-12-01-0900.json"
            ]
        );
    }

    #[test]
    fn refuses_what_isnt_a_to_do_file() {
        let tz = TimeZone::UTC;
        for bad in [
            &b"{not json"[..],
            b"{\"app\":\"clock\",\"items\":3}x",
            b"{\"app\":\"clock\"}",
            b"",
            b"\xff\xfe",
            b"hello",
        ] {
            let mut s = Store::fresh();
            assert_eq!(
                import(&mut s, bad, NOW, &tz),
                Err(ImportError::NotBackup),
                "{bad:?}"
            );
        }
        let big = vec![b' '; MAX_IMPORT_BYTES + 1];
        assert_eq!(
            import(&mut Store::fresh(), &big, NOW, &tz),
            Err(ImportError::TooBig)
        );
        assert_eq!(
            ImportError::NotBackup.words(),
            "That file isn't a Plenty To Do backup."
        );
        assert_eq!(
            ImportError::TooBig.words(),
            "That file is too big to bring in. Files up to 5 MB can come in."
        );
    }

    #[test]
    fn every_kind_of_file_comes_in() {
        let tz = TimeZone::UTC;
        let mut s = Store::fresh();
        let mut other = Store::fresh();
        other.add_item("To do", "From a backup", true, NOW);
        let words = import(&mut s, other.export_text().as_bytes(), NOW, &tz).unwrap();
        assert_eq!(words, "Added 1 to-dos");
        let words = import(
            &mut s,
            "\u{feff}# Garden\n- [ ] Mow\n- [x] Weed\n".as_bytes(),
            NOW,
            &tz,
        )
        .unwrap();
        assert_eq!(words, "Added the list Garden with 2 to-dos");
        let words = import(
            &mut s,
            b"# garden\n- [ ] Prune\n# To do\n- [ ] One more\n",
            NOW,
            &tz,
        )
        .unwrap();
        assert_eq!(words, "Added 2 to-dos");
        assert_eq!(s.items(Some("Garden")).len(), 3);
        let cal = "BEGIN:VCALENDAR\nBEGIN:VEVENT\nEND:VEVENT\nBEGIN:VTODO\nUID:x1\nSUMMARY:Vet\nCATEGORIES:Pets\nEND:VTODO\nEND:VCALENDAR\n";
        let words = import(&mut s, cal.as_bytes(), NOW, &tz).unwrap();
        assert_eq!(
            words,
            "Added the list Pets with 1 to-dos. 1 event was left out: only to-dos come in."
        );
        assert!(s.item("x1").is_some());
        // the same file again: the id is taken, so it gets a new one
        import(&mut s, cal.as_bytes(), NOW, &tz).unwrap();
        assert_eq!(s.items(Some("Pets")).len(), 2);
        let words = import(&mut s, b"House\n[ ] Bins\n[x] Water", NOW, &tz).unwrap();
        assert_eq!(words, "Added the list House with 2 to-dos");
    }
}
