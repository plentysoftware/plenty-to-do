//! Plenty Connect for To Do (0.20.4's `TodoSync`, protocol v1 unchanged): collection `todo`, holding each to-do and
//! each list made on your account or by an admin (`data.kind: "list"`). This builds the changes to send and reads
//! the changes that come, so Plenty Core's sync only carries them.
//!
//! "What this app sends" (the family's pattern, from Plenty Clock): one switch per kind of thing, all on. Off means
//! that kind is neither sent nor taken. Plenty Connect, Sync with another device and folder sync all go through
//! [`Sends`], so they follow the same switches. Lists kept on this phone only never go, whatever the switches.

use serde_json::{Map, Value};

use crate::access::{can_share, Me};
use crate::json::opt_str;
use crate::record::{
    from_data, list_data, list_from, to_data, Kind, TodoItem, TodoList, HOUSEHOLD, KIND_SHOPPING,
};
use crate::store::Store;
use crate::words::{count, w};

/// The Plenty Connect collection.
pub const COLLECTION: &str = "todo";
/// The app's name for backups on Plenty Connect (`/api/v1/backups?app=todo`).
pub const BACKUP_APP: &str = "todo";
/// How many changes go in one request.
pub const BATCH: usize = 500;
/// How many changes are asked for at a time (`/api/v1/sync?c=todo&since=…&limit=500`).
pub const PULL_LIMIT: usize = 500;

/// One of the switches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendKind {
    /// Lists and their to-dos (not shopping lists).
    Lists,
    /// Shopping lists and their items.
    Shopping,
    /// To Do's settings.
    Settings,
}

impl SendKind {
    /// The three, in the page's order.
    pub const ALL: [SendKind; 3] = [SendKind::Lists, SendKind::Shopping, SendKind::Settings];

    /// Its key, for keeping the switch.
    pub fn key(self) -> &'static str {
        match self {
            SendKind::Lists => "lists",
            SendKind::Shopping => "shopping",
            SendKind::Settings => "settings",
        }
    }

    /// Its words on the page.
    pub fn words(self) -> String {
        w(match self {
            SendKind::Lists => "td_sends_lists",
            SendKind::Shopping => "td_sends_shopping",
            SendKind::Settings => "td_sends_settings",
        })
    }
}

/// The switches. All on by default (and on takeover).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sends {
    /// Lists and their to-dos.
    pub lists: bool,
    /// Shopping lists and their items.
    pub shopping: bool,
    /// To Do's settings.
    pub settings: bool,
}

impl Default for Sends {
    fn default() -> Self {
        Sends {
            lists: true,
            shopping: true,
            settings: true,
        }
    }
}

impl Sends {
    /// Whether a switch is on.
    pub fn is_on(&self, k: SendKind) -> bool {
        match k {
            SendKind::Lists => self.lists,
            SendKind::Shopping => self.shopping,
            SendKind::Settings => self.settings,
        }
    }

    /// Turns a switch on or off.
    pub fn set(&mut self, k: SendKind, on: bool) {
        match k {
            SendKind::Lists => self.lists = on,
            SendKind::Shopping => self.shopping = on,
            SendKind::Settings => self.settings = on,
        }
    }

    /// Nothing at all goes.
    pub fn none(&self) -> bool {
        SendKind::ALL.iter().all(|k| !self.is_on(*k))
    }

    /// Whether a list (and so its to-dos) may go or come. Never one kept on this phone only.
    pub fn allows_list(&self, l: &TodoList) -> bool {
        !l.local
            && self.is_on(if l.is_shopping() {
                SendKind::Shopping
            } else {
                SendKind::Lists
            })
    }

    /// Whether a to-do may go or come (by its list here; a to-do on a list not here goes as an ordinary one).
    pub fn allows_item(&self, item: &TodoItem, store: &Store) -> bool {
        match store.list(&item.list) {
            Some(l) => self.allows_list(&l),
            None => self.lists,
        }
    }

