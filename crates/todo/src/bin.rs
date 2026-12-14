//! The recycle bin's entries for To Do, as 0.20.4 made them (`PlentyBin.put` in `TodoStore.kt`), so old entries
//! can still be brought back: kind `todo_list` (a list with its to-dos) or `todo` (one to-do, or the ticked ones a
//! Clear done ones took away), each holding `{"list": …, "items": […]}` written the way 0.20.4 wrote it.

use serde_json::{Map, Value};

use crate::json::kotlin_text;
use crate::record::{TodoItem, TodoList};
use crate::words::count;

/// A deleted list with its to-dos.
pub const BIN_LIST: &str = "todo_list";
/// A deleted to-do, or cleared done ones.
pub const BIN_ITEM: &str = "todo";
/// How long the bin keeps things (days).
pub const KEEP_DAYS: i64 = 30;

/// One entry for Plenty Core's bin.
#[derive(Debug, Clone, PartialEq)]
pub struct BinEntry {
    /// [`BIN_LIST`] or [`BIN_ITEM`].
    pub kind: &'static str,
    /// What the bin shows first: the list's name, the to-do's title, or "3 ticked to-dos".
    pub name: String,
    /// The line under it: "4 to-dos", or the list's name.
    pub detail: String,
    /// What's kept ([`BinCopy::to_text`]).
    pub data: String,
}

/// What a bin entry keeps (0.20.4's `BinCopy`).
#[derive(Debug, Clone, PartialEq)]
pub struct BinCopy {
    /// The list, for a deleted list.
    pub list: Option<TodoList>,
    /// The to-dos.
    pub items: Vec<TodoItem>,
}

impl BinCopy {
    /// Written as 0.20.4 wrote it.
    pub fn to_text(&self) -> String {
        let mut o = Map::new();
        o.insert(
            "list".into(),
            self.list
                .as_ref()
                .map(|l| l.to_file_json(false))
                .unwrap_or(Value::Null),
        );
        o.insert(
            "items".into(),
            Value::Array(self.items.iter().map(|i| i.to_file_json(false)).collect()),
        );
        kotlin_text(&Value::Object(o))
    }

    /// Read back (anything unreadable is `None`: nothing to bring back).
    pub fn from_text(text: &str, now_ms: i64) -> Option<BinCopy> {
        let v: Value = serde_json::from_str(text).ok()?;
        let o = v.as_object()?;
        let list = o.get("list").and_then(TodoList::from_file_json);
        let items = o
            .get("items")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|i| TodoItem::from_file_json(i, now_ms))
                    .collect()
            })
            .unwrap_or_default();
        Some(BinCopy { list, items })
    }
}

/// The entry for a deleted list and its to-dos.
pub fn list_entry(list: &TodoList, items: Vec<TodoItem>) -> BinEntry {
    let detail = count("td_bin_items", items.len() as i64);
    BinEntry {
        kind: BIN_LIST,
        name: list.name.clone(),
        detail,
        data: BinCopy {
            list: Some(list.clone()),
            items,
        }
        .to_text(),
    }
}

/// The entry for one deleted to-do.
pub fn item_entry(item: &TodoItem) -> BinEntry {
    BinEntry {
        kind: BIN_ITEM,
        name: item.title.clone(),
        detail: item.list.clone(),
        data: BinCopy {
            list: None,
            items: vec![item.clone()],
        }
        .to_text(),
    }
}

/// The entry for the done ones Clear done ones took from `list`.
pub fn done_entry(list: &str, done: Vec<TodoItem>) -> BinEntry {
    BinEntry {
        kind: BIN_ITEM,
        name: count("td_bin_done", done.len() as i64),
        detail: list.to_string(),
        data: BinCopy {
            list: None,
            items: done,
        }
        .to_text(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_as_0_20_4_made_them() {
        let l = TodoList::new("House");
        let mut i = TodoItem::new("House", "Bins", 1);
        i.id = "t_1".into();
        let e = list_entry(&l, vec![i.clone()]);
        assert_eq!(
            (e.kind, e.name.as_str(), e.detail.as_str()),
            ("todo_list", "House", "1 to-do")
        );
        assert!(e.data.starts_with(r#"{"list":{"name":"House","color":0,"#));
        let back = BinCopy::from_text(&e.data, 0).unwrap();
        assert_eq!(back.list.unwrap().name, "House");
        assert_eq!(back.items, vec![i.clone()]);
        let e = item_entry(&i);
        assert_eq!(
            (e.kind, e.name.as_str(), e.detail.as_str()),
            ("todo", "Bins", "House")
        );
        assert!(e.data.starts_with(r#"{"list":null,"items":[{"id":"t_1""#));
        let e = done_entry("House", vec![i.clone(), i]);
        assert_eq!(e.name, "2 ticked to-dos");
        assert_eq!(BinCopy::from_text("nonsense", 0), None);
        assert_eq!(
            BinCopy::from_text("{}", 0),
            Some(BinCopy {
                list: None,
                items: vec![]
            })
        );
    }
}
