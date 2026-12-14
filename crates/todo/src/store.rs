//! Every list and to-do, and the rules for changing them (0.20.4's `TodoStore`): read once, changed in memory,
//! written back whole after each change by Plenty Core's store (through a temporary file). Deleted to-dos and
//! lists are kept, marked deleted, until Plenty Connect has heard, then dropped.
//!
//! The rules kept from 0.20.4 (and the bugs it fixed): lists are known by name, unique on the phone whatever the
//! case; each list has its own `key`; the default list "To do" is made once; pins and Archived of your own lists
//! go to Plenty Connect, others' stay here; a refused change comes back from the server, never lost; leaving the
//! server remembers each list's record (`was`) so joining again takes it back without copies; a file that can't
//! be read is kept aside (`todo.json.unreadable-<time>`), never written over.

use std::collections::{HashMap, HashSet};

use jiff::tz::TimeZone;
use serde_json::{Map, Value};

use crate::bin::{self, BinCopy, BinEntry};
use crate::json::kotlin_text;
use crate::record::{
    TodoItem, TodoList, DEFAULT_LIST, GONE, HOUSEHOLD, KIND_SHOPPING, KIND_TODO, MAX_NAME, PRIVATE,
};

/// The store's file on the phone.
pub const FILE_NAME: &str = "todo.json";

/// The name a file that can't be read is kept under, beside the new one.
pub fn unreadable_name(now_ms: i64) -> String {
    format!("{FILE_NAME}.unreadable-{now_ms}")
}

/// Plenty Recipes' shopping items on a Home Assistant list: ids ending ".shop" and 16 hex letters.
pub fn is_recipes_shopping_id(id: &str) -> bool {
    match id.rfind(".shop") {
        Some(p) => {
            let rest = id.get(p + 5..).unwrap_or_default();
            rest.len() == 16
                && rest
                    .chars()
                    .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
        }
        None => false,
    }
}

/// Two names are the same list whatever their case ("groceries" and "Groceries").
pub fn same_name(a: &str, b: &str) -> bool {
    a == b || a.to_lowercase() == b.to_lowercase()
}

/// "Your phone is full, so your latest changes aren't saved yet. Free up some space and they will be." (the
/// store keeps changes in memory until a write fits).
pub fn phone_full_words() -> String {
    crate::words::w("td_phone_full")
}

/// The file couldn't be read: keep it aside as [`unreadable_name`] and start again with [`Store::fresh`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unreadable;

/// What changed from elsewhere in one round of syncing (for notifications).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Incoming {
    /// Lists someone else changed.
    pub changed_lists: HashSet<String>,
    /// Lists that turned up.
    pub new_lists: HashSet<String>,
}

/// Every list and to-do.
#[derive(Debug, Clone, PartialEq)]
pub struct Store {
    /// Every list, including deleted ones waiting for the server.
    pub lists: Vec<TodoList>,
    /// Every to-do, including deleted ones waiting for the server.
    pub items: Vec<TodoItem>,
    /// Plenty Connect: changes taken up to here.
    pub since: i64,
    /// When this phone last left Plenty Connect.
    pub left_at: i64,
}

fn max_order(lists: &[TodoList]) -> i64 {
    lists.iter().map(|l| l.order).max().unwrap_or(0)
}

fn cmp_f64(a: f64, b: f64) -> std::cmp::Ordering {
    a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
}

impl Default for Store {
    fn default() -> Self {
        Store::fresh()
    }
}

impl Store {
    /// A new phone: just the list "To do".
    pub fn fresh() -> Self {
        let mut s = Store {
            lists: vec![TodoList::new(DEFAULT_LIST)],
            items: Vec::new(),
            since: 0,
            left_at: 0,
        };
        s.with_keys();
        s
    }

    /// Nothing at all (for reading a file into).
    pub fn empty() -> Self {
        Store {
            lists: Vec::new(),
            items: Vec::new(),
            since: 0,
            left_at: 0,
        }
    }

    /// Reads the store's file (or a backup, or an export): `{"lists":[…],"items":[…],"since":…,"leftAt":…}`.
    /// Not JSON, or not an object: [`Unreadable`]. A list or to-do that can't be read is left out.
    pub fn read(text: &str, now_ms: i64) -> Result<Store, Unreadable> {
        let v: Value = serde_json::from_str(text).map_err(|_| Unreadable)?;
        let o = v.as_object().ok_or(Unreadable)?;
        let mut s = Store::from_object(o, now_ms);
        s.with_keys();
        Ok(s)
    }

    fn from_object(o: &Map<String, Value>, now_ms: i64) -> Store {
        let arr = |k: &str| {
            o.get(k)
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
        };
        Store {
            lists: arr("lists")
                .iter()
                .filter_map(TodoList::from_file_json)
                .collect(),
            items: arr("items")
                .iter()
                .filter_map(|i| TodoItem::from_file_json(i, now_ms))
                .collect(),
            since: crate::json::opt_i64(o, "since").unwrap_or(0),
            left_at: crate::json::opt_i64(o, "leftAt").unwrap_or(0),
        }
    }

    fn to_json(&self, extras: bool) -> Value {
        let mut o = Map::new();
        o.insert(
            "lists".into(),
            Value::Array(self.lists.iter().map(|l| l.to_file_json(extras)).collect()),
        );
        o.insert(
            "items".into(),
            Value::Array(self.items.iter().map(|i| i.to_file_json(extras)).collect()),
        );
        o.insert("since".into(), Value::from(self.since));
        o.insert("leftAt".into(), Value::from(self.left_at));
        Value::Object(o)
    }

    /// Everything, for backups and exports: byte for byte what 0.20.4's `exportJson` wrote.
    pub fn export_text(&self) -> String {
        kotlin_text(&self.to_json(false))
    }

    /// Everything, for the phone's own store: as [`Store::export_text`], with fields from elsewhere kept.
    pub fn store_text(&self) -> String {
        kotlin_text(&self.to_json(true))
    }

    /// Every list has a key of its own (lists that don't yet, or that share one, get a new one); a deleted list
    /// waiting for the server keeps its key but never takes it from a live one.
    fn with_keys(&mut self) {
        let mut seen: HashSet<String> = HashSet::new();
        for l in &mut self.lists {
            if !l.key.is_empty() && (l.deleted || seen.insert(l.key.clone())) {
                continue;
            }
            l.key = crate::ids::new_key();
            seen.insert(l.key.clone());
        }
    }

    // ------------------------------------------------------------------ reading