    /// Whether a record's data from elsewhere may be taken: a list by its `shopping` (or old `type`), a to-do
    /// by its `shopping`.
    pub fn allows_data(&self, data: &Map<String, Value>) -> bool {
        let shopping = data.get("shopping").and_then(Value::as_bool) == Some(true)
            || data.get("type").and_then(Value::as_str) == Some(KIND_SHOPPING);
        self.is_on(if shopping {
            SendKind::Shopping
        } else {
            SendKind::Lists
        })
    }

    /// The lists to send, as these switches allow.
    pub fn lists_to_send(&self, store: &Store) -> Vec<TodoList> {
        store
            .lists_to_send()
            .into_iter()
            .filter(|l| self.allows_list(l))
            .collect()
    }

    /// The to-dos to send, as these switches allow.
    pub fn items_to_send(&self, store: &Store) -> Vec<TodoItem> {
        store
            .items_to_send()
            .into_iter()
            .filter(|i| self.allows_item(i, store))
            .collect()
    }
}

/// A list's change for `POST /api/v1/sync` (0.20.4's): `{c, id, base, owner?, share?, deleted, data?}`. Only the
/// owner says who it's shared with. `None` for a list with no record id.
pub fn list_change(l: &TodoList, me: &Me) -> Option<Value> {
    let id = l.server_id.clone()?;
    let mut o = Map::new();
    o.insert("c".into(), Value::from(COLLECTION));
    o.insert("id".into(), Value::from(id));
    o.insert("base".into(), Value::from(l.rev));
    if l.is_household() {
        o.insert("owner".into(), Value::from(HOUSEHOLD));
    }
    if can_share(Some(l), me) {
        o.insert("share".into(), Value::from(l.share.as_str()));
    }
    o.insert("deleted".into(), Value::from(l.deleted));
    if !l.deleted {
        o.insert("data".into(), Value::Object(list_data(l)));
    }
    Some(Value::Object(o))
}

/// A to-do's change: shared the way its list is, the household's when its list is.
pub fn item_change(item: &TodoItem, list: Option<&TodoList>) -> Value {
    let mut o = Map::new();
    o.insert("c".into(), Value::from(COLLECTION));
    o.insert("id".into(), Value::from(item.id.as_str()));
    o.insert("base".into(), Value::from(item.rev));
    if list.is_some_and(TodoList::is_household) {
        o.insert("owner".into(), Value::from(HOUSEHOLD));
    }
    let share = list
        .map(|l| l.share.clone())
        .unwrap_or_else(|| item.share.clone());
    o.insert("share".into(), Value::from(share));
    o.insert("deleted".into(), Value::from(item.deleted));
    if !item.deleted {
        o.insert("data".into(), Value::Object(to_data(item, list)));
    }
    Value::Object(o)
}

/// A request body: `{"lastWins": true, "changes": […]}`.
pub fn body(changes: Vec<Value>) -> Value {
    let mut o = Map::new();
    o.insert("lastWins".into(), Value::from(true));
    o.insert("changes".into(), Value::Array(changes));
    Value::Object(o)
}

/// One change from `GET /api/v1/sync`.
#[derive(Debug, Clone, PartialEq)]
pub enum Pulled {
    /// Deleted there (or no data).
    Deleted(String),
    /// A list record.
    List(TodoList),
    /// A to-do.
    Todo(TodoItem),
}

/// Reads one change from the server (`{id, rev, share, owner, deleted, data}`). `me`: this person's id.
pub fn read_change(ch: &Value, me: Option<&str>, now_ms: i64) -> Option<Pulled> {
    let o = ch.as_object()?;
    let id = opt_str(o, "id")?;
    let data = o.get("data").and_then(Value::as_object);
    let deleted = o.get("deleted").and_then(Value::as_bool) == Some(true);
    let Some(d) = data.filter(|_| !deleted) else {
        return Some(Pulled::Deleted(id));
    };
    let rev = crate::json::opt_i64(o, "rev").unwrap_or(0);
    let share = opt_str(o, "share");
    if Kind::of(d) == Kind::List {
        let owner = opt_str(o, "owner");
        return Some(Pulled::List(list_from(
            &id,
            d,
            share.as_deref(),
            owner.as_deref(),
            rev,
            me,
        )));
    }
    Some(Pulled::Todo(from_data(
        &id,
        d,
        rev,
        share.as_deref().unwrap_or(crate::record::PRIVATE),
        now_ms,
    )))
}

