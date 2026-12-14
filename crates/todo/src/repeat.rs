//! Repeating to-dos (0.20.4's `TodoRepeat`): ticking one brings the next, due one step on from its due date (or
//! from now if it had none), never in the past. Steps keep the wall-clock time across daylight-saving changes, and
//! a month end rolls to the last day of a shorter month (31 January, then 28 February). Repeats are this phone's
//! own: they never sync.

use jiff::tz::TimeZone;
use jiff::{Span, Zoned};

use crate::due::{day_string, due_at, millis, start_of_day, zoned};
use crate::record::TodoItem;
use crate::words::w;

/// A repeat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repeat {
    /// Every day.
    Daily,
    /// Monday to Friday.
    Weekdays,
    /// Every week.
    Weekly,
    /// Every two weeks.
    Fortnightly,
    /// Every month.
    Monthly,
    /// Every year.
    Yearly,
}

impl Repeat {
    /// The six, in the picker's order (0.20.4's `KINDS`).
    pub const ALL: [Repeat; 6] = [
        Repeat::Daily,
        Repeat::Weekdays,
        Repeat::Weekly,
        Repeat::Fortnightly,
        Repeat::Monthly,
        Repeat::Yearly,
    ];

    /// Its key, as kept in a to-do's `repeat`.
    pub fn key(self) -> &'static str {
        match self {
            Repeat::Daily => "daily",
            Repeat::Weekdays => "weekdays",
            Repeat::Weekly => "weekly",
            Repeat::Fortnightly => "fortnightly",
            Repeat::Monthly => "monthly",
            Repeat::Yearly => "yearly",
        }
    }

    /// From a key (an unknown one is no repeat to choose, though 0.20.4 stepped it a day).
    pub fn parse(key: &str) -> Option<Repeat> {
        Repeat::ALL.into_iter().find(|r| r.key() == key)
    }

    /// Its words: "Every week".
    pub fn words(self) -> String {
        w(match self {
            Repeat::Daily => "td_repeat_daily",
            Repeat::Weekdays => "td_repeat_weekdays",
            Repeat::Weekly => "td_repeat_weekly",
            Repeat::Fortnightly => "td_repeat_fortnightly",
            Repeat::Monthly => "td_repeat_monthly",
            Repeat::Yearly => "td_repeat_yearly",
        })
    }
}

/// A to-do's repeat in words: "Every week", or "No repeat".
pub fn label(repeat: Option<&str>) -> String {
    repeat
        .and_then(Repeat::parse)
        .map(Repeat::words)
        .unwrap_or_else(|| w("td_repeat_none"))
}

/// One step on. A repeat key this version doesn't know steps a day, as 0.20.4's did.
pub fn step(z: &Zoned, repeat: &str) -> Zoned {
    let add = |s: Span| z.checked_add(s).unwrap_or_else(|_| z.clone());
    match Repeat::parse(repeat) {
        Some(Repeat::Weekdays) => {
            let mut n = add(Span::new().days(1));
            while n.weekday().to_monday_one_offset() >= 6 {
                n = n.checked_add(Span::new().days(1)).unwrap_or(n);
            }
            n
        }
        Some(Repeat::Weekly) => add(Span::new().weeks(1)),
        Some(Repeat::Fortnightly) => add(Span::new().weeks(2)),
        Some(Repeat::Monthly) => add(Span::new().months(1)),
        Some(Repeat::Yearly) => add(Span::new().years(1)),
        Some(Repeat::Daily) | None => add(Span::new().days(1)),
    }
}

