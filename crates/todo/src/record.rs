//! The two kinds of thing To Do keeps, exactly as 0.20.4's `TodoList` and `TodoItem` (`TodoStore.kt`): every
//! field, its default, and the order 0.20.4 writes them in. Fields this version doesn't know are kept (so a newer
//! phone's data isn't lost on the way through), and a null reads as "no value" (null clears a field).
//!
//! Three shapes each:
//! - the file (`todo.json`, a backup, an export): [`TodoList::to_file_json`] / [`TodoList::from_file_json`];
//! - a Plenty Connect record's `data` (collection `todo`): [`list_data`], [`list_from`], [`to_data`], [`from_data`];
//! - Sync with another device and folder sync: [`phone_list_data`] and [`phone_item_data`].

use serde_json::{Map, Value};

use crate::json::{decimal, opt_bool, opt_f64, opt_i32, opt_i64, opt_str};

/// The list every new phone starts with (made once, never again on a reinstall or a rejoin).
pub const DEFAULT_LIST: &str = "To do";
/// The name a deleted list waits under until the server knows (no list can be called this).
pub const GONE: &str = "\u{0}gone:";
/// The longest a list's name can be.
pub const MAX_NAME: usize = 200;
/// The longest a to-do's title can be (text, files, other phones).
pub const MAX_TITLE: usize = 2000;
/// The most lines a text import reads.
pub const MAX_LINES: usize = 5000;
/// The suffix a household list has on this phone when its name clashes.
pub const HOUSEHOLD_SUFFIX: &str = " · Household";

/// `share` values: only you.
pub const PRIVATE: &str = "private";
/// `share` values: the household.
pub const HOUSEHOLD: &str = "household";
/// A list's `kind`: an ordinary list.
pub const KIND_TODO: &str = "todo";
/// A list's `kind`: a shopping list (the Shopping tab).
pub const KIND_SHOPPING: &str = "shopping";
/// A list record's `data.kind` on Plenty Connect.
pub const KIND_LIST: &str = "list";

/// A list (0.20.4's `TodoList`).
#[derive(Debug, Clone, PartialEq)]
pub struct TodoList {
    /// Its name on this phone (with [`TodoList::name_suffix`] when it clashes).
    pub name: String,
    /// Its colour as an Android colour int (0: automatic, from the name).
    pub color: i64,
    /// Who it's shared with (`private`, `household`, `household:view`, `people:…`).
    pub share: String,
    /// The Home Assistant to-do list (entity) it's kept in step with.
    pub ha_list: Option<String>,
    /// Its place in the Custom order.
    pub order: i64,
    /// `todo` or `shopping`.
    pub kind: String,
    /// Pinned to the top.
    pub pinned: bool,
    /// Tucked away in Archived.
    pub archived: bool,
    /// Its own record on Plenty Connect.
    pub server_id: Option<String>,
    /// Who owns it on Plenty Connect: `None` for you, `household`, or another person's id.
    pub owner: Option<String>,
    /// Kept on this phone only (never sent, can't be shared).
    pub local: bool,
    /// Added to the name on this phone when it clashes (" · Household", " · Emily", " (2)").
    pub name_suffix: String,
    /// The server's revision.
    pub rev: i64,
    /// Changed here, waiting to be sent.
    pub dirty: bool,
    /// Deleted here, waiting for the server to hear.
    pub deleted: bool,
    /// After leaving Plenty Connect: its record id there.
    pub was: Option<String>,
    /// Read from a server record that says whether it's pinned and archived (never saved).
    pub flags_from_server: bool,
    /// Its own id on this phone, the same on your other devices.
    pub key: String,
    /// Read from a server record that says whether it's a shopping list (never saved).
    pub kind_from_server: bool,
    /// Fields this version doesn't know, kept as they came.
    pub extra: Map<String, Value>,
}

