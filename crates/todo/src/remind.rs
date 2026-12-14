//! Reminders (0.20.4's `TodoReminders`): at the due time less `remindBefore` (0, 10 or 60 minutes), or for a day
//! with no time at the reminder time for a day (9:00 am to start with). The next 40 are set at a time, and set
//! again after a restart, an update, a time-zone or clock change, and when exact alarms are allowed (Plenty Core's
//! shell does the setting; this works out what and when). Reminders never sync.

use jiff::tz::TimeZone;

use crate::due::{at, date_of, due_at, minutes_words, TimeStyle};
use crate::record::TodoItem;
use crate::words::{fill, w};

/// How many reminders are set with the phone at once.
pub const MAX_SET: usize = 40;
/// The notification channel for reminders.
pub const CHANNEL: &str = "due";
/// The reminder time for a day to start with (minutes after midnight: 9:00 am).
pub const DAY_AT_DEFAULT: i64 = 9 * 60;

/// When a to-do reminds: `remindBefore` minutes before its time, or on its day at `day_at` (minutes after
/// midnight, on the wall clock even on a daylight-saving day) when it has no time.
pub fn remind_at(item: &TodoItem, day_at: i64, tz: &TimeZone) -> Option<i64> {
    let when = due_at(item, tz)?;
    if item.due_date.is_some() {
        let m = day_at.clamp(0, 24 * 60 - 1);
        let d = date_of(when, tz);
        Some(at(d.at((m / 60) as i8, (m % 60) as i8, 0, 0), tz))
    } else {
        Some(when - item.remind_before * 60_000)
    }
}

/// One reminder to set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    /// The to-do's id.
    pub id: String,
    /// When (ms).
    pub at: i64,
    /// Its slot (0 to 39): the phone's alarm is set again in the same slot, and the rest are cleared.
    pub slot: usize,
}

/// The next reminders to set: open to-dos with a due date and Remind me on, still to come, soonest first, at most
/// [`MAX_SET`]. None at all with reminders off (Settings › Notifications).
pub fn plan(items: &[TodoItem], on: bool, day_at: i64, now_ms: i64, tz: &TimeZone) -> Vec<Planned> {
    if !on {
        return Vec::new();
    }
    let mut due: Vec<(String, i64)> = items
        .iter()
        .filter(|i| !i.deleted && !i.done && i.remind && i.due.is_some())
        .filter_map(|i| {
            remind_at(i, day_at, tz)
                .filter(|a| *a > now_ms)
                .map(|a| (i.id.clone(), a))
        })
        .collect();
    due.sort_by_key(|(_, a)| *a);
    due.into_iter()
        .take(MAX_SET)
        .enumerate()
        .map(|(slot, (id, at))| Planned { id, at, slot })
        .collect()
}

/// The Remind me choices on the to-do screen, as `(remindBefore or -1 for off, words)`.
pub fn choices(has_time: bool, day_at: i64, style: TimeStyle) -> Vec<(i64, String)> {
    if has_time {
        vec![
            (-1, w("td_remind_off")),
            (0, w("td_remind_at")),
            (10, w("td_remind_10")),
            (60, w("td_remind_60")),
        ]
    } else {
        vec![
            (-1, w("td_remind_off")),
            (0, fill("td_remind_day", &[&minutes_words(day_at, style)])),
        ]
    }
}

/// Which choice is on, from a to-do's `remind` and `remindBefore`.
pub fn chosen(remind: bool, remind_before: i64, has_time: bool) -> i64 {
    if !remind {
        -1
    } else if has_time {
        remind_before
    } else {
        0
    }
}

/// A reminder's notification: the to-do's title, its list, and Mark done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reminder {
    /// The notification id (0.20.4's: the id's Java hash code).
    pub id: i32,
    /// The to-do's title.
    pub title: String,
    /// Its list.
    pub text: String,
    /// The button's words.
    pub done_button: String,
}

