//! Reminders through Plenty Core's shell (`plenty_shell::remind`): the next 40 due to-dos planned at once after every
//! change, after each sync, at every start (before first open finishes, so an update from 0.20.4 keeps reminding)
//! and whenever the shell sets them again (a restart, an update, a time-zone or clock change, exact alarms allowed).
//! Each shows the to-do's title, its list and **Mark done** (`done:<id>`, 0.20.4's notification number: the id's
//! Java hash); a tap opens its list.

use plenty_shell::remind::{Button, Event, Reminder};

use crate::keep::Todo;
use crate::phone::{make_channels, tz, Phone};

/// Mark done's button id for a to-do.
pub fn done_id(item: &str) -> String {
    format!("done:{item}")
}

/// The reminders to hand the shell now.
pub fn reminders(t: &Todo, now_ms: i64, zone: &jiff::tz::TimeZone) -> Vec<Reminder> {
    let items = t.store.items(None);
    todo::remind::plan(
        &items,
        t.settings.bool("reminders"),
        t.settings.day_reminder_at(),
        now_ms,
        zone,
    )
    .into_iter()
    .filter_map(|p| {
        let item = items.iter().find(|i| i.id == p.id)?;
        let n = todo::remind::notification(item)?;
        Some(Reminder {
            title: n.title,
            text: n.text,
            channel: todo::remind::CHANNEL.into(),
            open: format!("list:{}", item.list),
            buttons: vec![Button::new(&done_id(&item.id), &n.done_button)],
            ..Reminder::new(&item.id, p.at, n.id)
        })
    })
    .collect()
}

/// Plans every reminder again (the `due` channel is made first, or Android drops them).
pub fn replan(phone: &dyn Phone, t: &Todo) {
    make_channels(phone);
    let list = reminders(t, phone.now(), &tz(phone));
    if let Err(e) = phone.plan_reminders(&list) {
        phone.log(&format!("remind: not planned ({e})"));
    }
}

/// Ticks a to-do (Mark done on its notification, or a widget): a repeating one brings the next. Returns the words to
/// say, if any ("Done. The next one is added."). Nothing for one that's gone, done already, or on a view-only list.
pub fn mark_done(phone: &dyn Phone, t: &mut Todo, id: &str) -> Option<String> {
    let item = t.store.item(id)?.clone();
    if item.done {
        return None;
    }
    let me = crate::act::me(t);
    if !todo::access::can_change(t.store.list(&item.list).as_ref(), &me) {
        return None;
    }
    let mut done = item.clone();
    done.done = true;
    let next = t.store.update(done, phone.now(), &tz(phone));
    phone.cancel_note(todo::json::java_hash(id));
    next.then(|| crate::w("td_next_one_added"))
}

/// The shell's reminder events: plan the next ones; 0.20.4's own Done button (`org.plentysoftware.todo.DONE`)
/// ticks as Mark done does.
pub fn event(phone: &dyn Phone, t: &mut Todo, e: &Event) {
    if let Event::Older { id, action } = e {
        if action == "done" {
            mark_done(phone, t, id);
            crate::act::changed(phone, t);
            return;
        }
    }
    replan(phone, t);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{Fake, MONDAY_8AM};

    #[test]
    fn plans_with_mark_done_and_the_old_numbers() {
        let p = Fake::new();
        let mut t = Todo::default();
        let mut a = t.store.add_item("To do", "Bins", true, MONDAY_8AM);
        a.due = Some(MONDAY_8AM + 3_600_000);
        a.remind = true;
        t.store.update(a.clone(), MONDAY_8AM, &tz(&p));
        replan(&p, &t);
        let plan = p.reminders.borrow().clone();
        assert_eq!(plan.len(), 1);
        let r = &plan[0];
        assert_eq!(r.id, a.id);
        assert_eq!(r.at, MONDAY_8AM + 3_600_000);
        assert_eq!(r.note, todo::json::java_hash(&a.id));
        assert_eq!(r.channel, "due");
        assert_eq!(r.buttons[0].id, format!("done:{}", a.id));
        assert_eq!(r.buttons[0].label, "Mark done");
        assert_eq!(r.text, "To do");
        assert!(p.channels.borrow().iter().any(|c| c == "due"));
        // reminders off: nothing planned
        t.settings
            .set("reminders", &serde_json::Value::Bool(false))
            .unwrap();
        replan(&p, &t);
        assert!(p.reminders.borrow().is_empty());
    }

    #[test]
    fn mark_done_ticks_and_brings_the_next_repeat() {
        let p = Fake::new();
        let mut t = Todo::default();
        let mut a = t.store.add_item("To do", "Bins", true, MONDAY_8AM);
        a.due = Some(MONDAY_8AM + 3_600_000);
        a.repeat = Some("weekly".into());
        t.store.update(a.clone(), MONDAY_8AM, &tz(&p));
        let said = mark_done(&p, &mut t, &a.id);
        assert_eq!(said.as_deref(), Some("Done. The next one is added."));
        assert!(t.store.raw_item(&a.id).is_some_and(|i| i.done));
        assert_eq!(t.store.items(None).iter().filter(|i| !i.done).count(), 1);
        // again: nothing
        assert!(mark_done(&p, &mut t, &a.id).is_none());
        // 0.20.4's Done button
        let b = t.store.add_item("To do", "Milk", true, MONDAY_8AM);
        event(
            &p,
            &mut t,
            &Event::Older {
                id: b.id.clone(),
                action: "done".into(),
            },
        );
        assert!(t.store.raw_item(&b.id).is_some_and(|i| i.done));
    }
}
