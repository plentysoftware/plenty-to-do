//! What's due today, for other Plenty apps (0.20.4's `TodoToday`): Plenty Clock reads it aloud in its morning
//! read-out through the signature-protected `content://org.plentysoftware.todo.today/due`. One row per to-do not
//! done and due today or late, soonest first, at most 50; shopping lists and archived lists left out, and nothing
//! at all when "Share what's due today" is off. Plenty Core's shell serves the rows; the authority, permission and
//! columns stay exactly as they are.

use jiff::tz::TimeZone;

use crate::due::{due_at, end_of_day};
use crate::store::Store;

/// The provider's authority.
pub const AUTHORITY: &str = "org.plentysoftware.todo.today";
/// Its one path.
pub const PATH: &str = "due";
/// The permission (protection level signature) that guards it.
pub const PERMISSION: &str = "org.plentysoftware.permission.SHARE_TODAY";
/// Its type.
pub const MIME: &str = "vnd.android.cursor.dir/vnd.org.plentysoftware.todo.due";
/// Its columns, in order.
pub const COLUMNS: [&str; 4] = ["title", "list", "due", "has_time"];
/// The most rows given.
pub const MAX: usize = 50;

/// One row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The to-do's title.
    pub title: String,
    /// Its list's name (without this phone's suffix).
    pub list: String,
    /// When it's due (ms; a day's start for one with no time).
    pub due: i64,
    /// It has a time (column value 1), not just a day (0).
    pub has_time: bool,
}

/// The rows, or none when sharing is off.
pub fn rows(store: &Store, sharing: bool, now_ms: i64, tz: &TimeZone) -> Vec<Row> {
    if !sharing {
        return Vec::new();
    }
    let end = end_of_day(now_ms, tz);
    let lists = store.lists();
    let mut due: Vec<(Row, i64)> = store
        .items(None)
        .into_iter()
        .filter(|i| !i.done)
        .filter(|i| {
            lists
                .iter()
                .find(|l| l.name == i.list)
                .is_none_or(|l| !l.is_shopping() && !l.archived)
        })
        .filter_map(|i| {
            let at = due_at(&i, tz).filter(|a| *a <= end)?;
            let list = lists
                .iter()
                .find(|l| l.name == i.list)
                .map(|l| l.plain_name().to_string())
                .unwrap_or_else(|| i.list.clone());
            Some((
                Row {
                    title: i.title.clone(),
                    list,
                    due: at,
                    has_time: i.due_date.is_none(),
                },
                at,
            ))
        })
        .collect();
    due.sort_by_key(|(_, at)| *at);
    due.into_iter().take(MAX).map(|(r, _)| r).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::due::tests::{ms, tz};
    use crate::due::{day_string, start_of_day};
    use crate::record::{TodoList, KIND_SHOPPING};

    #[test]
    fn due_today_for_plenty_clock() {
        let bne = tz("Australia/Brisbane");
        let now = ms(&bne, 2026, 12, 14, 9, 0);
        let today = start_of_day(now, &bne);
        let mut s = Store::fresh();
        let mut shop = TodoList::new("Shop");
        shop.kind = KIND_SHOPPING.into();
        s.add_list(shop);
        fn add(
            s: &mut Store,
            list: &str,
            title: &str,
            now: i64,
            tz: &TimeZone,
            f: &dyn Fn(&mut crate::record::TodoItem),
        ) {
            let mut i = s.add_item(list, title, true, now);
            f(&mut i);
            s.update(i, now, tz);
        }
        add(&mut s, "To do", "Later today", now, &bne, &|i| {
            i.due = Some(end_of_day(now, &bne) - 60_000)
        });
        add(&mut s, "To do", "Yesterday", now, &bne, &|i| {
            i.due = Some(today - 3_600_000)
        });
        add(&mut s, "To do", "All day", now, &bne, &|i| {
            i.due_date = Some(day_string(today, &bne))
        });
        add(&mut s, "To do", "Tomorrow", now, &bne, &|i| {
            i.due_date = Some(day_string(today + 36 * 3_600_000, &bne))
        });
        add(&mut s, "To do", "Done", now, &bne, &|i| {
            i.due = Some(today + 60_000);
            i.done = true;
        });
        add(&mut s, "To do", "No date", now, &bne, &|_| {});
        add(&mut s, "Shop", "Milk", now, &bne, &|i| {
            i.due = Some(today + 60_000)
        });
        let r = rows(&s, true, now, &bne);
        let titles: Vec<&str> = r.iter().map(|r| r.title.as_str()).collect();
        assert_eq!(titles, ["Yesterday", "All day", "Later today"]);
        assert_eq!(
            r.iter().map(|r| r.has_time).collect::<Vec<_>>(),
            [true, false, true]
        );
        assert_eq!(r[0].list, "To do");
        assert!(rows(&s, false, now, &bne).is_empty());
        for n in 0..60 {
            add(&mut s, "To do", &format!("Old {n}"), now, &bne, &|i| {
                i.due = Some(today - 86_400_000 - n)
            });
        }
        assert_eq!(rows(&s, true, now, &bne).len(), MAX);
    }
}