    /// Lists in order (Custom, then name), including lists that only exist because to-dos (from the server) are
    /// in them; deleted ones left out.
    pub fn lists(&self) -> Vec<TodoList> {
        let known: HashSet<&str> = self.lists.iter().map(|l| l.name.as_str()).collect();
        let mut out: Vec<TodoList> = self.lists.iter().filter(|l| !l.deleted).cloned().collect();
        let mut extra: Vec<String> = Vec::new();
        for i in self.items.iter().filter(|i| !i.deleted) {
            if !known.contains(i.list.as_str()) && !extra.contains(&i.list) {
                extra.push(i.list.clone());
            }
        }
        for n in extra {
            let mut l = TodoList::new(&n);
            l.share = HOUSEHOLD.into();
            out.push(l);
        }
        out.sort_by(|a, b| {
            a.order
                .cmp(&b.order)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        out
    }

    /// A list by its exact name.
    pub fn list(&self, name: &str) -> Option<TodoList> {
        self.lists().into_iter().find(|l| l.name == name)
    }

    /// To-dos not deleted (of one list, or all), open first, then in their order.
    pub fn items(&self, list: Option<&str>) -> Vec<TodoItem> {
        let mut out: Vec<TodoItem> = self
            .items
            .iter()
            .filter(|i| !i.deleted && list.is_none_or(|l| i.list == l))
            .cloned()
            .collect();
        out.sort_by(|a, b| {
            a.done
                .cmp(&b.done)
                .then_with(|| cmp_f64(a.order, b.order))
                .then_with(|| a.updated.cmp(&b.updated))
        });
        out
    }

    /// A to-do by id (not a deleted one).
    pub fn item(&self, id: &str) -> Option<&TodoItem> {
        self.items.iter().find(|i| i.id == id && !i.deleted)
    }

    /// A to-do by id, even one deleted here and waiting for the server to hear.
    pub fn raw_item(&self, id: &str) -> Option<&TodoItem> {
        self.items.iter().find(|i| i.id == id)
    }

    /// A list of this name in any case, other than `except`.
    pub fn name_taken(&self, name: &str, except: Option<&str>) -> bool {
        self.lists()
            .iter()
            .any(|l| same_name(&l.name, name) && Some(l.name.as_str()) != except)
    }

    // ------------------------------------------------------------------ changing

    /// Adds a list at the end, unless one of that name (in any case) is here. Returns whether it was added.
    pub fn add_list(&mut self, list: TodoList) -> bool {
        if self.lists().iter().any(|l| same_name(&l.name, &list.name)) {
            return false;
        }
        let order = max_order(&self.lists) + 1;
        self.lists.push(TodoList { order, ..list });
        self.with_keys();
        true
    }

    /// Changes a list (renamed from `old`): its to-dos follow it (new name, who it's shared with).
    pub fn update_list(&mut self, old: &str, list: TodoList, now_ms: i64) {
        let mut list = list;
        if list.server_id.is_some() && !list.local {
            list.dirty = true;
        }
        match self.lists.iter().position(|l| l.name == old) {
            Some(_) => {
                for l in self.lists.iter_mut().filter(|l| l.name == old) {
                    *l = list.clone();
                }
            }
            None => self.lists.push(list.clone()),
        }
        for i in self.items.iter_mut().filter(|i| i.list == old) {
            i.list = list.name.clone();
            i.share = list.share.clone();
            if list.ha_list.is_some() {
                i.ha_list = list.ha_list.clone();
            }
            i.dirty = true;
            i.updated = now_ms;
        }
        self.with_keys();
    }

    /// Your own list on Plenty Connect: its pin and Archived go with it.
    pub fn sends_flags(l: &TodoList) -> bool {
        l.server_id.is_some() && !l.local && l.owner.is_none() && l.ha_list.is_none()
    }

    /// Pins, archives, recolours or changes the kind of a list.
    pub fn set_list_flags(
        &mut self,
        name: &str,
        pinned: Option<bool>,
        archived: Option<bool>,
        color: Option<i64>,
        kind: Option<&str>,
    ) {
        let known = self.lists.iter().position(|l| l.name == name && !l.deleted);
        let Some(base) = known
            .and_then(|p| self.lists.get(p).cloned())
            .or_else(|| self.list(name))
        else {
            return;
        };
        let mut changed = base.clone();
        changed.pinned = pinned.unwrap_or(base.pinned);
        changed.archived = archived.unwrap_or(base.archived);
        changed.color = color.unwrap_or(base.color);
        changed.kind = kind
            .map(str::to_string)
            .unwrap_or_else(|| base.kind.clone());
        if changed == base {
            return;
        }
        // your own lists keep these on Plenty Connect; the colour and kind of a list you can change go too
        if Store::sends_flags(&changed)
            || (changed.server_id.is_some()
                && !changed.local
                && (changed.color != base.color || changed.kind != base.kind))
        {
            changed.dirty = true;
        }
        match known.and_then(|p| self.lists.get_mut(p)) {
            Some(l) => *l = changed,
            None => self.lists.push(changed),
        }
        self.with_keys();
    }

    /// Puts lists in this order (Custom). Lists not named keep their place after these.
    pub fn reorder_lists(&mut self, names: &[String]) {
        let position: HashMap<&str, i64> = names
            .iter()
            .enumerate()
            .map(|(i, n)| (n.as_str(), i as i64))
            .collect();
        let known: HashSet<String> = self.lists.iter().map(|l| l.name.clone()).collect();
        let extra: Vec<TodoList> = self
            .lists()
            .into_iter()
            .filter(|l| !known.contains(&l.name))
            .collect();
        self.lists.extend(extra);
        let n = names.len() as i64;
        for l in self.lists.iter_mut().filter(|l| !l.deleted) {
            l.order = position
                .get(l.name.as_str())
                .copied()
                .unwrap_or(n + l.order);
        }
        self.with_keys();
    }

    /// Deletes a list and every to-do on it; returns its bin entry. A list on Plenty Connect waits, hidden, under
    /// a name no list can have, until the server knows.
    pub fn delete_list(&mut self, name: &str, now_ms: i64) -> Option<BinEntry> {
        let entry = self
            .lists
            .iter()
            .find(|l| l.name == name)
            .cloned()
            .or_else(|| self.list(name))
            .map(|l| bin::list_entry(&l, self.items(Some(name))));
        let mut lists = Vec::with_capacity(self.lists.len());
        for l in self.lists.drain(..) {
            if l.name != name || l.deleted {
                lists.push(l);
            } else if let (Some(id), false) = (l.server_id.clone(), l.local) {
                lists.push(TodoList {
                    name: format!("{GONE}{id}"),
                    deleted: true,
                    dirty: true,
                    ..l
                });
            }
        }
        self.lists = lists;
        for i in self.items.iter_mut().filter(|i| i.list == name) {
            i.deleted = true;
            i.dirty = true;
            i.updated = now_ms;
        }
        self.with_keys();
        entry
    }

    /// Adds a to-do at the top of a list (or the bottom).
    pub fn add_item(&mut self, list: &str, title: &str, top: bool, now_ms: i64) -> TodoItem {
        let l = self.list(list);
        let open = self
            .items
            .iter()
            .filter(|i| i.list == list && !i.done && !i.deleted)
            .map(|i| i.order);
        let order = if top {
            open.fold(None, |m: Option<f64>, o| Some(m.map_or(o, |m| m.min(o))))
                .unwrap_or(0.0)
                - 1.0
        } else {
            open.fold(None, |m: Option<f64>, o| Some(m.map_or(o, |m| m.max(o))))
                .unwrap_or(0.0)
                + 1.0
        };
        let mut item = TodoItem::new(list, title.trim(), now_ms);
        item.order = order;
        item.share = l
            .as_ref()
            .map(|l| l.share.clone())
            .unwrap_or_else(|| PRIVATE.into());
        item.ha_list = l.and_then(|l| l.ha_list);
        self.items.push(item.clone());
        item
    }

    /// Changes a to-do. Ticking a repeating one brings the next (this one stays ticked and stops repeating);
    /// returns whether a next one was added.
    pub fn update(&mut self, item: TodoItem, now_ms: i64, tz: &TimeZone) -> bool {
        let before_open = self.items.iter().find(|i| i.id == item.id).map(|i| !i.done);
        let mut changed = item.clone();
        changed.dirty = true;
        changed.updated = now_ms;
        changed.by = None;
        let next = if before_open == Some(true) && item.done {
            crate::repeat::next(&item, now_ms, tz)
        } else {
            None
        };
        for i in self.items.iter_mut().filter(|i| i.id == item.id) {
            *i = changed.clone();
            if next.is_some() {
                i.repeat = None;
            }
        }
        match next {
            Some(n) => {
                self.items.push(n);
                true
            }
            None => false,
        }
    }

    /// Deletes a to-do; returns its bin entry.
    pub fn delete(&mut self, id: &str, now_ms: i64) -> Option<BinEntry> {
        let entry = self.item(id).map(bin::item_entry);
        for i in self.items.iter_mut().filter(|i| i.id == id) {
            i.deleted = true;
            i.dirty = true;
            i.updated = now_ms;
        }
        entry
    }

    /// Puts one list's open to-dos in this order.
    pub fn reorder(&mut self, ids: &[String]) {
        for i in &mut self.items {
            if let Some(p) = ids.iter().position(|x| *x == i.id) {
                let p = p as f64;
                if i.order != p {
                    i.order = p;
                    i.dirty = true;
                }
            }
        }
    }

    /// Clear done ones: the ticked to-dos of a list go to the bin.
    pub fn clear_done(&mut self, list: &str, now_ms: i64) -> Option<BinEntry> {
        let done: Vec<TodoItem> = self
            .items
            .iter()
            .filter(|i| i.list == list && i.done && !i.deleted)
            .cloned()
            .collect();
        if done.is_empty() {
            return None;
        }
        for i in self
            .items
            .iter_mut()
            .filter(|i| i.list == list && i.done && !i.deleted)
        {
            i.deleted = true;
            i.dirty = true;
            i.updated = now_ms;
        }
        Some(bin::done_entry(list, done))
    }

    // ------------------------------------------------------------------ Plenty Connect

    /// Applies what the server sent. Changes here not yet sent win; reminders and repeats stay this phone's.
    /// `ha_lists` (entity, name): Home Assistant's lists an admin ticked; one nothing here knows becomes a list.
    pub fn apply_from_server(
        &mut self,
        incoming: Vec<TodoItem>,
        deleted_ids: &HashSet<String>,
        new_since: i64,
        ha_lists: &[(String, String)],
    ) -> Incoming {
        let mut changed: HashSet<String> = HashSet::new();
        let known: HashSet<String> = self.lists().into_iter().map(|l| l.name).collect();
        let left_at = self.left_at;
        for item in &incoming {
            let pos = self.items.iter().position(|i| i.id == item.id);
            let local = pos.and_then(|p| self.items.get(p));
            // joining again after leaving: a to-do not changed since takes the server's copy
            let stale = local.is_some_and(|l| {
                l.dirty && !l.deleted && l.rev == 0 && left_at > 0 && l.updated <= left_at
            });
            if local.is_none() || local.is_some_and(|l| !l.dirty) || stale {
                let differs = local.is_none_or(|l| {
                    l.title != item.title
                        || l.done != item.done
                        || l.due != item.due
                        || l.notes != item.notes
                        || l.list != item.list
                });
                if differs {
                    changed.insert(item.list.clone());
                }
                let mut new = item.clone();
                new.dirty = false;
                new.remind = local.map(|l| l.remind).unwrap_or(true);
                new.remind_before = local.map(|l| l.remind_before).unwrap_or(0);
                new.repeat = local.and_then(|l| l.repeat.clone());
                match pos.and_then(|p| self.items.get_mut(p)) {
                    Some(slot) => *slot = new,
                    None => self.items.push(new),
                }
            }
        }
        for id in deleted_ids {
            if let Some(p) = self.items.iter().position(|i| i.id == *id && !i.dirty) {
                let gone = self.items.remove(p);
                changed.insert(gone.list);
            }
        }
        let mut added: HashSet<String> = HashSet::new();
        for (entity, name) in ha_lists {
            if self
                .lists
                .iter()
                .any(|l| l.ha_list.as_deref() == Some(entity) || same_name(&l.name, name))
            {
                continue;
            }
            let shopping = entity == "todo.shopping_list"
                || name.to_lowercase().contains("shop")
                || incoming
                    .iter()
                    .any(|i| i.ha_list.as_deref() == Some(entity) && is_recipes_shopping_id(&i.id));
            let mut l = TodoList::new(name);
            l.share = HOUSEHOLD.into();
            l.ha_list = Some(entity.clone());
            l.order = max_order(&self.lists) + 1;
            l.kind = if shopping { KIND_SHOPPING } else { KIND_TODO }.into();
            self.lists.push(l);
            added.insert(name.clone());
        }
        self.since = self.since.max(new_since);
        self.with_keys();
        let from_items: HashSet<String> = self
            .items
            .iter()
            .filter(|i| !i.deleted && !known.contains(&i.list))
            .map(|i| i.list.clone())
            .collect();
        Incoming {
            changed_lists: changed
                .into_iter()
                .filter(|n| !added.contains(n) && !from_items.contains(n))
                .collect(),
            new_lists: added.union(&from_items).cloned().collect(),
        }
    }

    /// Left the server: your lists and the household's stay as your own, each remembering its record (`was`);
    /// lists others shared go, with their to-dos.
    pub fn forget_server(&mut self, now_ms: i64) {
        let theirs: HashSet<String> = self
            .lists
            .iter()
            .filter(|l| l.is_theirs())
            .map(|l| l.name.clone())
            .collect();
        self.since = 0;
        self.left_at = now_ms;
        self.lists.retain(|l| !l.deleted && !l.is_theirs());
        for l in &mut self.lists {
            l.was = l.server_id.take().or(l.was.take());
            l.owner = None;
            l.rev = 0;
            l.dirty = false;
        }
        self.items.retain(|i| !theirs.contains(&i.list));
        for i in &mut self.items {
            i.rev = 0;
            i.dirty = true;
            i.list_id = None;
        }
        self.with_keys();
    }

    /// The server's list records (`data.kind: "list"`), and ones deleted there. `owner_names`: person id to name.
    pub fn apply_list_defs(
        &mut self,
        defs: &[TodoList],
        deleted_ids: &HashSet<String>,
        owner_names: &HashMap<String, String>,
    ) {
        if defs.is_empty()
            && !deleted_ids
                .iter()
                .any(|id| self.lists.iter().any(|l| l.server_id.as_ref() == Some(id)))
        {
            return;
        }
        for d in defs {
            let mut local = self.lists.iter().position(|l| l.server_id == d.server_id);
            if local.is_none() {
                // joining again or after a reinstall: a list here takes the server's record back
                let back = self
                    .lists
                    .iter()
                    .position(|l| {
                        !l.deleted
                            && !l.local
                            && l.ha_list.is_none()
                            && l.server_id.is_none()
                            && l.was.is_some()
                            && l.was == d.server_id
                    })
                    .or_else(|| {
                        if d.owner.is_some()
                            || self.lists.iter().any(|o| o.server_id == d.server_id)
                        {
                            return None;
                        }
                        self.lists.iter().position(|l| {
                            !l.deleted
                                && !l.local
                                && l.ha_list.is_none()
                                && l.owner.is_none()
                                && (l.server_id.is_none() || l.rev == 0)
                                && same_name(&l.name, &d.name)
                        })
                    });
                if let Some(b) = back {
                    if let Some(l) = self.lists.get_mut(b) {
                        let old = l.server_id.clone();
                        let name = l.name.clone();
                        l.server_id = d.server_id.clone();
                        l.owner = d.owner.clone();
                        l.share = d.share.clone();
                        l.rev = d.rev;
                        l.was = None;
                        l.dirty = false;
                        for i in self.items.iter_mut().filter(|i| {
                            i.list == name
                                && (old.is_none() || i.list_id.is_none() || i.list_id == old)
                        }) {
                            i.list_id = d.server_id.clone();
                        }
                    }
                    local = Some(b);
                }
            } else if local
                .and_then(|p| self.lists.get(p))
                .is_some_and(|l| l.dirty)
            {
                continue; // a change here goes first
            }
            let clash = self
                .lists
                .iter()
                .any(|l| l.server_id != d.server_id && same_name(&l.name, &d.name));
            let suffix = match d.owner.as_deref() {
                None => {
                    let mut n = 2;
                    while self.lists.iter().any(|l| {
                        l.server_id != d.server_id
                            && !l.deleted
                            && same_name(&l.name, &format!("{} ({n})", d.name))
                    }) {
                        n += 1;
                    }
                    format!(" ({n})")
                }
                Some(HOUSEHOLD) => crate::record::HOUSEHOLD_SUFFIX.to_string(),
                Some(o) => format!(
                    " · {}",
                    owner_names
                        .get(o)
                        .cloned()
                        .unwrap_or_else(|| crate::words::w("td_shared"))
                ),
            };
            let here = local.and_then(|p| self.lists.get(p)).cloned();
            let keep = here
                .as_ref()
                .filter(|l| !l.name_suffix.is_empty() && same_name(l.plain_name(), &d.name));
            let mut named = d.clone();
            if clash {
                let s = keep.map(|k| k.name_suffix.clone()).unwrap_or(suffix);
                named.name = format!("{}{s}", d.name);
                named.name_suffix = s;
            }
            match (local, here) {
                (Some(p), Some(here)) => {
                    if here.name != named.name {
                        for i in self.items.iter_mut().filter(|i| i.list == here.name) {
                            i.list = named.name.clone();
                        }
                    }
                    let flags = d.flags_from_server && d.owner.is_none();
                    named.key = here.key.clone();
                    named.order = here.order;
                    named.pinned = if flags { d.pinned } else { here.pinned };
                    named.archived = if flags { d.archived } else { here.archived };
                    named.kind = if d.kind_from_server {
                        d.kind.clone()
                    } else {
                        here.kind.clone()
                    };
                    named.kind_from_server = false;
                    named.color = if d.color != 0 { d.color } else { here.color };
                    named.flags_from_server = false;
                    if let Some(slot) = self.lists.get_mut(p) {
                        *slot = named;
                    }
                }
                _ => {
                    // someone else's list doesn't come in pinned or archived because its owner has it so
                    let own = d.owner.is_none();
                    named.order = max_order(&self.lists) + 1;
                    named.flags_from_server = false;
                    named.kind_from_server = false;
                    named.pinned = own && d.pinned;
                    named.archived = own && d.archived;
                    self.lists.push(named);
                }
            }
        }
        for id in deleted_ids {
            let Some(p) = self
                .lists
                .iter()
                .position(|l| l.server_id.as_ref() == Some(id))
            else {
                continue;
            };
            let Some(gone) = self.lists.get(p).cloned() else {
                continue;
            };
            if gone.dirty && !gone.deleted {
                continue;
            }
            self.lists.remove(p);
            self.items.retain(|i| i.list != gone.name || i.dirty);
        }
        self.with_keys();
    }

    /// Every list on your account gets its own record id on the server (not this phone's own, nor Home
    /// Assistant's); their to-dos go again, naming it.
    pub fn ensure_list_records(&mut self) {
        let mut ids: HashMap<String, String> = HashMap::new();
        for l in &mut self.lists {
            if !l.deleted
                && !l.local
                && l.server_id.is_none()
                && l.ha_list.is_none()
                && l.owner.is_none()
            {
                let id = crate::ids::new_list_record_id();
                l.server_id = Some(id.clone());
                l.dirty = true;
                ids.insert(l.name.clone(), id);
            }
        }
        for i in &mut self.items {
            if let Some(id) = ids.get(&i.list) {
                i.list_id = Some(id.clone());
                i.dirty = true;
            }
        }
    }

    /// Your own pinned or archived lists go to the server once (0.9.0).
    pub fn flags_to_server(&mut self) {
        for l in &mut self.lists {
            if Store::sends_flags(l) && (l.pinned || l.archived) && !l.deleted {
                l.dirty = true;
            }
        }
    }

    /// Lists changed here, to send (never ones only on this phone).
    pub fn lists_to_send(&self) -> Vec<TodoList> {
        self.lists
            .iter()
            .filter(|l| l.dirty && l.server_id.is_some() && !l.local)
            .cloned()
            .collect()
    }

    /// The names of lists kept on this phone only (their to-dos aren't sent).
    pub fn local_list_names(&self) -> HashSet<String> {
        self.lists
            .iter()
            .filter(|l| l.local)
            .map(|l| l.name.clone())
            .collect()
    }

    /// To-dos changed here, to send (none on lists kept on this phone only).
    pub fn items_to_send(&self) -> Vec<TodoItem> {
        let local = self.local_list_names();
        self.items
            .iter()
            .filter(|i| i.dirty && !local.contains(&i.list))
            .cloned()
            .collect()
    }

    /// After sending lists: the server's revisions; a refused one takes the server's copy back on the next full
    /// sync (it's never lost).
    pub fn mark_lists_sent(&mut self, results: &HashMap<String, i64>, refused: &HashSet<String>) {
        self.lists.retain_mut(|l| {
            let Some(id) = l.server_id.clone() else {
                return true;
            };
            if let Some(rev) = results.get(&id) {
                if l.deleted {
                    return false;
                }
                l.rev = *rev;
                l.dirty = false;
            } else if refused.contains(&id) {
                if l.deleted {
                    return false;
                }
                l.dirty = false;
            }
            true
        });
        if !refused.is_empty() {
            self.since = 0;
        }
    }

    /// After sending to-dos: the server's revisions; deleted ones it knows about are dropped; refused ones are
    /// dropped here and come back from the server (syncing starts from the beginning).
    pub fn mark_sent(
        &mut self,
        results: &HashMap<String, i64>,
        gone: &HashSet<String>,
        refused: &HashSet<String>,
    ) {
        let restart = refused
            .iter()
            .any(|id| self.items.iter().any(|i| i.id == *id && !i.deleted));
        self.items.retain_mut(|i| {
            if gone.contains(&i.id) || refused.contains(&i.id) {
                return false;
            }
            if let Some(rev) = results.get(&i.id) {
                if i.deleted {
                    return false;
                }
                i.rev = *rev;
                i.dirty = false;
            }
            true
        });
        if restart {
            self.since = 0;
        }
    }

    /// A conflict: the server's copy takes the place of the one here.
    pub fn replace_id(&mut self, old: &str, new: TodoItem) {
        for i in self.items.iter_mut().filter(|i| i.id == old) {
            *i = new.clone();
        }
    }

    // ------------------------------------------------------------------ files

    /// Brings in a backup or an export (0.20.4's `importJson`): lists and to-dos you don't have are added, a list
    /// you have takes the file's pin and Archived; nothing is removed. Lists that were on Plenty Connect remember
    /// their record (`was`) and the next sync starts from the beginning. Returns how many to-dos were added.
    pub fn import_store(&mut self, imported: &Store, now_ms: i64) -> usize {
        let ids: HashSet<String> = self.items.iter().map(|i| i.id.clone()).collect();
        let mut any_from_server = false;
        // a list that comes in under another name (its suffix dropped) takes its to-dos along
        let mut renamed: HashMap<String, String> = HashMap::new();
        for l in imported
            .lists
            .iter()
            .filter(|l| !l.deleted && !l.name.starts_with('\u{0}') && !l.name.trim().is_empty())
        {
            let here = self
                .lists
                .iter()
                .position(|h| !h.deleted && same_name(&h.name, &l.name));
            if let Some(h) = here.and_then(|p| self.lists.get_mut(p)) {
                if (l.pinned && !h.pinned) || (l.archived && !h.archived) {
                    h.pinned = h.pinned || l.pinned;
                    h.archived = h.archived || l.archived;
                    h.dirty = h.dirty || Store::sends_flags(h);
                }
                continue;
            }
            let from = l.server_id.clone().or(l.was.clone());
            if from.is_some() && !l.local {
                any_from_server = true;
            }
            let plain = l.plain_name().to_string();
            let free = !self.lists.iter().any(|h| same_name(&h.name, &plain));
            let mut new = l.clone();
            if !l.name_suffix.is_empty() && free {
                renamed.insert(l.name.clone(), plain.clone());
                new.name = plain;
            }
            if free {
                new.name_suffix = String::new();
            }
            new.server_id = None;
            new.owner = None;
            new.rev = 0;
            new.dirty = false;
            new.was = if l.local { None } else { from };
            new.share = if l.is_theirs() {
                PRIVATE.into()
            } else {
                l.share.clone()
            };
            new.order = max_order(&self.lists) + 1;
            self.lists.push(new);
        }
        let names: HashMap<String, String> = self
            .lists
            .iter()
            .filter(|l| !l.deleted)
            .map(|l| (l.name.to_lowercase(), l.name.clone()))
            .collect();
        let mut added = 0;
        for i in imported.items.iter().filter(|i| {
            !ids.contains(&i.id)
                && !i.deleted
                && !i.list.starts_with('\u{0}')
                && !i.list.trim().is_empty()
        }) {
            let mut new = i.clone();
            let list = renamed.get(&i.list).unwrap_or(&i.list);
            if let Some(n) = names.get(&list.to_lowercase()) {
                new.list = n.clone();
            }
            new.list_id = None;
            new.rev = 0;
            new.dirty = true;
            self.items.push(new);
            added += 1;
        }
        if any_from_server || added > 0 {
            self.since = 0;
            self.left_at = now_ms;
        }
        self.with_keys();
        added
    }

    /// Puts a bin entry back (new ids, so Plenty Connect sends them as new). A list comes back as a new list of
    /// yours; a to-do whose list has gone comes back into a list of the same name.
    pub fn restore_from_bin(&mut self, copy: &BinCopy, now_ms: i64) {
        let mut list_name: Option<String> = None;
        if let Some(l) = &copy.list {
            let plain = l.plain_name().to_string();
            let name = if !self.name_taken(&plain, None) {
                Some(plain)
            } else if !self.name_taken(&l.name, None) {
                Some(l.name.clone())
            } else {
                None
            };
            if let Some(name) = name {
                list_name = Some(name.clone());
                let mut new = l.clone();
                new.name = name;
                new.name_suffix = String::new();
                new.server_id = None;
                new.owner = None;
                new.rev = 0;
                new.dirty = false;
                new.deleted = false;
                new.was = None;
                new.key = crate::ids::new_key();
                new.share = if l.is_theirs() {
                    PRIVATE.into()
                } else {
                    l.share.clone()
                };
                new.order = max_order(&self.lists) + 1;
                self.lists.push(new);
            }
        }
        let mut back: Vec<TodoItem> = Vec::new();
        for i in &copy.items {
            let mut n = i.clone();
            n.id = crate::ids::new_item_id();
            n.rev = 0;
            n.dirty = true;
            n.deleted = false;
            n.updated = now_ms;
            n.ha = None;
            n.by = None;
            if let (Some(l), Some(name)) = (&copy.list, &list_name) {
                if i.list == l.name {
                    n.list = name.clone();
                }
            }
            if copy.list.is_some() {
                n.list_id = None;
            }
            back.push(n);
        }
        let mut missing: Vec<String> = Vec::new();
        for i in &back {
            if !self.lists.iter().any(|l| l.name == i.list) && !missing.contains(&i.list) {
                missing.push(i.list.clone());
            }
        }
        for n in missing {
            let mut l = TodoList::new(&n);
            l.order = max_order(&self.lists) + 1;
            self.lists.push(l);
        }
        self.items.extend(back);
        self.with_keys();
    }

    // ------------------------------------------------------------------ your other device

    /// The lists kept here (not ones only named by to-dos), deleted ones left out.
    pub fn kept_lists(&self) -> Vec<&TodoList> {
        self.lists
            .iter()
            .filter(|l| !l.deleted && !l.name.starts_with(GONE))
            .collect()
    }

    /// The list with this key.
    pub fn list_by_key(&self, key: &str) -> Option<&TodoList> {
        self.lists.iter().find(|l| l.key == key && !l.deleted)
    }

    /// A list from your other device: a new one, or changes to one here. A list of yours here with the same name
    /// that isn't the same list yet becomes it (both made "To do"). Returns its key, or `None` when it can't be kept
    /// (its name is taken by a list that isn't yours).
    #[allow(clippy::too_many_arguments)]
    pub fn list_from_phone(
        &mut self,
        key: &str,
        name: &str,
        color: i64,
        shopping: bool,
        pinned: bool,
        archived: bool,
        now_ms: i64,
    ) -> Option<String> {
        let name = crate::json::take(name.trim(), MAX_NAME);
        if name.is_empty() || name.starts_with('\u{0}') {
            return None;
        }
        let kind = if shopping { KIND_SHOPPING } else { KIND_TODO };
        let here = self.lists.iter().position(|l| l.key == key && !l.deleted);
        let clash = self
            .lists
            .iter()
            .position(|l| !l.deleted && l.key != key && same_name(&l.name, &name));
        let Some(h) = here else {
            if let Some(c) = clash {
                let l = self.lists.get_mut(c)?;
                if l.owner.is_none() && !l.local && l.ha_list.is_none() {
                    l.key = key.to_string();
                    l.color = color;
                    l.kind = kind.into();
                    l.pinned = pinned;
                    l.archived = archived;
                    l.dirty = l.dirty || Store::sends_flags(l);
                    return Some(key.to_string());
                }
                return None;
            }
            let mut l = TodoList::new(&name);
            l.color = color;
            l.kind = kind.into();
            l.pinned = pinned;
            l.archived = archived;
            l.key = key.to_string();
            l.order = max_order(&self.lists) + 1;
            self.lists.push(l);
            return Some(key.to_string());
        };
        let here = self.lists.get(h)?.clone();
        if clash.is_some() && here.name != name {
            return None; // waits: it comes again with the list's next change
        }
        let mut changed = here.clone();
        changed.name = name.clone();
        changed.color = color;
        changed.kind = kind.into();
        changed.pinned = pinned;
        changed.archived = archived;
        if changed == here {
            return Some(key.to_string());
        }
        if here.name != name {
            self.update_list(&here.name, changed, now_ms);
        } else {
            let send = here.server_id.is_some() && !here.local;
            changed.dirty = send || here.dirty;
            if let Some(slot) = self.lists.get_mut(h) {
                *slot = changed;
            }
        }
        Some(key.to_string())
    }

    /// A to-do from your other device, as it is there (its own id and time of change); reminders and repeats
    /// stay this phone's own (ticked there: the repeat there brings the next one).
    pub fn item_from_phone(&mut self, incoming: TodoItem) {
        let pos = self.items.iter().position(|i| i.id == incoming.id);
        let here = pos.and_then(|p| self.items.get(p)).cloned();
        let list = self.list(&incoming.list);
        let mut item = incoming;
        item.remind = here.as_ref().map(|h| h.remind).unwrap_or(true);
        item.remind_before = here.as_ref().map(|h| h.remind_before).unwrap_or(0);
        item.repeat = if item.done && here.as_ref().is_some_and(|h| !h.done) {
            None
        } else {
            here.as_ref().and_then(|h| h.repeat.clone())
        };
        item.rev = here.as_ref().map(|h| h.rev).unwrap_or(0);
        item.dirty = true;
        item.deleted = false;
        item.by = None;
        item.share = list
            .as_ref()
            .map(|l| l.share.clone())
            .or(here.as_ref().map(|h| h.share.clone()))
            .unwrap_or_else(|| PRIVATE.into());
        item.ha_list = list
            .as_ref()
            .and_then(|l| l.ha_list.clone())
            .or(here.as_ref().and_then(|h| h.ha_list.clone()));
        item.ha = here.as_ref().and_then(|h| h.ha.clone());
        item.list_id = list
            .as_ref()
            .and_then(|l| l.server_id.clone())
            .or(here.as_ref().and_then(|h| h.list_id.clone()));
        match pos.and_then(|p| self.items.get_mut(p)) {
            Some(slot) => *slot = item,
            None => self.items.push(item),
        }
    }

    // ------------------------------------------------------------------ taking things back (Plenty Connect 0.11)

    /// A list here with this record id, or a to-do with this id.
    pub fn has_record(&self, id: &str) -> bool {
        self.lists
            .iter()
            .any(|l| l.server_id.as_deref() == Some(id) && !l.deleted)
            || self.items.iter().any(|i| i.id == id && !i.deleted)
    }

    /// An old install's list, moving to `new_id`: one here takes the new id, or it's made here ("Name (2)" when
    /// the name is taken). Never deletes.
    pub fn restore_list(&mut self, old_id: &str, new_id: &str, def: &TodoList) {
        if self
            .lists
            .iter()
            .any(|l| l.server_id.as_deref() == Some(new_id))
        {
            return;
        }
        let here = self
            .lists
            .iter()
            .position(|l| l.server_id.as_deref() == Some(old_id) && !l.deleted)
            .or_else(|| {
                self.lists.iter().position(|l| {
                    !l.deleted
                        && !l.local
                        && l.ha_list.is_none()
                        && l.owner.is_none()
                        && (l.server_id.is_none() || l.rev == 0)
                        && same_name(&l.name, &def.name)
                })
            });
        if let Some(h) = here {
            if let Some(l) = self.lists.get_mut(h) {
                let old = l.server_id.clone();
                let name = l.name.clone();
                l.server_id = Some(new_id.to_string());
                l.rev = l.rev.max(def.rev);
                l.dirty = false;
                l.was = None;
                for i in self.items.iter_mut().filter(|i| {
                    i.list == name && (old.is_none() || i.list_id.is_none() || i.list_id == old)
                }) {
                    i.list_id = Some(new_id.to_string());
                }
            }
        } else {
            let mut name = def.name.clone();
            let mut n = 2;
            while self
                .lists
                .iter()
                .any(|l| !l.deleted && same_name(&l.name, &name))
            {
                name = format!("{} ({n})", def.name);
                n += 1;
            }
            let mut l = def.clone();
            l.name_suffix = name
                .strip_prefix(def.name.as_str())
                .unwrap_or("")
                .to_string();
            l.name = name;
            l.server_id = Some(new_id.to_string());
            l.owner = None;
            l.dirty = false;
            l.order = max_order(&self.lists) + 1;
            l.flags_from_server = false;
            self.lists.push(l);
        }
        self.with_keys();
    }

    /// An old install's to-do, moving to `item`'s id: the one here (pulled under `old_id`) takes it, or it's made.
    pub fn restore_item(&mut self, old_id: &str, item: TodoItem) {
        if self.items.iter().any(|i| i.id == item.id) {
            return;
        }
        let list = item.list_id.as_ref().and_then(|id| {
            self.lists
                .iter()
                .find(|l| l.server_id.as_ref() == Some(id) && !l.deleted)
                .map(|l| l.name.clone())
        });
        let mut placed = item;
        if let Some(n) = list {
            placed.list = n;
        }
        match self.items.iter_mut().find(|i| i.id == old_id) {
            Some(h) => {
                h.id = placed.id;
                h.list_id = placed.list_id;
                h.list = placed.list;
            }
            None => self.items.push(placed),
        }
    }

    /// The server said no to taking it back: what [`Store::restore_list`] or [`Store::restore_item`] made goes.
    pub fn drop_record(&mut self, id: &str) {
        let was_list = self
            .lists
            .iter()
            .any(|l| l.server_id.as_deref() == Some(id));
        self.lists.retain(|l| l.server_id.as_deref() != Some(id));
        self.items.retain(|i| i.id != id);
        if was_list {
            for i in self
                .items
                .iter_mut()
                .filter(|i| i.list_id.as_deref() == Some(id))
            {
                i.list_id = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::due::tests::{ms, tz};

    const NOW: i64 = 1_797_206_400_000;

    fn bne() -> TimeZone {
        tz("Australia/Brisbane")
    }

    fn synced(s: &mut Store, name: &str, id: &str) -> TodoList {
        let mut l = TodoList::new(name);
        l.server_id = Some(id.into());
        l.rev = 1;
        s.add_list(l);
        s.list(name).unwrap()
    }

    fn set(ids: &[&str]) -> HashSet<String> {
        ids.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn starts_with_one_list_and_every_list_has_a_key() {
        let s = Store::fresh();
        assert_eq!(
            s.lists()
                .iter()
                .map(|l| l.name.as_str())
                .collect::<Vec<_>>(),
            [DEFAULT_LIST]
        );
        assert!(s.lists[0].key.starts_with("l_"));
        // two lists sharing a key: the second gets a new one; a deleted list keeps its own
        let text = r#"{"lists":[{"name":"A","key":"l_x"},{"name":"B","key":"l_x"},{"name":"C","key":"l_x","deleted":true}],"items":[]}"#;
        let s = Store::read(text, NOW).unwrap();
        assert_eq!(s.lists[0].key, "l_x");
        assert_ne!(s.lists[1].key, "l_x");
        assert_eq!(s.lists[2].key, "l_x");
    }

    #[test]
    fn an_unreadable_file_is_kept_aside() {
        assert_eq!(Store::read("{not json", NOW), Err(Unreadable));
        assert_eq!(Store::read("[]", NOW), Err(Unreadable));
        assert_eq!(unreadable_name(5), "todo.json.unreadable-5");
        assert!(phone_full_words().starts_with("Your phone is full"));
        // a readable file with odd parts: those parts are left out, nothing crashes
        let s = Store::read(
            r#"{"lists":[3,{"color":1},{"name":"Ok"}],"items":[{"list":"Ok"}],"since":"7"}"#,
            NOW,
        )
        .unwrap();
        assert_eq!(s.lists.len(), 1);
        assert!(s.items.is_empty());
        assert_eq!(s.since, 7);
    }

    #[test]
    fn adds_newest_on_top_or_at_the_bottom() {
        let mut s = Store::fresh();
        s.add_item(DEFAULT_LIST, "first", true, NOW);
        s.add_item(DEFAULT_LIST, "second", true, NOW);
        let titles: Vec<String> = s.items(None).into_iter().map(|i| i.title).collect();
        assert_eq!(titles, ["second", "first"]);
        let mut s = Store::fresh();
        s.add_item(DEFAULT_LIST, " first ", false, NOW);
        s.add_item(DEFAULT_LIST, "second", false, NOW);
        let titles: Vec<String> = s.items(None).into_iter().map(|i| i.title).collect();
        assert_eq!(titles, ["first", "second"]);
        // reads back the same
        let again = Store::read(&s.export_text(), NOW).unwrap();
        assert_eq!(again, s);
    }

    #[test]
    fn done_goes_to_the_bottom_reorder_and_clear_done() {
        let mut s = Store::fresh();
        let a = s.add_item(DEFAULT_LIST, "a", false, NOW);
        let b = s.add_item(DEFAULT_LIST, "b", false, NOW);
        let c = s.add_item(DEFAULT_LIST, "c", false, NOW);
        let mut done = a.clone();
        done.done = true;
        s.update(done, NOW, &bne());
        let titles: Vec<String> = s.items(None).into_iter().map(|i| i.title).collect();
        assert_eq!(titles, ["b", "c", "a"]);
        s.reorder(&[c.id.clone(), b.id.clone()]);
        let titles: Vec<String> = s.items(None).into_iter().map(|i| i.title).collect();
        assert_eq!(titles, ["c", "b", "a"]);
        let e = s.clear_done(DEFAULT_LIST, NOW).unwrap();
        assert_eq!(e.name, "1 ticked to-do");
        assert_eq!(s.items(None).len(), 2);
        assert!(s.clear_done(DEFAULT_LIST, NOW).is_none());
    }

    #[test]
    fn renaming_and_deleting_lists() {
        let mut s = Store::fresh();
        s.add_list(TodoList::new("Shop"));
        s.add_item("Shop", "milk", true, NOW);
        let mut l = s.list("Shop").unwrap();
        l.name = "Groceries".into();
        s.update_list("Shop", l, NOW);
        assert_eq!(s.items(Some("Groceries")).len(), 1);
        assert!(s.list("Shop").is_none());
        let e = s.delete_list("Groceries", NOW).unwrap();
        assert_eq!((e.kind, e.detail.as_str()), ("todo_list", "1 to-do"));
        assert!(s.list("Groceries").is_none());
        assert!(s.items(None).is_empty());
        // names are the same whatever the case
        assert!(!s.add_list(TodoList::new("to DO")));
        assert!(s.name_taken("TO DO", None));
        assert!(!s.name_taken("To do", Some("To do")));
    }

    #[test]
    fn a_deleted_list_waits_for_the_server_and_its_name_is_free_again() {
        let mut s = Store::fresh();
        synced(&mut s, "House", "list_h");
        s.delete_list("House", NOW);
        assert!(s.list("House").is_none());
        let waiting = s.lists.iter().find(|l| l.deleted).unwrap();
        assert_eq!(waiting.name, format!("{GONE}list_h"));
        assert!(waiting.dirty);
        assert!(s.add_list(TodoList::new("House")));
        assert_eq!(s.lists_to_send().len(), 1);
        s.mark_lists_sent(&HashMap::from([("list_h".to_string(), 2)]), &HashSet::new());
        assert!(s.lists.iter().all(|l| !l.deleted));
    }

    #[test]
    fn ticking_a_repeat_brings_the_next_one() {
        let tz = bne();
        let now = ms(&tz, 2026, 12, 14, 9, 0);
        let mut s = Store::fresh();
        let item = s.add_item(DEFAULT_LIST, "Bins", true, now);
        let mut i = item.clone();
        let (d, dd) = crate::due::due_from(Some(jiff::civil::date(2026, 12, 14)), None, &tz);
        i.due = d;
        i.due_date = dd;
        i.repeat = Some("weekly".into());
        assert!(!s.update(i.clone(), now, &tz));
        i.done = true;
        assert!(s.update(i, now, &tz));
        let open: Vec<TodoItem> = s.items(None).into_iter().filter(|i| !i.done).collect();
        assert_eq!(open.len(), 1);
        assert_eq!(open[0].title, "Bins");
        assert_eq!(open[0].due_date.as_deref(), Some("2026-12-21"));
        assert_eq!(open[0].repeat.as_deref(), Some("weekly"));
        assert_eq!(s.item(&item.id).unwrap().repeat, None);
        // ticking it again (already done) brings nothing more
        let again = s.item(&item.id).unwrap().clone();
        assert!(!s.update(again, now, &tz));
    }

    #[test]
    fn pin_archive_and_reorder_lists() {
        let mut s = Store::fresh();
        s.add_list(TodoList::new("A"));
        s.add_list(TodoList::new("B"));
        s.set_list_flags("B", Some(true), None, None, None);
        s.set_list_flags("A", None, Some(true), None, None);
        assert!(s.list("B").unwrap().pinned);
        assert!(s.list("A").unwrap().archived);
        s.reorder_lists(&["B".into(), "A".into(), DEFAULT_LIST.into()]);
        let names: Vec<String> = s.lists().into_iter().map(|l| l.name).collect();
        assert_eq!(names, ["B", "A", DEFAULT_LIST]);
        // a list only on this phone isn't sent
        assert!(s.lists_to_send().is_empty());
    }

    #[test]
    fn archiving_your_own_list_goes_to_the_server_but_not_others() {
        let mut s = Store::fresh();
        synced(&mut s, "House", "list_h");
        s.set_list_flags("House", None, Some(true), None, None);
        assert!(s.list("House").unwrap().dirty);
        let mut theirs = TodoList::new("Sarah's");
        theirs.server_id = Some("list_s".into());
        theirs.owner = Some("sarah".into());
        s.add_list(theirs);
        s.set_list_flags("Sarah's", None, Some(true), None, None);
        assert!(!s.list("Sarah's").unwrap().dirty);
        // recolouring a list you can change goes
        s.set_list_flags("Sarah's", None, None, Some(5), None);
        assert!(s.list("Sarah's").unwrap().dirty);
    }

    #[test]
    fn server_changes_dont_overwrite_unsent_ones() {
        let mut s = Store::fresh();
        let mine = s.add_item(DEFAULT_LIST, "mine", true, NOW);
        let mut theirs = mine.clone();
        theirs.title = "from the server".into();
        theirs.rev = 3;
        s.apply_from_server(vec![theirs], &HashSet::new(), 5, &[]);
        assert_eq!(s.item(&mine.id).unwrap().title, "mine");
        assert_eq!(s.since, 5);
        // sent: now the server's copy comes in, keeping this phone's reminder and repeat
        s.mark_sent(
            &HashMap::from([(mine.id.clone(), 1)]),
            &HashSet::new(),
            &HashSet::new(),
        );
        let mut local = s.item(&mine.id).unwrap().clone();
        local.repeat = Some("daily".into());
        local.remind_before = 10;
        local.dirty = false;
        s.items[0] = local;
        let mut theirs = mine.clone();
        theirs.title = "changed by Sarah".into();
        theirs.rev = 2;
        theirs.dirty = false;
        let inc = s.apply_from_server(vec![theirs], &HashSet::new(), 6, &[]);
        let got = s.item(&mine.id).unwrap();
        assert_eq!(got.title, "changed by Sarah");
        assert_eq!(
            (got.repeat.as_deref(), got.remind_before),
            (Some("daily"), 10)
        );
        assert_eq!(inc.changed_lists, set(&[DEFAULT_LIST]));
        // deleted on the server
        let inc = s.apply_from_server(vec![], &set(&[&mine.id]), 7, &[]);
        assert!(s.item(&mine.id).is_none());
        assert_eq!(inc.changed_lists, set(&[DEFAULT_LIST]));
    }

    #[test]
    fn what_others_changed_is_reported() {
        let mut s = Store::fresh();
        let mine = s.add_item(DEFAULT_LIST, "mine", true, NOW);
        s.mark_sent(
            &HashMap::from([(mine.id.clone(), 1)]),
            &HashSet::new(),
            &HashSet::new(),
        );
        let mut same = s.item(&mine.id).unwrap().clone();
        same.rev = 1;
        let inc = s.apply_from_server(vec![same.clone()], &HashSet::new(), 1, &[]);
        assert!(inc.changed_lists.is_empty());
        let mut changed = same;
        changed.title = "changed by Sarah".into();
        changed.rev = 2;
        let new = TodoItem::new("Sarah", "x", NOW);
        let inc = s.apply_from_server(vec![changed, new], &HashSet::new(), 2, &[]);
        assert_eq!(inc.changed_lists, set(&[DEFAULT_LIST]));
        assert_eq!(inc.new_lists, set(&["Sarah"]));
        assert_eq!(s.list("Sarah").unwrap().share, "household");
    }

    #[test]
    fn home_assistant_lists_appear_once_and_stay_unlinked() {
        let mut s = Store::fresh();
        let ha = vec![
            (
                "todo.shopping_list".to_string(),
                "Shopping list".to_string(),
            ),
            ("todo.house".to_string(), "House".to_string()),
            ("todo.weekly".to_string(), "Weekly shop".to_string()),
            ("todo.recipes".to_string(), "Cooking".to_string()),
        ];
        let mut recipe = TodoItem::new("Cooking", "Flour", NOW);
        recipe.id = "abc.shop0123456789abcdef".into();
        recipe.ha_list = Some("todo.recipes".into());
        let inc = s.apply_from_server(vec![recipe], &HashSet::new(), 1, &ha);
        assert!(inc.new_lists.contains("Shopping list") && inc.new_lists.contains("House"));
        assert!(s.list("Shopping list").unwrap().is_shopping());
        assert!(!s.list("House").unwrap().is_shopping());
        assert!(s.list("Weekly shop").unwrap().is_shopping());
        assert!(s.list("Cooking").unwrap().is_shopping());
        assert_eq!(
            s.list("House").unwrap().ha_list.as_deref(),
            Some("todo.house")
        );
        let mut l = s.list("Shopping list").unwrap();
        l.ha_list = None;
        s.update_list("Shopping list", l, NOW);
        s.apply_from_server(vec![], &HashSet::new(), 2, &ha);
        assert!(s.list("Shopping list").unwrap().ha_list.is_none());
        assert_eq!(s.lists().len(), 5);
        assert!(is_recipes_shopping_id("p1.shop0123456789abcdef"));
        assert!(!is_recipes_shopping_id("p1.shop0123456789abcdeF"));
        assert!(!is_recipes_shopping_id("p1.shop0123"));
    }

    #[test]
    fn a_reinstall_takes_the_servers_list_back_instead_of_making_a_second() {
        let mut s = Store::fresh();
        s.add_item(DEFAULT_LIST, "x", true, NOW);
        let mut d = TodoList::new(DEFAULT_LIST);
        d.server_id = Some("list_1".into());
        d.rev = 3;
        d.share = "private".into();
        s.apply_list_defs(&[d], &HashSet::new(), &HashMap::new());
        assert_eq!(s.lists().len(), 1);
        let l = s.list(DEFAULT_LIST).unwrap();
        assert_eq!((l.server_id.as_deref(), l.rev), (Some("list_1"), 3));
        assert_eq!(s.items[0].list_id.as_deref(), Some("list_1"));
    }

    #[test]
    fn leaving_and_joining_again_makes_no_copies() {
        let mut s = Store::fresh();
        let mut house = TodoList::new("House");
        house.server_id = Some("list_h".into());
        house.owner = Some(HOUSEHOLD.into());
        house.rev = 2;
        s.add_list(house.clone());
        let mut theirs = TodoList::new("Sarah's");
        theirs.server_id = Some("list_s".into());
        theirs.owner = Some("sarah".into());
        s.add_list(theirs);
        s.add_item("Sarah's", "hers", true, NOW);
        let i = s.add_item("House", "Bins", true, NOW);
        s.forget_server(NOW + 1);
        assert!(s.list("Sarah's").is_none());
        assert!(s.items(Some("Sarah's")).is_empty());
        let h = s.list("House").unwrap();
        assert_eq!(
            (h.was.as_deref(), h.server_id.clone(), h.owner.clone()),
            (Some("list_h"), None, None)
        );
        assert_eq!((s.since, s.left_at), (0, NOW + 1));
        // joining again: the server's record comes back to the same list
        let mut def = house;
        def.rev = 4;
        s.apply_list_defs(&[def], &HashSet::new(), &HashMap::new());
        let h = s.list("House").unwrap();
        assert_eq!(
            (h.server_id.as_deref(), h.was.clone()),
            (Some("list_h"), None)
        );
        assert_eq!(
            s.lists()
                .iter()
                .filter(|l| l.name.starts_with("House"))
                .count(),
            1
        );
        // the to-do not changed since leaving takes the server's copy
        let mut server = s.item(&i.id).unwrap().clone();
        server.title = "Bins (by Sarah)".into();
        server.rev = 3;
        s.apply_from_server(vec![server], &HashSet::new(), 9, &[]);
        assert_eq!(s.item(&i.id).unwrap().title, "Bins (by Sarah)");
    }

    #[test]
    fn a_change_made_after_leaving_still_goes_up() {
        let mut s = Store::fresh();
        let i = s.add_item(DEFAULT_LIST, "x", true, NOW);
        s.forget_server(NOW + 1);
        let mut c = s.item(&i.id).unwrap().clone();
        c.title = "changed later".into();
        s.update(c, NOW + 5, &bne());
        let mut server = s.item(&i.id).unwrap().clone();
        server.title = "old".into();
        s.apply_from_server(vec![server], &HashSet::new(), 9, &[]);
        assert_eq!(s.item(&i.id).unwrap().title, "changed later");
    }

    #[test]
    fn a_refused_change_comes_back_from_the_server() {
        let mut s = Store::fresh();
        let i = s.add_item(DEFAULT_LIST, "x", true, NOW);
        s.since = 50;
        s.mark_sent(&HashMap::new(), &HashSet::new(), &set(&[&i.id]));
        assert!(s.item(&i.id).is_none());
        assert_eq!(s.since, 0);
        // a refused list: kept, not dirty, and the next sync starts again
        let mut s = Store::fresh();
        synced(&mut s, "House", "list_h");
        s.set_list_flags("House", Some(true), None, None, None);
        s.since = 9;
        s.mark_lists_sent(&HashMap::new(), &set(&["list_h"]));
        assert!(!s.list("House").unwrap().dirty);
        assert_eq!(s.since, 0);
    }

    #[test]
    fn household_names_that_clash_get_a_suffix_here() {
        let mut s = Store::fresh();
        s.add_list(TodoList::new("Groceries"));
        let mut d = TodoList::new("Groceries");
        d.server_id = Some("list_g".into());
        d.owner = Some(HOUSEHOLD.into());
        let mut theirs = TodoList::new("Groceries");
        theirs.server_id = Some("list_s".into());
        theirs.owner = Some("sarah".into());
        let names = HashMap::from([("sarah".to_string(), "Sarah".to_string())]);
        s.apply_list_defs(&[d.clone(), theirs], &HashSet::new(), &names);
        assert!(s.list("Groceries · Household").is_some());
        assert!(s.list("Groceries · Sarah").is_some());
        // it keeps that name while it still clashes (no renaming back and forth)
        s.apply_list_defs(&[d], &HashSet::new(), &names);
        assert!(s.list("Groceries · Household").is_some());
        // deleted on the server: gone, with its to-dos
        s.add_item("Groceries · Household", "milk", true, NOW);
        s.items.iter_mut().for_each(|i| i.dirty = false);
        s.apply_list_defs(&[], &set(&["list_g"]), &names);
        assert!(s.list("Groceries · Household").is_none());
        assert!(s.items(None).is_empty());
    }

    #[test]
    fn a_second_list_of_yours_with_the_same_name_shows_apart() {
        let mut s = Store::fresh();
        synced(&mut s, "Work", "list_a");
        let mut d = TodoList::new("Work");
        d.server_id = Some("list_b".into());
        d.flags_from_server = true;
        d.pinned = true;
        s.apply_list_defs(&[d], &HashSet::new(), &HashMap::new());
        let two = s.list("Work (2)").unwrap();
        assert_eq!(two.name_suffix, " (2)");
        assert!(two.pinned);
    }

    #[test]
    fn import_brings_pins_and_archived_and_remembers_server_records() {
        let mut other = Store::fresh();
        other.add_list(TodoList::new("Shop"));
        other.set_list_flags("Shop", Some(true), None, Some(5), None);
        other.add_item("Shop", "milk", true, NOW);
        let mut onserver = TodoList::new("House · Household");
        onserver.name_suffix = " · Household".into();
        onserver.server_id = Some("list_h".into());
        onserver.owner = Some(HOUSEHOLD.into());
        other.lists.push(onserver);
        let file = Store::read(&other.export_text(), NOW).unwrap();
        let mut s = Store::fresh();
        s.add_list(TodoList::new("shop"));
        s.since = 40;
        let added = s.import_store(&file, NOW + 1);
        assert_eq!(added, 1);
        let shop = s.list("shop").unwrap();
        assert!(shop.pinned);
        assert_eq!(s.items(Some("shop")).len(), 1);
        let house = s.list("House").unwrap();
        assert_eq!(
            (
                house.was.as_deref(),
                house.server_id.clone(),
                house.name_suffix.as_str()
            ),
            (Some("list_h"), None, "")
        );
        assert_eq!((s.since, s.left_at), (0, NOW + 1));
        // twice: nothing more
        assert_eq!(s.import_store(&file, NOW + 2), 0);
    }

    #[test]
    fn the_bin_brings_things_back_whole() {
        let mut s = Store::fresh();
        s.add_list(TodoList::new("House"));
        s.add_item("House", "Bins", true, NOW);
        let e = s.delete_list("House", NOW).unwrap();
        let copy = BinCopy::from_text(&e.data, NOW).unwrap();
        s.restore_from_bin(&copy, NOW + 1);
        assert_eq!(s.items(Some("House")).len(), 1);
        assert!(s.items(Some("House"))[0].dirty);
        // a to-do whose list has gone comes back into a list of that name
        let i = s.add_item("House", "Water", true, NOW);
        let e = s.delete(&i.id, NOW).unwrap();
        s.delete_list("House", NOW);
        s.restore_from_bin(&BinCopy::from_text(&e.data, NOW).unwrap(), NOW);
        assert_eq!(s.items(Some("House")).len(), 1);
    }

    #[test]
    fn lists_from_your_other_device() {
        let mut s = Store::fresh();
        // both made "To do": the same list
        assert_eq!(
            s.list_from_phone("l_other", "To do", 0, false, true, false, NOW)
                .as_deref(),
            Some("l_other")
        );
        assert_eq!(s.lists().len(), 1);
        assert!(s.list(DEFAULT_LIST).unwrap().pinned);
        // a name taken by a list that isn't yours: not taken over
        let mut theirs = TodoList::new("Sarah's");
        theirs.owner = Some("sarah".into());
        s.add_list(theirs);
        assert_eq!(
            s.list_from_phone("l_2", "sarah's", 0, false, false, false, NOW),
            None
        );
        // a rename comes across, to-dos follow
        s.list_from_phone("l_3", "House", 0, false, false, false, NOW);
        s.add_item("House", "Bins", true, NOW);
        s.list_from_phone("l_3", "Home", 0, true, false, false, NOW);
        assert!(s.list("Home").unwrap().is_shopping());
        assert_eq!(s.items(Some("Home")).len(), 1);
        assert_eq!(
            s.list_from_phone("l_4", "  ", 0, false, false, false, NOW),
            None
        );
        // a to-do: its reminder and repeat stay this phone's
        let mut i = s.items(Some("Home"))[0].clone();
        let id = i.id.clone();
        if let Some(h) = s.items.iter_mut().find(|x| x.id == id) {
            h.repeat = Some("daily".into());
            h.remind_before = 60;
        }
        i.title = "Bins out".into();
        i.done = true;
        s.item_from_phone(i);
        let got = s.item(&id).unwrap();
        assert_eq!(
            (got.title.as_str(), got.repeat.clone(), got.remind_before),
            ("Bins out", None, 60)
        );
    }

    #[test]
    fn an_old_installs_things_come_back_once_under_this_installs_name() {
        let mut s = Store::fresh();
        let mut def = TodoList::new("House");
        def.rev = 1;
        s.restore_list("old.l1", "me.old_l1", &def);
        s.restore_list("old.l1", "me.old_l1", &def);
        assert_eq!(s.lists().iter().filter(|l| l.name == "House").count(), 1);
        let mut i = TodoItem::new("House", "Bins", NOW);
        i.id = "me.old_t1".into();
        i.list_id = Some("me.old_l1".into());
        s.restore_item("old.t1", i.clone());
        s.restore_item("old.t1", i);
        assert_eq!(s.items(Some("House")).len(), 1);
        assert!(s.has_record("me.old_l1") && s.has_record("me.old_t1"));
        // a second list of yours with that name shows apart
        let mut s2 = Store::fresh();
        let mut mine = TodoList::new("House");
        mine.server_id = Some("me.l9".into());
        mine.rev = 4;
        s2.add_list(mine);
        s2.restore_list("old.l1", "me.old_l1", &def);
        assert!(s2.list("House (2)").is_some());
        s2.drop_record("me.old_l1");
        assert!(s2.list("House (2)").is_none());
    }

    #[test]
    fn list_records_on_the_server() {
        let mut s = Store::fresh();
        let mut local = TodoList::new("Secret");
        local.local = true;
        s.add_list(local);
        s.add_item(DEFAULT_LIST, "x", true, NOW);
        s.add_item("Secret", "y", true, NOW);
        s.ensure_list_records();
        let l = s.list(DEFAULT_LIST).unwrap();
        assert!(l.server_id.as_deref().unwrap().starts_with("list_"));
        assert!(s.list("Secret").unwrap().server_id.is_none());
        assert_eq!(s.lists_to_send().len(), 1);
        let send = s.items_to_send();
        assert_eq!(send.len(), 1);
        assert_eq!(send[0].list_id, l.server_id);
        // pinned lists go once
        s.mark_lists_sent(
            &HashMap::from([(l.server_id.clone().unwrap(), 1)]),
            &HashSet::new(),
        );
        s.lists.iter_mut().for_each(|l| l.pinned = true);
        s.flags_to_server();
        assert_eq!(s.lists_to_send().len(), 1);
    }
}