impl TodoList {
    /// A list with this name and every other field at 0.20.4's default.
    pub fn new(name: &str) -> Self {
        TodoList {
            name: name.to_string(),
            color: 0,
            share: PRIVATE.into(),
            ha_list: None,
            order: 0,
            kind: KIND_TODO.into(),
            pinned: false,
            archived: false,
            server_id: None,
            owner: None,
            local: false,
            name_suffix: String::new(),
            rev: 0,
            dirty: false,
            deleted: false,
            was: None,
            flags_from_server: false,
            key: String::new(),
            kind_from_server: false,
            extra: Map::new(),
        }
    }

    /// A shopping list (shown only in Shopping).
    pub fn is_shopping(&self) -> bool {
        self.kind == KIND_SHOPPING
    }

    /// The household's list.
    pub fn is_household(&self) -> bool {
        self.owner.as_deref() == Some(HOUSEHOLD)
    }

    /// Shared with anyone (the household, or some people).
    pub fn is_shared(&self) -> bool {
        crate::access::Share::parse(&self.share).is_shared()
    }

    /// Someone else's list, shared with you.
    pub fn is_theirs(&self) -> bool {
        self.owner.as_ref().is_some_and(|o| o != HOUSEHOLD)
    }

    /// Its name without the suffix this phone added.
    pub fn plain_name(&self) -> &str {
        self.name
            .strip_suffix(self.name_suffix.as_str())
            .unwrap_or(&self.name)
    }

    /// Where it's kept, for the share sheet.
    pub fn place(&self) -> Place {
        if self.local {
            Place::Device
        } else if self.is_shared() {
            Place::Family
        } else {
            Place::Account
        }
    }

    /// The file's shape, field for field as 0.20.4 writes it (with `extras`, the fields kept from elsewhere too).
    pub fn to_file_json(&self, extras: bool) -> Value {
        let mut o = Map::new();
        o.insert("name".into(), Value::from(self.name.as_str()));
        o.insert("color".into(), Value::from(self.color));
        o.insert("share".into(), Value::from(self.share.as_str()));
        o.insert("haList".into(), opt(&self.ha_list));
        o.insert("order".into(), Value::from(self.order));
        o.insert("kind".into(), Value::from(self.kind.as_str()));
        o.insert("pinned".into(), Value::from(self.pinned));
        o.insert("archived".into(), Value::from(self.archived));
        o.insert("serverId".into(), opt(&self.server_id));
        o.insert("owner".into(), opt(&self.owner));
        o.insert("local".into(), Value::from(self.local));
        o.insert("nameSuffix".into(), Value::from(self.name_suffix.as_str()));
        o.insert("rev".into(), Value::from(self.rev));
        o.insert("dirty".into(), Value::from(self.dirty));
        o.insert("deleted".into(), Value::from(self.deleted));
        o.insert("was".into(), opt(&self.was));
        o.insert("key".into(), Value::from(self.key.as_str()));
        if extras {
            add_extras(&mut o, &self.extra);
        }
        Value::Object(o)
    }

    /// From the file's shape. A list with no name is skipped (`None`), as 0.20.4 couldn't read one.
    pub fn from_file_json(v: &Value) -> Option<TodoList> {
        let o = v.as_object()?;
        let name = opt_str(o, "name")?;
        let mut l = TodoList::new(&name);
        l.color = opt_i32(o, "color").unwrap_or(0);
        l.share = opt_str(o, "share").unwrap_or_else(|| PRIVATE.into());
        l.ha_list = opt_str(o, "haList");
        l.order = opt_i32(o, "order").unwrap_or(0);
        l.kind = opt_str(o, "kind").unwrap_or_else(|| KIND_TODO.into());
        l.pinned = opt_bool(o, "pinned").unwrap_or(false);
        l.archived = opt_bool(o, "archived").unwrap_or(false);
        l.server_id = opt_str(o, "serverId");
        l.owner = opt_str(o, "owner");
        l.local = opt_bool(o, "local").unwrap_or(false);
        l.name_suffix = opt_str(o, "nameSuffix").unwrap_or_default();
        l.rev = opt_i64(o, "rev").unwrap_or(0);
        l.dirty = opt_bool(o, "dirty").unwrap_or(false);
        l.deleted = opt_bool(o, "deleted").unwrap_or(false);
        l.was = opt_str(o, "was");
        l.key = opt_str(o, "key").unwrap_or_default();
        l.extra = extras(o, LIST_FIELDS);
        Some(l)
    }
}