/// The notification for a to-do coming due (none for one already done).
pub fn notification(item: &TodoItem) -> Option<Reminder> {
    if item.done || item.deleted {
        return None;
    }
    Some(Reminder {
        id: crate::json::java_hash(&item.id),
        title: item.title.clone(),
        text: item.list.clone(),
        done_button: w("td_mark_done"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::due::tests::{ms, tz};
    use crate::due::{due_from, time_of};
    use jiff::civil::date;

    fn item(id: &str, due: (Option<i64>, Option<String>), before: i64) -> TodoItem {
        let mut i = TodoItem::new("House", id, 0);
        i.id = id.into();
        i.due = due.0;
        i.due_date = due.1;
        i.remind_before = before;
        i
    }

    #[test]
    fn reminders_at_their_time() {
        let bne = tz("Australia/Brisbane");
        let all_day = item("a", due_from(Some(date(2026, 12, 17)), None, &bne), 0);
        assert_eq!(
            remind_at(&all_day, 540, &bne),
            Some(ms(&bne, 2026, 12, 17, 9, 0))
        );
        let timed = item(
            "b",
            due_from(Some(date(2026, 12, 17)), Some(18 * 60), &bne),
            60,
        );
        assert_eq!(
            remind_at(&timed, 540, &bne),
            Some(ms(&bne, 2026, 12, 17, 17, 0))
        );
        assert_eq!(remind_at(&item("c", (None, None), 0), 540, &bne), None);
    }

    #[test]
    fn a_day_reminder_on_a_daylight_saving_day_is_on_the_wall_clock() {
        let syd = tz("Australia/Sydney");
        let short = item("a", due_from(Some(date(2026, 10, 4)), None, &syd), 0);
        let at = remind_at(&short, 540, &syd).unwrap();
        assert_eq!(time_of(at, &syd, TimeStyle::default()), "9:00 am");
        let long = item("b", due_from(Some(date(2026, 4, 5)), None, &syd), 0);
        let at = remind_at(&long, 540, &syd).unwrap();
        assert_eq!(time_of(at, &syd, TimeStyle::default()), "9:00 am");
    }

    #[test]
    fn the_next_forty_soonest_first() {
        let bne = tz("Australia/Brisbane");
        let now = ms(&bne, 2026, 12, 14, 12, 0);
        let mut items: Vec<TodoItem> = (0..50)
            .map(|n| item(&format!("t{n}"), (Some(now + (50 - n) * 60_000), None), 0))
            .collect();
        items.push(item("past", (Some(now - 1), None), 0));
        let mut done = item("done", (Some(now + 1), None), 0);
        done.done = true;
        items.push(done);
        let mut off = item("off", (Some(now + 1), None), 0);
        off.remind = false;
        items.push(off);
        items.push(item("none", (None, None), 0));
        let p = plan(&items, true, 540, now, &bne);
        assert_eq!(p.len(), MAX_SET);
        assert_eq!(p[0].id, "t49");
        assert_eq!(p[0].slot, 0);
        assert!(p.windows(2).all(|w| w[0].at <= w[1].at));
        assert!(plan(&items, false, 540, now, &bne).is_empty());
    }

    #[test]
    fn choices_and_the_notification() {
        let s = TimeStyle::default();
        let words: Vec<String> = choices(true, 540, s).into_iter().map(|c| c.1).collect();
        assert_eq!(
            words,
            ["Off", "At the time", "10 min before", "1 hour before"]
        );
        let words: Vec<String> = choices(false, 540, s).into_iter().map(|c| c.1).collect();
        assert_eq!(words, ["Off", "On the day, 9:00 am"]);
        assert_eq!(chosen(false, 10, true), -1);
        assert_eq!(chosen(true, 10, true), 10);
        assert_eq!(chosen(true, 10, false), 0);
        let mut i = item("t_0123456789abcdef0123", (None, None), 0);
        i.title = "Bins".into();
        let n = notification(&i).unwrap();
        assert_eq!(
            (
                n.id,
                n.title.as_str(),
                n.text.as_str(),
                n.done_button.as_str()
            ),
            (-494_785_131, "Bins", "House", "Mark done")
        );
        i.done = true;
        assert!(notification(&i).is_none());
    }
}
