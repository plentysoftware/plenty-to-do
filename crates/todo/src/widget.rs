//! The home-screen widgets' content (new in the rewrite, handover §6.1); the shell draws them. Today widget: a
//! header "Today" · "Monday 14 December · 3 to do", overdue and today's open to-dos, then today's ticked ones. List
//! widget: a list's name, "9 to do" and its open to-dos. View-only lists show but can't be ticked. Each widget's
//! list is this phone's own and never exported.

use jiff::tz::TimeZone;

use crate::access::{can_change, Me};
use crate::due::{date_of, long_date};
use crate::record::TodoItem;
use crate::store::Store;
use crate::words::{count, fill, w};

/// One row in a widget.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// The to-do.
    pub item: TodoItem,
    /// Its tick works (not on a view-only list).
    pub can_tick: bool,
}

/// A widget's content.
#[derive(Debug, Clone, PartialEq)]
pub struct Widget {
    /// "Today", or the list's name.
    pub title: String,
    /// "Monday 14 December · 3 to do", or "9 to do".
    pub line: String,
    /// The rows: open ones first, then ticked ones (Today only).
    pub rows: Vec<Row>,
    /// "Nothing due today." when there's nothing.
    pub empty: Option<String>,
}

fn row(store: &Store, item: TodoItem, me: &Me) -> Row {
    let list = store.list(&item.list);
    Row {
        can_tick: can_change(list.as_ref(), me),
        item,
    }
}

/// The Today widget.
pub fn today(store: &Store, me: &Me, now_ms: i64, tz: &TimeZone) -> Widget {
    let v = crate::views::today(store, "", now_ms, tz);
    let open: Vec<TodoItem> = v
        .overdue
        .into_iter()
        .chain(v.today.iter().filter(|i| !i.done).cloned())
        .collect();
    let done: Vec<TodoItem> = v.today.into_iter().filter(|i| i.done).collect();
    let line = fill(
        "td_widget_today_line",
        &[
            &long_date(date_of(now_ms, tz)),
            &count("td_to_do_count", open.len() as i64),
        ],
    );
    let rows: Vec<Row> = open
        .into_iter()
        .chain(done)
        .map(|i| row(store, i, me))
        .collect();
    Widget {
        title: w("td_today"),
        line,
        empty: rows.is_empty().then(|| w("td_widget_nothing_today")),
        rows,
    }
}

/// A list widget, for the list picked when it was added (`None` when that list has gone).
pub fn list(store: &Store, name: &str, me: &Me) -> Option<Widget> {
    let l = store.list(name)?;
    let open: Vec<TodoItem> = store
        .items(Some(name))
        .into_iter()
        .filter(|i| !i.done)
        .collect();
    Some(Widget {
        title: l.name.clone(),
        line: count("td_to_do_count", open.len() as i64),
        empty: open.is_empty().then(|| w("td_all_done")),
        rows: open.into_iter().map(|i| row(store, i, me)).collect(),
    })
}

/// "2 lists moved to the bin" (with Undo) after Delete while selecting.
pub fn deleted_words(n: usize) -> String {
    count("td_lists_binned", n as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::due::tests::{ms, tz};
    use crate::record::{TodoList, HOUSEHOLD};

    #[test]
    fn the_widgets() {
        let bne = tz("Australia/Brisbane");
        let now = ms(&bne, 2026, 12, 14, 9, 0);
        let me = Me::default();
        let mut s = Store::fresh();
        assert_eq!(
            today(&s, &me, now, &bne).empty.as_deref(),
            Some("Nothing due today.")
        );
        let mut a = s.add_item("To do", "Bins", true, now);
        a.due_date = Some("2026-12-14".into());
        s.update(a, now, &bne);
        let mut b = s.add_item("To do", "Rent", true, now);
        b.due_date = Some("2026-12-14".into());
        b.done = true;
        s.update(b, now, &bne);
        let mut house = TodoList::new("House");
        house.owner = Some(HOUSEHOLD.into());
        house.share = "household:view".into();
        s.add_list(house);
        let mut c = s.add_item("House", "Gate", true, now);
        c.due_date = Some("2026-12-10".into());
        s.update(c, now, &bne);
        let wd = today(&s, &me, now, &bne);
        assert_eq!(wd.line, "Monday 14 December · 2 to do");
        let titles: Vec<(&str, bool)> = wd
            .rows
            .iter()
            .map(|r| (r.item.title.as_str(), r.can_tick))
            .collect();
        assert_eq!(titles, [("Gate", false), ("Bins", true), ("Rent", true)]);
        let lw = list(&s, "To do", &me).unwrap();
        assert_eq!(
            (lw.title.as_str(), lw.line.as_str(), lw.rows.len()),
            ("To do", "1 to do", 1)
        );
        assert!(list(&s, "Gone", &me).is_none());
        assert_eq!(deleted_words(2), "2 lists moved to the bin");
        assert_eq!(deleted_words(1), "1 list moved to the bin");
    }
}
