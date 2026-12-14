//! One round with Plenty Connect (protocol v1, collection `todo`, 0.20.4's `TodoSync.syncOnce`): who you are and
//! Home Assistant's lists from `hello`; a first sync looks at the server before sending anything; your own lists'
//! pins and Archived go once; lists go first (so their to-dos can name them), then to-dos in batches of 500; then
//! everyone else's changes come down; then the quiet notifications. The network is reached only through
//! [`Server`], with the kept state locked only between calls, so the screen never waits on the network.
//!
//! What this app sends ([`todo::sync::Sends`]) filters both ways; a switch turned back on starts the next sync from
//! the beginning, so nothing is missed.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};

use plenty_model::record::Record;
use serde_json::Value;
use todo::record::{from_data, TodoItem, TodoList};
use todo::sync::{self as rules, Answer, Pulled};

use crate::keep::Todo;
use crate::phone::Phone;

/// The server, as a round needs it (plenty-sync's `Client` on the phone, a fake in tests).
pub trait Server {
    /// `GET /api/v1/hello`.
    fn hello(&self) -> Result<Value, String>;
    /// A signed call.
    fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String>;
    /// Your person id.
    fn person(&self) -> Option<String>;
    /// The people on the server: id to name.
    fn people(&self) -> HashMap<String, String>;
}

fn lock(kept: &Mutex<Todo>) -> MutexGuard<'_, Todo> {
    kept.lock().unwrap_or_else(|e| e.into_inner())
}

/// What a round did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Round {
    /// The changes the server didn't keep, summed up ("… (2 more changes weren't kept either.)").
    pub problem: Option<String>,
    /// Lists someone else changed.
    pub changed: HashSet<String>,
    /// Lists that turned up.
    pub added: HashSet<String>,
    /// The first sync after joining (no notifications then).
    pub fresh: bool,
}

fn pull(
    server: &dyn Server,
    kept: &Mutex<Todo>,
    now_ms: i64,
    round: &mut Round,
) -> Result<(), String> {
    let me = server.person();
    let people = server.people();
    let (mut since, ha) = {
        let t = lock(kept);
        (t.store.since, t.own.hello.ha_lists.clone())
    };
    loop {
        let answer = server.call(
            "GET",
            &format!(
                "/api/v1/sync?c={}&since={since}&limit={}",
                rules::COLLECTION,
                rules::PULL_LIMIT
            ),
            None,
        )?;
        let changes = answer
            .get("changes")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let until = answer.get("until").and_then(Value::as_i64).unwrap_or(since);
        let more = answer.get("more").and_then(Value::as_bool) == Some(true) && until > since;
        let mut t = lock(kept);
        let sends = t.own.sends;
        let mut defs: Vec<TodoList> = Vec::new();
        let mut items: Vec<TodoItem> = Vec::new();
        let mut deleted: HashSet<String> = HashSet::new();
        for ch in &changes {
            if let Some(d) = ch.get("data").and_then(Value::as_object) {
                if !sends.allows_data(d) {
                    continue;
                }
            }
            match rules::read_change(ch, me.as_deref(), now_ms) {
                Some(Pulled::Deleted(id)) => {
                    deleted.insert(id);
                }
                Some(Pulled::List(l)) => defs.push(l),
                Some(Pulled::Todo(i)) => items.push(i),
                None => {}
            }
        }
        t.store.apply_list_defs(&defs, &deleted, &people);
        rules::place_by_list_id(&mut items, &t.store);
        let inc = t.store.apply_from_server(items, &deleted, until, &ha);
        round.changed.extend(inc.changed_lists);
        round.added.extend(inc.new_lists);
        since = until;
        if !more {
            if t.store.since == 0 || !ha.is_empty() {
                let inc = t
                    .store
                    .apply_from_server(Vec::new(), &HashSet::new(), since, &ha);
                round.added.extend(inc.new_lists);
            }
            return Ok(());
        }
    }
}