/// A to-do on a list with a record names that list by its id: use its name here (it may have been renamed).
pub fn place_by_list_id(items: &mut [TodoItem], store: &Store) {
    for i in items {
        let Some(id) = &i.list_id else { continue };
        if let Some(l) = store
            .lists
            .iter()
            .find(|l| !l.deleted && l.server_id.as_ref() == Some(id))
        {
            i.list = l.name.clone();
        }
    }
}

/// Server answers that mean a change can't go up yet: it stays on this phone (sent again next time).
pub const WAIT: [&str; 3] = ["full", "too-big", "slow"];

/// The server's words for a change that has to wait, or `None` when the answer isn't one of [`WAIT`].
pub fn wait_words(answer: &Map<String, Value>) -> Option<String> {
    let code = opt_str(answer, "error")?;
    if !WAIT.contains(&code.as_str()) {
        return None;
    }
    Some(opt_str(answer, "message").unwrap_or_else(|| w("td_server_wait")))
}

/// What happened to one sent change.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// Kept, at this revision.
    Kept(i64),
    /// Changed elsewhere first: the server's copy (`None` when it's gone there).
    Conflict(Option<Value>),
    /// Has to wait (full, too big, slow): stays here; the words.
    Wait(String),
    /// Refused (view only, not yours…): taken back from the server; the server's words if any.
    Refused(Option<String>),
}

/// Reads one answer from `POST /api/v1/sync`.
pub fn read_answer(r: &Value) -> Answer {
    let Some(o) = r.as_object() else {
        return Answer::Refused(None);
    };
    if o.get("ok").and_then(Value::as_bool) == Some(true) {
        return Answer::Kept(crate::json::opt_i64(o, "rev").unwrap_or(0));
    }
    if o.get("conflict").and_then(Value::as_bool) == Some(true) {
        let current = o
            .get("current")
            .filter(|c| c.is_object() && c.get("deleted").and_then(Value::as_bool) != Some(true))
            .cloned();
        return Answer::Conflict(current);
    }
    if let Some(words) = wait_words(o) {
        return Answer::Wait(words);
    }
    Answer::Refused(opt_str(o, "message"))
}

/// What to show for the changes the server didn't keep: the first reason, and how many more.
pub fn summary(words: &[String]) -> Option<String> {
    match words {
        [] => None,
        [one] => Some(one.clone()),
        [first, rest @ ..] => Some(format!(
            "{first} {}",
            count("ts_more_problems", rest.len() as i64)
        )),
    }
}

/// Who you are and Home Assistant, from `hello`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hello {
    /// You're an admin.
    pub admin: bool,
    /// Home Assistant is linked on the server.
    pub ha_connected: bool,
    /// The Home Assistant lists an admin ticked: (entity, name), in the server's order.
    pub ha_lists: Vec<(String, String)>,
}