/// Where a list is kept (the share sheet's three places).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// On your account (Plenty Connect, backups, your other devices).
    Account,
    /// Shared with the household or some people.
    Family,
    /// This phone only.
    Device,
}

/// A to-do (0.20.4's `TodoItem`).
#[derive(Debug, Clone, PartialEq)]
pub struct TodoItem {
    /// Its id (`t_` and 20 letters for one made here).
    pub id: String,
    /// The name of its list.
    pub list: String,
    /// What needs doing.
    pub title: String,
    /// Ticked.
    pub done: bool,
    /// When it's due (ms). With [`TodoItem::due_date`] set, the start of that day.
    pub due: Option<i64>,
    /// The day it's due with no time ("YYYY-MM-DD").
    pub due_date: Option<String>,
    /// Notes.
    pub notes: Option<String>,
    /// Its place in its list.
    pub order: f64,
    /// Remind me (this phone's own).
    pub remind: bool,
    /// Minutes before the due time (0, 10 or 60; this phone's own).
    pub remind_before: i64,
    /// `daily`, `weekdays`, `weekly`, `fortnightly`, `monthly`, `yearly` (this phone's own).
    pub repeat: Option<String>,
    /// Who changed it last, when it wasn't this phone.
    pub by: Option<String>,
    /// When it was last changed (ms).
    pub updated: i64,
    /// The server's revision.
    pub rev: i64,
    /// Changed here, waiting to be sent.
    pub dirty: bool,
    /// Deleted here, waiting for the server to hear.
    pub deleted: bool,
    /// Shared as its list is.
    pub share: String,
    /// Its id in Home Assistant.
    pub ha: Option<String>,
    /// The Home Assistant list it's on.
    pub ha_list: Option<String>,
    /// On a list with a record on Plenty Connect: that record's id.
    pub list_id: Option<String>,
    /// Fields this version doesn't know, kept as they came.
    pub extra: Map<String, Value>,
}

impl TodoItem {
    /// A new to-do (a new id, waiting to be sent), changed at `now_ms`.
    pub fn new(list: &str, title: &str, now_ms: i64) -> Self {
        TodoItem {
            id: crate::ids::new_item_id(),
            list: list.to_string(),
            title: title.to_string(),
            done: false,
            due: None,
            due_date: None,
            notes: None,
            order: 0.0,
            remind: true,
            remind_before: 0,
            repeat: None,
            by: None,
            updated: now_ms,
            rev: 0,
            dirty: true,
            deleted: false,
            share: PRIVATE.into(),
            ha: None,
            ha_list: None,
            list_id: None,
            extra: Map::new(),
        }
    }

    /// The file's shape, field for field as 0.20.4 writes it.
    pub fn to_file_json(&self, extras: bool) -> Value {
        let mut o = Map::new();
        o.insert("id".into(), Value::from(self.id.as_str()));
        o.insert("list".into(), Value::from(self.list.as_str()));
        o.insert("title".into(), Value::from(self.title.as_str()));
        o.insert("done".into(), Value::from(self.done));
        o.insert(
            "due".into(),
            self.due.map(Value::from).unwrap_or(Value::Null),
        );
        o.insert("dueDate".into(), opt(&self.due_date));
        o.insert("notes".into(), opt(&self.notes));
        o.insert("order".into(), decimal(self.order));
        o.insert("remind".into(), Value::from(self.remind));
        o.insert("remindBefore".into(), Value::from(self.remind_before));
        o.insert("repeat".into(), opt(&self.repeat));
        o.insert("by".into(), opt(&self.by));
        o.insert("updated".into(), Value::from(self.updated));
        o.insert("rev".into(), Value::from(self.rev));
        o.insert("dirty".into(), Value::from(self.dirty));
        o.insert("deleted".into(), Value::from(self.deleted));
        o.insert("share".into(), Value::from(self.share.as_str()));
        o.insert("ha".into(), opt(&self.ha));
        o.insert("haList".into(), opt(&self.ha_list));
        o.insert("listId".into(), opt(&self.list_id));
        if extras {
            add_extras(&mut o, &self.extra);
        }
        Value::Object(o)
    }