/// One whole round. The caller notes when it finished and saves; reminders and widgets follow.
pub fn round(phone: &dyn Phone, server: &dyn Server, kept: &Mutex<Todo>) -> Result<Round, String> {
    let now = phone.now();
    let hello = rules::read_hello(&server.hello()?);
    let mut r = Round::default();
    {
        let mut t = lock(kept);
        t.own.hello = hello;
        t.own.person = server.person();
        r.fresh = t.store.since == 0;
        if t.own.sends.none() {
            return Ok(r);
        }
    }
    // a first sync looks at the server first, so lists you already have there are taken back, not made again
    if r.fresh {
        pull(server, kept, now, &mut r)?;
    }
    let mut problems: Vec<String> = Vec::new();
    // lists first
    let (body, sent) = {
        let mut t = lock(kept);
        if !t.own.flags_sent {
            t.store.flags_to_server();
            t.own.flags_sent = true;
        }
        t.store.ensure_list_records();
        let me = crate::act::me(&t);
        let lists = t.own.sends.lists_to_send(&t.store);
        let changes: Vec<(String, Value)> = lists
            .iter()
            .filter_map(|l| Some((l.server_id.clone()?, rules::list_change(l, &me)?)))
            .collect();
        let ids: Vec<String> = changes.iter().map(|(i, _)| i.clone()).collect();
        (
            rules::body(changes.into_iter().map(|(_, c)| c).collect()),
            ids,
        )
    };
    if !sent.is_empty() {
        let answer = server.call("POST", "/api/v1/sync", Some(&body))?;
        let results = answer
            .get("results")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut ok: HashMap<String, i64> = HashMap::new();
        let mut refused: HashSet<String> = HashSet::new();
        for (id, res) in sent.iter().zip(results.iter()) {
            match rules::read_answer(res) {
                Answer::Kept(rev) => {
                    ok.insert(id.clone(), rev);
                }
                Answer::Wait(w) => problems.push(w),
                Answer::Refused(w) => {
                    problems.extend(w);
                    refused.insert(id.clone());
                }
                Answer::Conflict(_) => {
                    refused.insert(id.clone());
                }
            }
        }
        lock(kept).store.mark_lists_sent(&ok, &refused);
    }
    // then to-dos, 500 at a time
    let items: Vec<(TodoItem, Value)> = {
        let t = lock(kept);
        t.own
            .sends
            .items_to_send(&t.store)
            .into_iter()
            .map(|i| {
                let l = t.store.list(&i.list);
                let c = rules::item_change(&i, l.as_ref());
                (i, c)
            })
            .collect()
    };
    for batch in items.chunks(rules::BATCH) {
        let body = rules::body(batch.iter().map(|(_, c)| c.clone()).collect());
        let answer = server.call("POST", "/api/v1/sync", Some(&body))?;
        let results = answer
            .get("results")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut sent: HashMap<String, i64> = HashMap::new();
        let mut gone: HashSet<String> = HashSet::new();
        let mut refused: HashSet<String> = HashSet::new();
        let mut t = lock(kept);
        for ((item, _), res) in batch.iter().zip(results.iter()) {
            match rules::read_answer(res) {
                Answer::Kept(rev) => {
                    sent.insert(item.id.clone(), rev);
                }
                Answer::Conflict(None) => {
                    gone.insert(item.id.clone());
                }
                Answer::Conflict(Some(cur)) => {
                    let d = cur
                        .get("data")
                        .and_then(Value::as_object)
                        .cloned()
                        .unwrap_or_default();
                    let rev = cur.get("rev").and_then(Value::as_i64).unwrap_or(0);
                    let share = cur
                        .get("share")
                        .and_then(Value::as_str)
                        .unwrap_or(&item.share)
                        .to_string();
                    let mut theirs = from_data(&item.id, &d, rev, &share, now);
                    theirs.dirty = false;
                    // reminders and repeats stay this phone's
                    theirs.remind = item.remind;
                    theirs.remind_before = item.remind_before;
                    theirs.repeat = item.repeat.clone();
                    t.store.replace_id(&item.id, theirs);
                }
                Answer::Wait(w) => problems.push(w),
                Answer::Refused(w) => {
                    problems.extend(w);
                    if item.deleted {
                        gone.insert(item.id.clone());
                    } else {
                        refused.insert(item.id.clone());
                    }
                }
            }
        }
        t.store.mark_sent(&sent, &gone, &refused);
    }
    // everyone else's changes
    pull(server, kept, now, &mut r)?;
    r.problem = rules::summary(&problems);
    Ok(r)
}