/// Reads what To Do needs from `hello`: `you.person.admin` and `homeAssistant.{connected, lists:[{entity, name}]}`.
pub fn read_hello(hello: &Value) -> Hello {
    let admin = hello
        .pointer("/you/person/admin")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let ha = hello.get("homeAssistant");
    let connected = ha
        .and_then(|h| h.get("connected"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let ha_lists = if connected {
        ha.and_then(|h| h.get("lists"))
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|e| {
                        let o = e.as_object()?;
                        let entity = opt_str(o, "entity")?;
                        let name = opt_str(o, "name").unwrap_or_else(|| entity.clone());
                        Some((entity, name))
                    })
                    .collect()
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    Hello {
        admin,
        ha_connected: connected,
        ha_lists,
    }
}

/// Settings › Home Assistant: the Home Assistant row's state.
pub fn ha_status(joined: bool, hello: &Hello) -> String {
    if !joined {
        w("ts_ha_needs_connect")
    } else if !hello.ha_connected {
        w("ts_ha_not_linked")
    } else {
        count("ts_ha_lists_count", hello.ha_lists.len() as i64)
    }
}

/// Settings › Home Assistant: each ticked list with the list it's kept in step with here, or "Not linked here".
pub fn ha_rows(hello: &Hello, store: &Store) -> Vec<(String, String)> {
    let lists = store.lists();
    hello
        .ha_lists
        .iter()
        .map(|(entity, name)| {
            let here = lists
                .iter()
                .find(|l| l.ha_list.as_deref() == Some(entity))
                .map(|l| l.name.clone())
                .unwrap_or_else(|| w("ts_ha_not_here"));
            (name.clone(), here)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn obj(v: Value) -> Map<String, Value> {
        v.as_object().cloned().unwrap_or_default()
    }

    #[test]
    fn switches_filter_what_goes() {
        let mut s = Store::fresh();
        let mut shop = TodoList::new("Shop");
        shop.kind = KIND_SHOPPING.into();
        s.add_list(shop);
        let mut local = TodoList::new("Secret");
        local.local = true;
        s.add_list(local);
        s.add_item("To do", "a", true, 0);
        s.add_item("Shop", "milk", true, 0);
        s.add_item("Secret", "x", true, 0);
        s.ensure_list_records();
        let mut sends = Sends::default();
        assert_eq!(sends.lists_to_send(&s).len(), 2);
        assert_eq!(sends.items_to_send(&s).len(), 2);
        sends.set(SendKind::Shopping, false);
        let items: Vec<String> = sends
            .items_to_send(&s)
            .into_iter()
            .map(|i| i.title)
            .collect();
        assert_eq!(items, ["a"]);
        assert_eq!(sends.lists_to_send(&s).len(), 1);
        assert!(!sends.allows_data(&obj(json!({"title": "milk", "shopping": true}))));
        assert!(!sends.allows_data(&obj(json!({"kind": "list", "type": "shopping"}))));
        assert!(sends.allows_data(&obj(json!({"title": "a"}))));
        sends.set(SendKind::Lists, false);
        sends.set(SendKind::Settings, false);
        assert!(sends.none());
        assert_eq!(
            SendKind::ALL.map(SendKind::key),
            ["lists", "shopping", "settings"]
        );
        assert_eq!(
            SendKind::ALL.map(SendKind::words),
            [
                "Lists and their to-dos",
                "Shopping lists",
                "To Do's settings"
            ]
        );
    }

    #[test]
    fn changes_sent_as_0_20_4_sends_them() {
        let me = Me::default();
        let mut l = TodoList::new("House");
        assert!(list_change(&l, &me).is_none());
        l.server_id = Some("list_h".into());
        l.rev = 3;
        l.share = "household".into();
        assert_eq!(
            list_change(&l, &me).unwrap(),
            json!({"c": "todo", "id": "list_h", "base": 3, "share": "household", "deleted": false,
                   "data": {"kind": "list", "name": "House", "list": "House", "shopping": false, "pinned": false, "archived": false}})
        );
        // the household's list, not an admin: no share; deleted: no data
        l.owner = Some(HOUSEHOLD.into());
        l.deleted = true;
        assert_eq!(
            list_change(&l, &me).unwrap(),
            json!({"c": "todo", "id": "list_h", "base": 3, "owner": "household", "deleted": true})
        );
        let mut i = TodoItem::new("House", "Bins", 0);
        i.id = "t_1".into();
        l.deleted = false;
        assert_eq!(
            item_change(&i, Some(&l)),
            json!({"c": "todo", "id": "t_1", "base": 0, "owner": "household", "share": "household", "deleted": false,
                   "data": {"list": "House", "listId": "list_h", "title": "Bins", "done": false, "order": 0.0}})
        );
        assert_eq!(body(vec![]), json!({"lastWins": true, "changes": []}));
    }

    #[test]
    fn changes_read_from_the_server() {
        let ch = json!({"id": "t_9", "rev": 4, "share": "household", "data": {"title": "Milk", "list": "Shop"}});
        let Some(Pulled::Todo(i)) = read_change(&ch, None, 7) else {
            panic!()
        };
        assert_eq!(
            (i.title.as_str(), i.rev, i.share.as_str(), i.updated),
            ("Milk", 4, "household", 7)
        );
        let ch = json!({"id": "list_1", "rev": 2, "owner": "sarah", "share": "people:me=view", "data": {"kind": "list", "name": "Hers"}});
        let Some(Pulled::List(l)) = read_change(&ch, Some("me"), 0) else {
            panic!()
        };
        assert!(l.is_theirs());
        assert_eq!(
            read_change(&json!({"id": "x", "deleted": true, "data": {}}), None, 0),
            Some(Pulled::Deleted("x".into()))
        );
        assert_eq!(
            read_change(&json!({"id": "x"}), None, 0),
            Some(Pulled::Deleted("x".into()))
        );
        assert_eq!(read_change(&json!({"data": {}}), None, 0), None);
        assert_eq!(read_change(&json!(3), None, 0), None);
        // placed in its list by the list's record id
        let mut s = Store::fresh();
        let mut house = TodoList::new("House · Household");
        house.server_id = Some("list_h".into());
        s.add_list(house);
        let mut items = vec![TodoItem::new("House", "x", 0)];
        items[0].list_id = Some("list_h".into());
        place_by_list_id(&mut items, &s);
        assert_eq!(items[0].list, "House · Household");
    }

    #[test]
    fn answers_and_problems() {
        assert_eq!(read_answer(&json!({"ok": true, "rev": 5})), Answer::Kept(5));
        assert_eq!(
            read_answer(&json!({"conflict": true, "current": {"deleted": true}})),
            Answer::Conflict(None)
        );
        assert!(matches!(
            read_answer(&json!({"conflict": true, "current": {"data": {}}})),
            Answer::Conflict(Some(_))
        ));
        assert_eq!(
            read_answer(&json!({"error": "full", "message": "Your space is full."})),
            Answer::Wait("Your space is full.".into())
        );
        assert_eq!(
            read_answer(&json!({"error": "slow"})),
            Answer::Wait("Your Plenty Connect server couldn't take a change yet. It's kept on this phone and sent again later.".into())
        );
        assert_eq!(
            read_answer(&json!({"error": "view-only", "message": "View only."})),
            Answer::Refused(Some("View only.".into()))
        );
        assert_eq!(read_answer(&json!("x")), Answer::Refused(None));
        assert_eq!(summary(&[]), None);
        assert_eq!(summary(&["Full.".into()]).as_deref(), Some("Full."));
        assert_eq!(
            summary(&["Full.".into(), "Too big.".into(), "Full.".into()]).as_deref(),
            Some("Full. (2 more changes weren't kept either.)")
        );
    }

    #[test]
    fn hello_and_home_assistant() {
        let h = read_hello(
            &json!({"you": {"person": {"admin": true}}, "homeAssistant": {"connected": true,
            "lists": [{"entity": "todo.shopping_list", "name": "Shopping list"}, {"entity": "todo.house"}, {"name": "no entity"}]}}),
        );
        assert!(h.admin && h.ha_connected);
        assert_eq!(
            h.ha_lists,
            [
                ("todo.shopping_list".into(), "Shopping list".into()),
                ("todo.house".into(), "todo.house".into())
            ]
        );
        assert_eq!(
            read_hello(&json!({"homeAssistant": {"connected": false, "lists": [{"entity": "a"}]}})),
            Hello::default()
        );
        assert_eq!(ha_status(false, &h), "Needs Plenty Connect");
        assert_eq!(
            ha_status(true, &Hello::default()),
            "Not linked on your server"
        );
        assert_eq!(ha_status(true, &h), "Linked, 2 lists");
        let mut s = Store::fresh();
        s.apply_from_server(vec![], &Default::default(), 1, &h.ha_lists[..1]);
        assert_eq!(
            ha_rows(&h, &s),
            [
                ("Shopping list".into(), "Shopping list".into()),
                ("todo.house".into(), "Not linked here".into())
            ]
        );
    }
}