/// The next one of a repeating to-do: not done, a new id, due one step on and never before today, waiting to be
/// sent; `None` for a to-do that doesn't repeat.
pub fn next(item: &TodoItem, now_ms: i64, tz: &TimeZone) -> Option<TodoItem> {
    let kind = item.repeat.as_deref()?;
    let from = due_at(item, tz).unwrap_or(now_ms);
    // a day with no time steps from its start, in the phone's zone
    let mut z = zoned(from, tz);
    z = step(&z, kind);
    let today = start_of_day(now_ms, tz);
    let mut guard = 0;
    while millis(&z) < today && guard < 500 {
        z = step(&z, kind);
        guard += 1;
    }
    let due = millis(&z);
    let mut n = item.clone();
    n.id = crate::ids::new_item_id();
    n.done = false;
    n.due = Some(due);
    n.due_date = item.due_date.as_ref().map(|_| day_string(due, tz));
    n.rev = 0;
    n.dirty = true;
    n.ha = None;
    n.updated = now_ms;
    Some(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::due::tests::{ms, tz};
    use crate::due::{date_of, due_from, time_of, TimeStyle};
    use jiff::civil::date;

    fn rep(kind: &str, due: (Option<i64>, Option<String>)) -> TodoItem {
        let mut i = TodoItem::new("a", "Bins", 0);
        i.repeat = Some(kind.into());
        i.due = due.0;
        i.due_date = due.1;
        i
    }

    #[test]
    fn each_kind_steps_on() {
        let bne = tz("Australia/Brisbane");
        let now = ms(&bne, 2026, 12, 14, 8, 0); // a Monday
        let day = |k: &str| {
            let n = next(
                &rep(k, due_from(Some(date(2026, 12, 14)), None, &bne)),
                now,
                &bne,
            )
            .unwrap();
            n.due_date.unwrap()
        };
        assert_eq!(day("daily"), "2026-12-15");
        assert_eq!(day("weekdays"), "2026-12-15");
        assert_eq!(day("weekly"), "2026-12-21");
        assert_eq!(day("fortnightly"), "2026-12-28");
        assert_eq!(day("monthly"), "2027-01-14");
        assert_eq!(day("yearly"), "2027-12-14");
        assert_eq!(day("someday"), "2026-12-15");
        // Friday to Monday
        let fri = rep("weekdays", due_from(Some(date(2026, 12, 18)), None, &bne));
        let n = next(&fri, ms(&bne, 2026, 12, 18, 8, 0), &bne).unwrap();
        assert_eq!(n.due_date.as_deref(), Some("2026-12-21"));
        assert_eq!(label(Some("fortnightly")), "Every fortnight");
        assert_eq!(label(None), "No repeat");
        assert_eq!(label(Some("someday")), "No repeat");
    }

    #[test]
    fn month_ends_roll_to_the_last_day() {
        let bne = tz("Australia/Brisbane");
        let jan31 = rep("monthly", due_from(Some(date(2027, 1, 31)), None, &bne));
        let n = next(&jan31, ms(&bne, 2027, 1, 31, 8, 0), &bne).unwrap();
        assert_eq!(n.due_date.as_deref(), Some("2027-02-28"));
        let leap = rep("yearly", due_from(Some(date(2028, 2, 29)), None, &bne));
        let n = next(&leap, ms(&bne, 2028, 2, 29, 8, 0), &bne).unwrap();
        assert_eq!(n.due_date.as_deref(), Some("2029-02-28"));
    }

    #[test]
    fn never_in_the_past_and_the_rest_carried() {
        let bne = tz("Australia/Brisbane");
        let mut old = rep("weekdays", due_from(Some(date(2026, 11, 27)), None, &bne)); // a Friday, weeks ago
        old.done = true;
        old.rev = 5;
        old.dirty = false;
        old.ha = Some("ha1".into());
        old.order = 3.0;
        old.notes = Some("green bin".into());
        let now = ms(&bne, 2026, 12, 19, 10, 0); // a Saturday
        let n = next(&old, now, &bne).unwrap();
        assert_eq!(n.due_date.as_deref(), Some("2026-12-21"));
        assert!(n.id != old.id && !n.done && n.dirty);
        assert_eq!(
            (n.rev, n.ha.clone(), n.order, n.updated),
            (0, None, 3.0, now)
        );
        assert_eq!(n.notes.as_deref(), Some("green bin"));
        assert_eq!(n.repeat.as_deref(), Some("weekdays"));
        // no repeat, no next one
        assert!(next(&TodoItem::new("a", "x", 0), now, &bne).is_none());
        // no due date: from now
        let mut undated = TodoItem::new("a", "x", 0);
        undated.repeat = Some("daily".into());
        let n = next(&undated, now, &bne).unwrap();
        assert_eq!(n.due, Some(now + 86_400_000));
        assert_eq!(n.due_date, None);
    }

    #[test]
    fn times_keep_the_wall_clock_across_daylight_saving() {
        let syd = tz("Australia/Sydney");
        // 6 pm every day from Saturday 3 October 2026: Sunday's day is 23 hours, but it's still 6 pm
        let sat = rep(
            "daily",
            due_from(Some(date(2026, 10, 3)), Some(18 * 60), &syd),
        );
        let n = next(&sat, ms(&syd, 2026, 10, 3, 19, 0), &syd).unwrap();
        assert_eq!(date_of(n.due.unwrap(), &syd), date(2026, 10, 4));
        assert_eq!(
            time_of(n.due.unwrap(), &syd, TimeStyle::default()),
            "6:00 pm"
        );
        assert_eq!(n.due.unwrap() - sat.due.unwrap(), 23 * 3_600_000);
        // and weekly over the April change: 25 hours longer week, still 6 pm
        let apr = rep(
            "weekly",
            due_from(Some(date(2026, 4, 1)), Some(18 * 60), &syd),
        );
        let n = next(&apr, ms(&syd, 2026, 4, 1, 19, 0), &syd).unwrap();
        assert_eq!(
            time_of(n.due.unwrap(), &syd, TimeStyle::default()),
            "6:00 pm"
        );
        assert_eq!(
            n.due.unwrap() - apr.due.unwrap(),
            7 * 86_400_000 + 3_600_000
        );
        // a day with no time stays at the start of its day
        let allday = rep("daily", due_from(Some(date(2026, 10, 3)), None, &syd));
        let n = next(&allday, ms(&syd, 2026, 10, 3, 19, 0), &syd).unwrap();
        assert_eq!(n.due, Some(ms(&syd, 2026, 10, 4, 0, 0)));
        assert_eq!(n.due_date.as_deref(), Some("2026-10-04"));
    }
}
