//! Every change people make, each followed by [`changed`]: saved, reminders planned again, the widgets drawn again,
//! and a sync soon (Plenty Connect and Sync with another device; the job does nothing when neither is set up).

use todo::access::{can_change, can_share, Me};
use todo::record::TodoItem;
use todo::settings::Look;
use todo::views::Smart;

use crate::keep::Todo;
use crate::phone::{tz, Phone};
use crate::{count, fill, w};

/// The background job that syncs (Plenty Connect, then Sync with another device and the folder).
pub const SYNC_JOB: &str = "sync";
/// The background job that makes the daily or weekly backup.
pub const BACKUP_JOB: &str = "backup";

/// Who you are, for what you can do with lists.
pub fn me(t: &Todo) -> Me {
    Me {
        person: t.own.person.clone(),
        admin: t.own.hello.admin,
    }
}

/// After any change: save, plan reminders, draw the widgets, sync soon.
pub fn changed(phone: &dyn Phone, t: &mut Todo) {
    t.save();
    crate::remind::replan(phone, t);
    phone.widgets_changed();
    phone.run_job(SYNC_JOB, true);
}

/// Whether a list can be changed here (not view only).
pub fn can_change_list(t: &Todo, list: &str) -> bool {
    Smart::of(list).is_some() || can_change(t.store.list(list).as_ref(), &me(t))
}

/// Ticks or unticks a to-do. Err: the words for a view-only list. Ok: words to say, if any.
pub fn tick(
    phone: &dyn Phone,
    t: &mut Todo,
    id: &str,
    done: bool,
) -> Result<Option<String>, String> {
    let Some(item) = t.store.item(id).cloned() else {
        return Ok(None);
    };
    if !can_change_list(t, &item.list) {
        return Err(w("td_view_only_info"));
    }
    let mut n = item;
    n.done = done;
    let next = t.store.update(n, phone.now(), &tz(phone));
    if done {
        phone.cancel_note(todo::json::java_hash(id));
    }
    changed(phone, t);
    Ok(next.then(|| w("td_next_one_added")))
}

/// The Add a to-do bar: each line typed or pasted becomes a to-do. Returns how many were added.
pub fn add_lines(phone: &dyn Phone, t: &mut Todo, list: &str, text: &str) -> usize {
    let top = t.settings.bool("new_at_top");
    let Some(lines) = todo::views::add_bar_lines(text, top) else {
        return 0;
    };
    let now = phone.now();
    for l in &lines {
        let title: String = l.chars().take(todo::record::MAX_TITLE).collect();
        t.store.add_item(list, &title, top, now);
    }
    t.own.last_list = list.to_string();
    changed(phone, t);
    lines.len()
}

/// Deletes a to-do (to the bin). Returns the bin entry's id, for Undo.
pub fn delete_item(phone: &dyn Phone, t: &mut Todo, id: &str) -> Option<String> {
    let e = t.store.delete(id, phone.now())?;
    let bin = t.to_bin(e, phone.now());
    phone.cancel_note(todo::json::java_hash(id));
    changed(phone, t);
    bin
}

/// Deletes lists you made (selecting's ⋮ › Delete, or a list's Delete list): each to the bin. Returns the words
/// ("2 lists moved to the bin") and the bin entries' ids for Undo; None when any isn't yours to delete.
pub fn delete_lists(
    phone: &dyn Phone,
    t: &mut Todo,
    names: &[String],
) -> Option<(String, Vec<String>)> {
    let me = me(t);
    let lists: Vec<_> = names.iter().filter_map(|n| t.store.list(n)).collect();
    let refs: Vec<&todo::record::TodoList> = lists.iter().collect();
    if lists.is_empty() || !todo::access::can_delete_all(&refs, &me) {
        return None;
    }
    let now = phone.now();
    let mut ids = Vec::new();
    for n in names {
        if let Some(e) = t.store.delete_list(n, now) {
            if let Some(id) = t.to_bin(e, now) {
                ids.push(id);
            }
        }
        t.own.widgets.retain(|_, l| l != n);
    }
    changed(phone, t);
    Some((count("td_lists_binned", names.len() as i64), ids))
}

/// Undo: what went to the bin comes back.
pub fn undo(phone: &dyn Phone, t: &mut Todo, bin_ids: &[String]) {
    let now = phone.now();
    for id in bin_ids {
        t.restore_from_bin(id, now);
    }
    changed(phone, t);
}

/// Pins (or, when every one is pinned, unpins) these lists.
pub fn pin(phone: &dyn Phone, t: &mut Todo, names: &[String]) {
    let all = names
        .iter()
        .all(|n| t.store.list(n).is_some_and(|l| l.pinned));
    for n in names {
        t.store.set_list_flags(n, Some(!all), None, None, None);
    }
    changed(phone, t);
}

/// Archives (or, when every one is archived, takes out of Archived) these lists. Returns the words.
pub fn archive(phone: &dyn Phone, t: &mut Todo, names: &[String]) -> String {
    let all = names
        .iter()
        .all(|n| t.store.list(n).is_some_and(|l| l.archived));
    for n in names {
        t.store.set_list_flags(n, None, Some(!all), None, None);
    }
    changed(phone, t);
    match (names, all) {
        ([one], false) => fill("td_archived_named", &[one]),
        ([one], true) => fill("td_unarchived_named", &[one]),
        (_, false) => fill("td_archived", &[&names.len().to_string()]),
        (_, true) => fill("td_unarchived", &[&names.len().to_string()]),
    }
}