/// The quiet notifications after a round (none on the first, none while the app is open).
pub fn notify_after(phone: &dyn Phone, t: &Todo, r: &Round) {
    let notes =
        todo::notify::after_sync(&r.changed, &r.added, &t.settings, r.fresh, phone.app_open());
    if notes.is_empty() {
        return;
    }
    crate::phone::make_channels(phone);
    for n in notes {
        phone.notify(&crate::phone::Note {
            id: n.id,
            channel: todo::notify::CHANNEL.into(),
            title: n.title,
            text: n.text,
            actions: Vec::new(),
        });
    }
}

/// Opening the app clears the list-change notifications (reminders stay): each list's number.
pub fn clear_change_notes(phone: &dyn Phone, t: &Todo) {
    for l in t.store.lists() {
        phone.cancel_note(todo::json::java_hash(&format!("list{}", l.name)));
    }
}

/// Left the server (Leave, or Leave the server for every app): lists stay as your own, each remembering its
/// record, so joining again takes them back without copies.
pub fn left(t: &mut Todo, now_ms: i64) {
    t.store.forget_server(now_ms);
    t.own.hello = todo::sync::Hello::default();
    t.own.person = None;
    t.own.flags_sent = false;
    t.own.last_sync = 0;
    t.own.last_problem = None;
}

/// A switch under What this app sends: one turned back on starts the next sync from the beginning.
pub fn set_sends(t: &mut Todo, kind: &str, on: bool) {
    let Some(k) = todo::sync::SendKind::ALL
        .into_iter()
        .find(|k| k.key() == kind)
    else {
        return;
    };
    let was = t.own.sends.is_on(k);
    t.own.sends.set(k, on);
    if on && !was {
        t.store.since = 0;
    }
}

/// Your things from an old install of To Do or an old phone, taken back once (plenty-sync's `restore`, 0.20.4's
/// `TodoRestore`): each moves to this install's name and is never doubled.
pub struct Restorer {
    /// What's kept.
    pub kept: Arc<Mutex<Todo>>,
    /// This install's record id start.
    pub prefix: String,
    /// Your person id.
    pub me: Option<String>,
    /// Now (ms).
    pub now: i64,
}

impl Restorer {
    fn local(&self, id: &str) -> String {
        match id.strip_prefix(&self.prefix) {
            Some(l) => l.to_string(),
            None => id.replace('.', "_"),
        }
    }
}

impl plenty_model::source::RestoreApp for Restorer {
    fn restore_collections(&self) -> Vec<String> {
        vec![rules::COLLECTION.into()]
    }

    fn is_here(&self, record: &Record, _local_id: &str) -> bool {
        lock(&self.kept).store.has_record(&record.id)
    }

    fn restore(&self, record: &Record) -> Option<String> {
        let d = record.data.as_object()?;
        let local = self.local(&record.id);
        let new_id = format!("{}{local}", self.prefix);
        let mut t = lock(&self.kept);
        if todo::record::Kind::of(d) == todo::record::Kind::List {
            let mut def = todo::record::list_from(
                &record.id,
                d,
                Some(&record.share),
                None,
                record.rev.max(1),
                self.me.as_deref(),
            );
            def.owner = None;
            t.store.restore_list(&record.id, &new_id, &def);
        } else {
            let mut item = from_data(&new_id, d, record.rev, &record.share, self.now);
            item.dirty = false;
            t.store.restore_item(&record.id, item);
        }
        Some(local)
    }

    fn moved(&self, _collection: &str, _id: &str, _rev: i64) {}

