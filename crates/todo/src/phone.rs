//! Sync with another device and Sync through a folder (0.20.4's `TodoPhoneSync`): the same `todo` collection, a
//! list by its `key` and a to-do by its id, the same on both devices, so a list that reached both another way is
//! still one list. Reminders and repeats stay each phone's own. Plenty Core's `plenty-sync` carries the records;
//! this says which, and takes them in. It keeps working with a phone still on 0.20.4.
//!
//! Kept in step: your own lists. Not: lists kept on this phone only, Home Assistant's, the household's and other
//! people's (they come from Plenty Connect), and lists Plenty Connect already keeps in step on this phone.

use serde_json::{Map, Value};

use crate::bin::BinEntry;
use crate::due::parse_date;
use crate::json::{opt_bool, opt_f64, opt_i32, opt_i64, opt_string_only, take};
use crate::record::{phone_item_data, phone_list_data, Kind, TodoItem, TodoList, MAX_TITLE};
use crate::store::Store;
use crate::sync::Sends;

/// Whether a list is kept in step with your other device.
pub fn syncs(l: &TodoList, connect_keeps: bool) -> bool {
    !l.deleted
        && !l.key.is_empty()
        && l.owner.is_none()
        && !l.local
        && l.ha_list.is_none()
        && !(connect_keeps && l.server_id.is_some())
}

/// Every list kept here and the to-dos on them, by key and id, in order (lists first). Only what `sends` allows.
pub fn records(
    store: &Store,
    connect_keeps: bool,
    sends: &Sends,
) -> Vec<(String, Map<String, Value>)> {
    let lists: Vec<&TodoList> = store
        .kept_lists()
        .into_iter()
        .filter(|l| !l.key.is_empty() && syncs(l, connect_keeps) && sends.allows_list(l))
        .collect();
    let mut out: Vec<(String, Map<String, Value>)> = lists
        .iter()
        .map(|l| (l.key.clone(), phone_list_data(l)))
        .collect();
    for i in store.items(None) {
        if let Some(l) = lists.iter().find(|l| l.name == i.list) {
            out.push((i.id.clone(), phone_item_data(&i, l)));
        }
    }
    out
}

/// Whether a record from the other device is taken here: its list (by key) must be one kept in step.
pub fn include(
    store: &Store,
    data: &Map<String, Value>,
    connect_keeps: bool,
    sends: &Sends,
) -> bool {
    let key = if Kind::of(data) == Kind::List {
        opt_string_only(data, "key")
    } else {
        opt_string_only(data, "listId")
    };
    key.and_then(|k| store.list_by_key(&k))
        .is_some_and(|l| syncs(l, connect_keeps) && sends.allows_list(l))
}

fn ok_key(k: &str) -> bool {
    !k.trim().is_empty() && k.chars().count() <= 64
}

/// Takes in one record from the other device (`local_id`: its id here, if known). Returns its id here, or `None`
/// when it can't be kept.
pub fn write(
    store: &mut Store,
    local_id: Option<&str>,
    data: &Map<String, Value>,
    now_ms: i64,
) -> Option<String> {
    if Kind::of(data) == Kind::List {
        let key = local_id
            .map(str::to_string)
            .or_else(|| opt_string_only(data, "key").filter(|k| ok_key(k)))
            .unwrap_or_else(crate::ids::new_key);
        let name = opt_string_only(data, "name")?;
        return store.list_from_phone(
            &key,
            &name,
            opt_i32(data, "color").unwrap_or(0),
            opt_bool(data, "shopping") == Some(true),
            opt_bool(data, "pinned") == Some(true),
            opt_bool(data, "archived") == Some(true),
            now_ms,
        );
    }
    let list = opt_string_only(data, "listId").and_then(|k| store.list_by_key(&k).cloned())?;
    let title = take(&opt_string_only(data, "title")?, MAX_TITLE);
    let id = local_id
        .map(str::to_string)
        .or_else(|| {
            opt_string_only(data, "key").filter(|k| ok_key(k) && store.raw_item(k).is_none())
        })
        .unwrap_or_else(crate::ids::new_item_id);
    let mut item = TodoItem::new(
        &list.name,
        &title,
        opt_i64(data, "updated").unwrap_or(now_ms),
    );
    item.id = id.clone();
    item.done = opt_bool(data, "done") == Some(true);
    item.due = opt_i64(data, "due");
    item.due_date = opt_string_only(data, "dueDate").filter(|d| parse_date(d).is_some());
    item.notes = opt_string_only(data, "notes");
    item.order = opt_f64(data, "order").unwrap_or(0.0);
    store.item_from_phone(item);
    Some(id)
}