    /// From the file's shape. One with no list or title is skipped; a missing id gets a new one and a missing
    /// time of change is `now_ms`, as 0.20.4's defaults did.
    pub fn from_file_json(v: &Value, now_ms: i64) -> Option<TodoItem> {
        let o = v.as_object()?;
        let list = opt_str(o, "list")?;
        let title = opt_str(o, "title")?;
        let mut i = TodoItem::new(&list, &title, now_ms);
        if let Some(id) = opt_str(o, "id") {
            i.id = id;
        }
        i.done = opt_bool(o, "done").unwrap_or(false);
        i.due = opt_i64(o, "due");
        i.due_date = opt_str(o, "dueDate");
        i.notes = opt_str(o, "notes");
        i.order = opt_f64(o, "order").unwrap_or(0.0);
        i.remind = opt_bool(o, "remind").unwrap_or(true);
        i.remind_before = opt_i32(o, "remindBefore").unwrap_or(0);
        i.repeat = opt_str(o, "repeat");
        i.by = opt_str(o, "by");
        i.updated = opt_i64(o, "updated").unwrap_or(now_ms);
        i.rev = opt_i64(o, "rev").unwrap_or(0);
        i.dirty = opt_bool(o, "dirty").unwrap_or(true);
        i.deleted = opt_bool(o, "deleted").unwrap_or(false);
        i.share = opt_str(o, "share").unwrap_or_else(|| PRIVATE.into());
        i.ha = opt_str(o, "ha");
        i.ha_list = opt_str(o, "haList");
        i.list_id = opt_str(o, "listId");
        i.extra = extras(o, ITEM_FIELDS);
        Some(i)
    }
}

/// The file's list fields (the rest are kept as extras).
const LIST_FIELDS: &[&str] = &[
    "name",
    "color",
    "share",
    "haList",
    "order",
    "kind",
    "pinned",
    "archived",
    "serverId",
    "owner",
    "local",
    "nameSuffix",
    "rev",
    "dirty",
    "deleted",
    "was",
    "key",
];

/// The file's to-do fields.
const ITEM_FIELDS: &[&str] = &[
    "id",
    "list",
    "title",
    "done",
    "due",
    "dueDate",
    "notes",
    "order",
    "remind",
    "remindBefore",
    "repeat",
    "by",
    "updated",
    "rev",
    "dirty",
    "deleted",
    "share",
    "ha",
    "haList",
    "listId",
];

/// A server list record's own fields.
const LIST_DATA_FIELDS: &[&str] = &[
    "kind", "name", "list", "color", "shopping", "type", "pinned", "archived",
];

/// A server to-do record's own fields.
const ITEM_DATA_FIELDS: &[&str] = &[
    "list", "listId", "title", "done", "due", "dueDate", "notes", "order", "ha", "haList",
    "shopping",
];

fn opt(v: &Option<String>) -> Value {
    v.as_deref().map(Value::from).unwrap_or(Value::Null)
}

