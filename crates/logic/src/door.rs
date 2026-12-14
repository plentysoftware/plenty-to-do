//! The today door Plenty Clock reads (`content://org.plentysoftware.todo.today/due`, signature-protected): 0.20.4's
//! columns `title`, `list`, `due`, `has_time`, so Clock 0.20.4 reads it unchanged. Nothing at all when Share what's
//! due today is off (Privacy and security).

use plenty_shell::table::{Cell, Table};

use crate::keep::Todo;

/// The table for a path (`due`), or None for any other path.
pub fn table(t: &Todo, path: &str, now_ms: i64, zone: &jiff::tz::TimeZone) -> Option<Table> {
    if path.trim_matches('/') != todo::today::PATH {
        return None;
    }
    let mut table = Table::new(&todo::today::COLUMNS);
    for r in todo::today::rows(&t.store, t.settings.bool("share_today"), now_ms, zone) {
        let _ = table.row(vec![
            Cell::text(&r.title),
            Cell::text(&r.list),
            Cell::Int(r.due),
            Cell::Int(i64::from(r.has_time)),
        ]);
    }
    Some(table)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::MONDAY_8AM;

    #[test]
    fn whats_due_today_with_0204s_columns() {
        let zone = jiff::tz::TimeZone::get("Australia/Brisbane").unwrap();
        let mut t = Todo::default();
        let mut a = t.store.add_item("To do", "Bins", true, MONDAY_8AM);
        a.due = Some(MONDAY_8AM + 3_600_000);
        t.store.update(a, MONDAY_8AM, &zone);
        let tb = table(&t, "due", MONDAY_8AM, &zone).unwrap();
        assert_eq!(tb.columns(), ["title", "list", "due", "has_time"]);
        assert_eq!(tb.rows().len(), 1);
        assert!(table(&t, "other", MONDAY_8AM, &zone).is_none());
        t.settings
            .set("share_today", &serde_json::Value::Bool(false))
            .unwrap();
        assert!(table(&t, "due", MONDAY_8AM, &zone)
            .unwrap()
            .rows()
            .is_empty());
    }
}