/// Deleted on the other device: to the bin, as a delete here (a list takes its to-dos with it).
pub fn delete(store: &mut Store, local_id: &str, now_ms: i64) -> Option<BinEntry> {
    if store.item(local_id).is_some() {
        return store.delete(local_id, now_ms);
    }
    let name = store.list_by_key(local_id).map(|l| l.name.clone())?;
    store.delete_list(&name, now_ms)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::HOUSEHOLD;
    use serde_json::json;

    const NOW: i64 = 1_797_206_400_000;

    fn copy(from: &Store, to: &mut Store) {
        for (id, data) in records(from, false, &Sends::default()) {
            let here = if Kind::of(&data) == Kind::List {
                to.list_by_key(&id).map(|l| l.key.clone())
            } else {
                to.raw_item(&id).map(|i| i.id.clone())
            };
            write(to, here.as_deref(), &data, NOW);
        }
    }

    #[test]
    fn lists_and_to_dos_go_across_and_read_back_the_same() {
        let mut a = Store::fresh();
        a.add_list(TodoList::new("House"));
        let mut bins = a.add_item("House", "Bins", true, NOW);
        bins.notes = Some("green".into());
        bins.due_date = Some("2026-12-14".into());
        bins.due = Some(5);
        a.update(bins.clone(), NOW, &jiff::tz::TimeZone::UTC);
        let mut b = Store::fresh();
        copy(&a, &mut b);
        // both made "To do": one list
        assert_eq!(b.lists().len(), 2);
        let got = b.item(&bins.id).unwrap();
        assert_eq!(
            (
                got.title.as_str(),
                got.notes.as_deref(),
                got.due_date.as_deref()
            ),
            ("Bins", Some("green"), Some("2026-12-14"))
        );
        assert_eq!(b.list("House").unwrap().key, a.list("House").unwrap().key);
        // and back again changes nothing
        let before = a.clone();
        copy(&b, &mut a);
        assert_eq!(a.lists().len(), before.lists().len());
        assert_eq!(a.items(None).len(), before.items(None).len());
    }

    #[test]
    fn what_goes_to_the_other_device() {
        let mut s = Store::fresh();
        let mut local = TodoList::new("Secret");
        local.local = true;
        s.add_list(local);
        let mut house = TodoList::new("Household");
        house.owner = Some(HOUSEHOLD.into());
        s.add_list(house);
        let mut ha = TodoList::new("HA");
        ha.ha_list = Some("todo.ha".into());
        s.add_list(ha);
        let mut connected = TodoList::new("On the server");
        connected.server_id = Some("list_1".into());
        s.add_list(connected);
        let names = |s: &Store, keeps: bool| -> Vec<String> {
            records(s, keeps, &Sends::default())
                .into_iter()
                .filter_map(|(_, d)| d.get("name").and_then(Value::as_str).map(str::to_string))
                .collect()
        };
        assert_eq!(names(&s, false), ["To do", "On the server"]);
        assert_eq!(names(&s, true), ["To do"]);
        // a to-do on a list this phone doesn't have is left out
        let mut other = Store::fresh();
        let data = json!({"key": "t_x", "listId": "l_nowhere", "title": "x"});
        assert_eq!(
            write(&mut other, None, data.as_object().unwrap(), NOW),
            None
        );
        assert!(!include(
            &other,
            data.as_object().unwrap(),
            false,
            &Sends::default()
        ));
        let key = other.lists[0].key.clone();
        let data = json!({"key": "t_x", "listId": key, "title": "x", "dueDate": "soon"});
        assert!(include(
            &other,
            data.as_object().unwrap(),
            false,
            &Sends::default()
        ));
        assert_eq!(
            write(&mut other, None, data.as_object().unwrap(), NOW).as_deref(),
            Some("t_x")
        );
        assert_eq!(other.item("t_x").unwrap().due_date, None);
        // a title that isn't text: not kept
        let bad = json!({"listId": key, "title": 5});
        assert_eq!(write(&mut other, None, bad.as_object().unwrap(), NOW), None);
    }

    #[test]
    fn deletes_go_to_the_bin() {
        let mut a = Store::fresh();
        a.add_list(TodoList::new("House"));
        let bins = a.add_item("House", "Bins", true, NOW);
        let key = a.list("House").unwrap().key;
        assert_eq!(delete(&mut a, &bins.id, NOW).unwrap().kind, "todo");
        assert!(a.item(&bins.id).is_none());
        assert_eq!(delete(&mut a, &key, NOW).unwrap().kind, "todo_list");
        assert!(a.list("House").is_none());
        assert!(delete(&mut a, "nothing", NOW).is_none());
    }
}