/// The fields of `o` not in `known`, nulls left out (null clears).
pub fn extras(o: &Map<String, Value>, known: &[&str]) -> Map<String, Value> {
    o.iter()
        .filter(|(k, v)| !v.is_null() && !known.contains(&k.as_str()))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

fn add_extras(o: &mut Map<String, Value>, extra: &Map<String, Value>) {
    for (k, v) in extra {
        if !o.contains_key(k) {
            o.insert(k.clone(), v.clone());
        }
    }
}

/// An Android colour int as `#RRGGBB` (0.20.4: `String.format("#%06X", color and 0xFFFFFF)`).
pub fn colour_hex(color: i64) -> String {
    format!("#{:06X}", color & 0xFF_FFFF)
}

/// `#RRGGBB` or `#AARRGGBB` as an Android colour int (Android's `Color.parseColor`); anything else is 0.
pub fn parse_colour(s: &str) -> i64 {
    let Some(hex) = s.strip_prefix('#') else {
        return 0;
    };
    let Ok(n) = u32::from_str_radix(hex, 16) else {
        return 0;
    };
    let argb = match hex.len() {
        6 => n | 0xFF00_0000,
        8 => n,
        _ => return 0,
    };
    // as Java's int
    i64::from(argb as i32)
}

/// A list's name as the server knows it: without this phone's suffix, or " · Household".
pub fn server_name(l: &TodoList) -> String {
    let n = l.plain_name();
    n.strip_suffix(HOUSEHOLD_SUFFIX).unwrap_or(n).to_string()
}

/// A list's record `data` for Plenty Connect (0.20.4's `TodoSync.listData`), with its kept fields.
pub fn list_data(l: &TodoList) -> Map<String, Value> {
    let mut o = Map::new();
    o.insert("kind".into(), Value::from(KIND_LIST));
    let name = server_name(l);
    o.insert("name".into(), Value::from(name.as_str()));
    o.insert("list".into(), Value::from(name));
    if l.color != 0 {
        o.insert("color".into(), Value::from(colour_hex(l.color)));
    }
    // 0.20.0 servers show shopping lists in their own view (shopping: true); "type" for older ones
    o.insert("shopping".into(), Value::from(l.is_shopping()));
    if l.is_shopping() {
        o.insert("type".into(), Value::from(KIND_SHOPPING));
    }
    // your own lists: their pin and Archived (others' lists keep these on each phone)
    if l.owner.is_none() && l.ha_list.is_none() {
        o.insert("pinned".into(), Value::from(l.pinned));
        o.insert("archived".into(), Value::from(l.archived));
    }
    add_extras(&mut o, &l.extra);
    o
}

/// A list from a server record (0.20.4's `TodoSync.listFrom`): `share`, `owner` and `rev` are the record's own;
/// `me` is this person's id (your own lists from your other phones are just yours).
pub fn list_from(
    id: &str,
    d: &Map<String, Value>,
    share: Option<&str>,
    owner: Option<&str>,
    rev: i64,
    me: Option<&str>,
) -> TodoList {
    let name = opt_str(d, "name")
        .or_else(|| opt_str(d, "list"))
        .unwrap_or_else(|| DEFAULT_LIST.into());
    let mut l = TodoList::new(&name);
    l.color = d
        .get("color")
        .and_then(Value::as_str)
        .map(parse_colour)
        .unwrap_or(0);
    l.share = share.unwrap_or(HOUSEHOLD).to_string();
    l.server_id = Some(id.to_string());
    l.owner = owner.filter(|o| Some(*o) != me).map(str::to_string);
    l.rev = rev;
    let shopping = d.get("shopping").and_then(Value::as_bool) == Some(true)
        || d.get("type").and_then(Value::as_str) == Some(KIND_SHOPPING);
    l.kind = if shopping { KIND_SHOPPING } else { KIND_TODO }.into();
    l.pinned = d.get("pinned").and_then(Value::as_bool) == Some(true);
    l.archived = d.get("archived").and_then(Value::as_bool) == Some(true);
    l.flags_from_server = d.contains_key("archived") || d.contains_key("pinned");
    l.kind_from_server = d
        .get("shopping")
        .is_some_and(|v| !v.is_array() && !v.is_object());
    l.extra = extras(d, LIST_DATA_FIELDS);
    l
}

/// A to-do's record `data` for Plenty Connect (0.20.4's `TodoSync.toData`), with its kept fields.
pub fn to_data(item: &TodoItem, list: Option<&TodoList>) -> Map<String, Value> {
    let mut o = Map::new();
    let name = match list {
        Some(l) if l.server_id.is_some() => {
            let n = item
                .list
                .strip_suffix(l.name_suffix.as_str())
                .unwrap_or(&item.list);
            n.strip_suffix(HOUSEHOLD_SUFFIX).unwrap_or(n).to_string()
        }
        _ => item.list.clone(),
    };
    o.insert("list".into(), Value::from(name));
    if let Some(id) = list
        .and_then(|l| l.server_id.clone())
        .or(item.list_id.clone())
    {
        o.insert("listId".into(), Value::from(id));
    }
    o.insert("title".into(), Value::from(item.title.as_str()));
    o.insert("done".into(), Value::from(item.done));
    if let Some(d) = item.due {
        o.insert("due".into(), Value::from(d));
    }
    if let Some(d) = &item.due_date {
        o.insert("dueDate".into(), Value::from(d.as_str()));
    }
    if let Some(n) = &item.notes {
        o.insert("notes".into(), Value::from(n.as_str()));
    }
    o.insert("order".into(), decimal(item.order));
    if let Some(h) = &item.ha {
        o.insert("ha".into(), Value::from(h.as_str()));
    }
    if let Some(h) = &item.ha_list {
        o.insert("haList".into(), Value::from(h.as_str()));
    }
    // on a shopping list: the web page shows it with the shopping (Plenty Recipes adds its items the same way)
    if list.is_some_and(TodoList::is_shopping) {
        o.insert("shopping".into(), Value::from(true));
    }
    add_extras(&mut o, &item.extra);
    o
}

/// A to-do from a server record (0.20.4's `TodoSync.fromData`): not dirty, at the record's revision and share.
/// `now_ms` is its time of change (0.20.4 used the time it arrived).
pub fn from_data(id: &str, d: &Map<String, Value>, rev: i64, share: &str, now_ms: i64) -> TodoItem {
    let list = opt_str(d, "list").unwrap_or_else(|| DEFAULT_LIST.into());
    let title = opt_str(d, "title").unwrap_or_default();
    let mut i = TodoItem::new(&list, &title, now_ms);
    i.id = id.to_string();
    i.done = d.get("done").and_then(Value::as_bool) == Some(true)
        || d.get("done").and_then(Value::as_str) == Some("true");
    i.due = opt_i64(d, "due");
    i.due_date = opt_str(d, "dueDate");
    i.notes = opt_str(d, "notes");
    i.order = opt_f64(d, "order").unwrap_or(0.0);
    i.ha = opt_str(d, "ha");
    i.ha_list = opt_str(d, "haList");
    i.list_id = opt_str(d, "listId");
    i.rev = rev;
    i.dirty = false;
    i.share = share.to_string();
    i.extra = extras(d, ITEM_DATA_FIELDS);
    i
}

/// A list for your other device (0.20.4's `TodoPhoneSync.listData`).
pub fn phone_list_data(l: &TodoList) -> Map<String, Value> {
    let mut o = Map::new();
    o.insert("kind".into(), Value::from(KIND_LIST));
    o.insert("key".into(), Value::from(l.key.as_str()));
    o.insert("name".into(), Value::from(l.name.as_str()));
    o.insert("color".into(), Value::from(l.color));
    o.insert("shopping".into(), Value::from(l.is_shopping()));
    o.insert("pinned".into(), Value::from(l.pinned));
    o.insert("archived".into(), Value::from(l.archived));
    o
}

/// A to-do for your other device (0.20.4's `TodoPhoneSync.itemData`): no reminders or repeats.
pub fn phone_item_data(item: &TodoItem, list: &TodoList) -> Map<String, Value> {
    let mut o = Map::new();
    o.insert("key".into(), Value::from(item.id.as_str()));
    o.insert("listId".into(), Value::from(list.key.as_str()));
    o.insert("title".into(), Value::from(item.title.as_str()));
    o.insert("done".into(), Value::from(item.done));
    if let Some(d) = item.due {
        o.insert("due".into(), Value::from(d));
    }
    if let Some(d) = &item.due_date {
        o.insert("dueDate".into(), Value::from(d.as_str()));
    }
    if let Some(n) = &item.notes {
        o.insert("notes".into(), Value::from(n.as_str()));
    }
    o.insert("order".into(), decimal(item.order));
    o.insert("updated".into(), Value::from(item.updated));
    o
}

/// The kind of a `todo` record, from its `data`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `data.kind: "list"`.
    List,
    /// Anything else: a to-do.
    Todo,
}