/// Colours these lists (0: automatic).
pub fn colour(phone: &dyn Phone, t: &mut Todo, names: &[String], c: i64) {
    for n in names {
        if can_change(t.store.list(n).as_ref(), &me(t)) {
            t.store.set_list_flags(n, None, None, Some(c), None);
        }
    }
    changed(phone, t);
}

/// Custom order: the lists in this order (from dragging, Move earlier and Move later).
pub fn order_lists(phone: &dyn Phone, t: &mut Todo, names: &[String]) {
    t.store.reorder_lists(names);
    changed(phone, t);
}

/// A list's open to-dos in this order (dragging inside a list).
pub fn order_items(phone: &dyn Phone, t: &mut Todo, ids: &[String]) {
    t.store.reorder(ids);
    changed(phone, t);
}

/// Clear done ones: to the bin. Returns the bin entry's id.
pub fn clear_done(phone: &dyn Phone, t: &mut Todo, list: &str) -> Option<String> {
    let e = t.store.clear_done(list, phone.now())?;
    let id = t.to_bin(e, phone.now());
    changed(phone, t);
    id
}

/// Move to list: "Moved to House".
pub fn move_to(phone: &dyn Phone, t: &mut Todo, id: &str, list: &str) -> Option<String> {
    let item = t.store.item(id)?.clone();
    if item.list == list || !can_change_list(t, list) {
        return None;
    }
    let target = t.store.list(list)?;
    let mut n: TodoItem = item;
    n.list = list.to_string();
    n.share = target.share.clone();
    n.ha_list = target.ha_list.clone();
    n.ha = None;
    t.store.update(n, phone.now(), &tz(phone));
    changed(phone, t);
    Some(fill("td_moved_to", &[list]))
}

/// Archives or takes out of Archived one list (its ⋮).
pub fn archive_one(phone: &dyn Phone, t: &mut Todo, name: &str) -> String {
    archive(phone, t, &[name.to_string()])
}

/// Pick your look (first open, or Settings › Lists and look): the look and its two colours.
pub fn pick_look(t: &mut Todo, look: Look) {
    let _ = t
        .settings
        .set("look", &serde_json::Value::String(look.key().into()));
    let (bar, accent) = look.colours();
    if look == Look::Sticky {
        t.shared.choices.bar = None;
        t.shared.choices.accent = None;
    } else {
        t.shared.choices.bar = Some(bar & 0xFF_FFFF);
        t.shared.choices.accent = Some(accent & 0xFF_FFFF);
    }
}

/// Whether you may delete this list.
pub fn can_delete(t: &Todo, list: &str) -> bool {
    can_share(t.store.list(list).as_ref(), &me(t))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{Fake, MONDAY_8AM};
    use todo::record::TodoList;

    #[test]
    fn ticking_saves_plans_and_syncs_soon() {
        let p = Fake::new();
        let mut t = Todo::default();
        let a = t.store.add_item("To do", "Bins", true, MONDAY_8AM);
        assert_eq!(tick(&p, &mut t, &a.id, true), Ok(None));
        assert!(t.store.raw_item(&a.id).is_some_and(|i| i.done));
        assert!(p.jobs.borrow().iter().any(|j| j == SYNC_JOB));
        assert!(p.widgets.get() > 0);
    }

    #[test]
    fn view_only_lists_cant_be_ticked() {
        let p = Fake::new();
        let mut t = Todo::default();
        let mut l = TodoList::new("Theirs");
        l.owner = Some("emily".into());
        l.share = "people:me=view".into();
        l.server_id = Some("x.l1".into());
        t.store.add_list(l);
        t.own.person = Some("me".into());
        let a = t.store.add_item("Theirs", "Milk", true, MONDAY_8AM);
        assert!(tick(&p, &mut t, &a.id, true).is_err());
    }

    #[test]
    fn delete_lists_with_undo() {
        let p = Fake::new();
        let mut t = Todo::default();
        t.store.add_list(TodoList::new("House"));
        t.store.add_item("House", "Bins", true, MONDAY_8AM);
        let (said, ids) = delete_lists(&p, &mut t, &["House".into()]).unwrap();
        assert_eq!(said, "1 list moved to the bin");
        assert!(t.store.list("House").is_none());
        undo(&p, &mut t, &ids);
        assert!(t.store.list("House").is_some());
        assert_eq!(t.store.items(Some("House")).len(), 1);
    }

    #[test]
    fn pin_archive_and_look() {
        let p = Fake::new();
        let mut t = Todo::default();
        let names = vec!["To do".to_string()];
        pin(&p, &mut t, &names);
        assert!(t.store.list("To do").unwrap().pinned);
        pin(&p, &mut t, &names);
        assert!(!t.store.list("To do").unwrap().pinned);
        assert_eq!(archive(&p, &mut t, &names), "To do moved to Archived");
        assert_eq!(archive(&p, &mut t, &names), "To do taken out of Archived");
        pick_look(&mut t, Look::Planner);
        assert_eq!(t.shared.choices.bar, Some(0x2F2550));
        assert_eq!(t.shared.choices.accent, Some(0xC9B8FF));
        pick_look(&mut t, Look::Sticky);
        assert_eq!(t.shared.choices.bar, None);
    }

    #[test]
    fn the_add_bar_adds_each_line() {
        let p = Fake::new();
        let mut t = Todo::default();
        assert_eq!(add_lines(&p, &mut t, "To do", "- milk\n[ ] bread\n\n"), 2);
        let titles: Vec<String> = t
            .store
            .items(Some("To do"))
            .into_iter()
            .map(|i| i.title)
            .collect();
        assert_eq!(titles, vec!["milk", "bread"]);
    }
}