    fn discard(&self, _record: &Record, local_id: &str) {
        lock(&self.kept)
            .store
            .drop_record(&format!("{}{local_id}", self.prefix));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{Fake, MONDAY_8AM};
    use serde_json::json;
    use std::cell::RefCell;

    struct FakeServer {
        sent: RefCell<Vec<Value>>,
        pulls: RefCell<Vec<Value>>,
        hello: Value,
    }

    impl Server for FakeServer {
        fn hello(&self) -> Result<Value, String> {
            Ok(self.hello.clone())
        }
        fn call(&self, method: &str, _path: &str, body: Option<&Value>) -> Result<Value, String> {
            if method == "GET" {
                let mut p = self.pulls.borrow_mut();
                return Ok(if p.is_empty() {
                    json!({"changes": [], "until": 0, "more": false})
                } else {
                    p.remove(0)
                });
            }
            let b = body.cloned().unwrap_or(Value::Null);
            let n = b["changes"].as_array().map_or(0, Vec::len);
            self.sent.borrow_mut().push(b);
            Ok(
                json!({"results": (0..n).map(|i| json!({"ok": true, "rev": 10 + i})).collect::<Vec<_>>()}),
            )
        }
        fn person(&self) -> Option<String> {
            Some("me".into())
        }
        fn people(&self) -> HashMap<String, String> {
            HashMap::new()
        }
    }

    fn server(pulls: Vec<Value>) -> FakeServer {
        FakeServer {
            sent: RefCell::new(Vec::new()),
            pulls: RefCell::new(pulls),
            hello: json!({"you": {"person": {"admin": true}}, "homeAssistant": {"connected": true, "lists": [{"entity": "todo.shopping_list", "name": "Shopping list"}]}}),
        }
    }

    #[test]
    fn a_round_sends_lists_then_todos_and_takes_changes() {
        let p = Fake::new();
        let mut t = Todo::default();
        t.store.add_item("To do", "Bins", true, MONDAY_8AM);
        let kept = Mutex::new(t);
        let s = server(vec![
            json!({"changes": [], "until": 1, "more": false}),
            json!({"changes": [{"id": "x.1", "rev": 3, "share": "household", "owner": "emily", "data": {"list": "Garden", "title": "Mow", "done": false}}], "until": 5, "more": false}),
        ]);
        let r = round(&p, &s, &kept).unwrap();
        assert!(r.fresh);
        let sent = s.sent.borrow();
        assert_eq!(sent.len(), 2, "lists, then to-dos");
        assert_eq!(sent[0]["changes"][0]["data"]["kind"], "list");
        assert_eq!(sent[1]["changes"][0]["data"]["title"], "Bins");
        let t = kept.lock().unwrap();
        assert!(t.own.hello.admin);
        assert_eq!(t.own.person.as_deref(), Some("me"));
        assert!(t.store.items(None).iter().any(|i| i.title == "Mow"));
        assert!(t.store.items(None).iter().all(|i| !i.dirty));
        // Home Assistant's shopping list comes in as a list
        assert!(t.store.lists().iter().any(|l| l.ha_list.is_some()));
    }

    #[test]
    fn nothing_goes_with_every_switch_off() {
        let p = Fake::new();
        let mut t = Todo::default();
        t.own.sends = todo::sync::Sends {
            lists: false,
            shopping: false,
            settings: false,
        };
        t.store.add_item("To do", "Bins", true, MONDAY_8AM);
        let kept = Mutex::new(t);
        let s = server(vec![]);
        round(&p, &s, &kept).unwrap();
        assert!(s.sent.borrow().is_empty());
        let mut t = kept.lock().unwrap();
        t.store.since = 9;
        set_sends(&mut t, "lists", true);
        assert_eq!(t.store.since, 0, "turned back on: from the beginning");
    }

    #[test]
    fn notes_after_a_round_only_while_closed() {
        let p = Fake::new();
        let t = Todo::default();
        let mut r = Round::default();
        r.changed.insert("House".into());
        notify_after(&p, &t, &r);
        assert_eq!(p.notes.borrow().len(), 1);
        assert_eq!(p.notes.borrow()[0].title, "House was changed");
        p.open.set(true);
        notify_after(&p, &t, &r);
        assert_eq!(p.notes.borrow().len(), 1);
    }

    #[test]
    fn leaving_keeps_your_lists() {
        let mut t = Todo::default();
        t.store.ensure_list_records();
        t.own.person = Some("me".into());
        left(&mut t, 5);
        assert!(t.store.list("To do").is_some_and(|l| l.was.is_some()));
        assert!(t.own.person.is_none());
    }
}