impl Kind {
    /// From a record's data.
    pub fn of(data: &Map<String, Value>) -> Kind {
        if data.get("kind").and_then(Value::as_str) == Some(KIND_LIST) {
            Kind::List
        } else {
            Kind::Todo
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn obj(v: Value) -> Map<String, Value> {
        v.as_object().cloned().unwrap_or_default()
    }

    #[test]
    fn defaults_as_0_20_4() {
        let l = TodoList::new("House");
        assert_eq!(
            crate::json::kotlin_text(&l.to_file_json(false)),
            r#"{"name":"House","color":0,"share":"private","haList":null,"order":0,"kind":"todo","pinned":false,"archived":false,"serverId":null,"owner":null,"local":false,"nameSuffix":"","rev":0,"dirty":false,"deleted":false,"was":null,"key":""}"#
        );
        let mut i = TodoItem::new("House", "Bins", 5);
        i.id = "t_1".into();
        assert_eq!(
            crate::json::kotlin_text(&i.to_file_json(false)),
            r#"{"id":"t_1","list":"House","title":"Bins","done":false,"due":null,"dueDate":null,"notes":null,"order":0.0,"remind":true,"remindBefore":0,"repeat":null,"by":null,"updated":5,"rev":0,"dirty":true,"deleted":false,"share":"private","ha":null,"haList":null,"listId":null}"#
        );
    }

    #[test]
    fn unknown_fields_are_kept_and_null_clears() {
        let v = json!({"name": "House", "color": null, "future": {"x": 1}, "nothing": null, "pinned": "true"});
        let l = TodoList::from_file_json(&v).unwrap();
        assert_eq!(l.color, 0);
        assert!(l.pinned);
        assert_eq!(l.extra.get("future"), Some(&json!({"x": 1})));
        assert!(!l.extra.contains_key("nothing"));
        assert!(l.to_file_json(true).get("future").is_some());
        assert!(l.to_file_json(false).get("future").is_none());
        let i = TodoItem::from_file_json(
            &json!({"list": "House", "title": "Bins", "notes": null, "order": "2.5", "later": 1}),
            9,
        )
        .unwrap();
        assert_eq!((i.notes, i.order, i.updated, i.dirty), (None, 2.5, 9, true));
        assert!(i.id.starts_with("t_"));
        assert_eq!(i.extra.get("later"), Some(&json!(1)));
        // no name, no list or title: not a thing 0.20.4 could read
        assert!(TodoList::from_file_json(&json!({"color": 1})).is_none());
        assert!(TodoItem::from_file_json(&json!({"title": "x"}), 0).is_none());
        assert!(TodoItem::from_file_json(&json!("x"), 0).is_none());
    }

    #[test]
    fn colours() {
        assert_eq!(colour_hex(0xFFFF_F1B8_u32 as i32 as i64), "#FFF1B8");
        assert_eq!(parse_colour("#FFF1B8"), 0xFFFF_F1B8_u32 as i32 as i64);
        assert_eq!(parse_colour("#80FFF1B8"), 0x80FF_F1B8_u32 as i32 as i64);
        for bad in ["", "FFF1B8", "#FFF", "#GGGGGG", "#FFFFFFFFFF"] {
            assert_eq!(parse_colour(bad), 0, "{bad}");
        }
    }

    #[test]
    fn list_records_both_ways() {
        let mut l = TodoList::new("Groceries · Household");
        l.name_suffix = HOUSEHOLD_SUFFIX.into();
        l.kind = KIND_SHOPPING.into();
        l.color = parse_colour("#D5F0DB");
        l.owner = Some(HOUSEHOLD.into());
        l.extra.insert("icon".into(), json!("cart"));
        let d = list_data(&l);
        assert_eq!(
            Value::Object(d.clone()),
            json!({"kind": "list", "name": "Groceries", "list": "Groceries", "color": "#D5F0DB", "shopping": true,
                   "type": "shopping", "icon": "cart"})
        );
        let back = list_from(
            "list_1",
            &d,
            Some("household:view"),
            Some("household"),
            4,
            Some("p1"),
        );
        assert_eq!(back.name, "Groceries");
        assert!(back.is_shopping() && back.is_household() && back.kind_from_server);
        assert!(!back.flags_from_server);
        assert_eq!((back.rev, back.color), (4, l.color));
        assert_eq!(back.extra.get("icon"), Some(&json!("cart")));
        // your own list: pinned and archived go, and you are not its "owner" here
        let mut mine = TodoList::new("House");
        mine.pinned = true;
        let d = list_data(&mine);
        assert_eq!(d.get("pinned"), Some(&json!(true)));
        assert_eq!(d.get("archived"), Some(&json!(false)));
        assert!(d.get("color").is_none() && d.get("type").is_none());
        let back = list_from("list_2", &d, None, Some("p1"), 1, Some("p1"));
        assert_eq!(back.owner, None);
        assert_eq!(back.share, "household");
        assert!(back.pinned && back.flags_from_server);
        // an old record: "type": "shopping", no name
        let old = list_from(
            "o",
            &obj(json!({"kind": "list", "type": "shopping"})),
            None,
            None,
            0,
            None,
        );
        assert!(old.is_shopping() && !old.kind_from_server);
        assert_eq!(old.name, DEFAULT_LIST);
    }

    #[test]
    fn todo_records_both_ways() {
        let mut list = TodoList::new("House · Household");
        list.name_suffix = HOUSEHOLD_SUFFIX.into();
        list.server_id = Some("list_h".into());
        let mut i = TodoItem::new("House · Household", "Bins", 1);
        i.due = Some(100);
        i.notes = Some("Wheelie bins".into());
        i.order = -1.0;
        i.repeat = Some("weekly".into());
        i.extra.insert("photo".into(), json!("x"));
        let d = to_data(&i, Some(&list));
        assert_eq!(
            Value::Object(d.clone()),
            json!({"list": "House", "listId": "list_h", "title": "Bins", "done": false, "due": 100,
                   "notes": "Wheelie bins", "order": -1.0, "photo": "x"})
        );
        let back = from_data("t_9", &d, 7, "household", 50);
        assert_eq!(
            (back.id.as_str(), back.list.as_str(), back.rev),
            ("t_9", "House", 7)
        );
        assert_eq!(back.repeat, None); // repeats never travel
        assert!(!back.dirty);
        assert_eq!(back.extra.get("photo"), Some(&json!("x")));
        // a shopping list's items say so; null clears; a missing list is "To do"
        let mut shop = TodoList::new("Groceries");
        shop.kind = KIND_SHOPPING.into();
        assert_eq!(to_data(&i, Some(&shop)).get("shopping"), Some(&json!(true)));
        assert!(to_data(&i, None).get("shopping").is_none());
        let cleared = from_data(
            "t",
            &obj(json!({"title": "x", "notes": null, "due": null})),
            0,
            "private",
            0,
        );
        assert_eq!(
            (cleared.notes, cleared.due, cleared.list.as_str()),
            (None, None, DEFAULT_LIST)
        );
    }

    #[test]
    fn phone_shapes() {
        let mut l = TodoList::new("House");
        l.key = "l_1".into();
        let mut i = TodoItem::new("House", "Bins", 3);
        i.id = "t_1".into();
        i.due_date = Some("2026-12-14".into());
        i.due = Some(10);
        assert_eq!(
            Value::Object(phone_list_data(&l)),
            json!({"kind": "list", "key": "l_1", "name": "House", "color": 0, "shopping": false, "pinned": false,
                   "archived": false})
        );
        assert_eq!(
            Value::Object(phone_item_data(&i, &l)),
            json!({"key": "t_1", "listId": "l_1", "title": "Bins", "done": false, "due": 10,
                   "dueDate": "2026-12-14", "order": 0.0, "updated": 3})
        );
        assert_eq!(Kind::of(&phone_list_data(&l)), Kind::List);
        assert_eq!(Kind::of(&phone_item_data(&i, &l)), Kind::Todo);
    }
}
