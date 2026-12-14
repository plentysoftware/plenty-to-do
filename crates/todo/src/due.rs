//! Due dates (0.20.4's `TodoText` and the to-do sheet's "When"): a to-do is due at a time (`due`, ms) or on a day
//! with no time (`dueDate`, "YYYY-MM-DD", with `due` at the start of that day). Overdue is before today, Today is
//! today, Coming up is after. Everything follows the phone's time zone, with `jiff` and its bundled database, so
//! days with a daylight-saving change (23 or 25 hours) come out right.

use jiff::civil::{Date, DateTime, Time};
use jiff::tz::TimeZone;
use jiff::{Timestamp, Zoned};

use crate::record::TodoItem;
use crate::words::{fill, w};

/// A moment in the phone's zone (ms out of range: the start of 1970).
pub fn zoned(ms: i64, tz: &TimeZone) -> Zoned {
    Timestamp::from_millisecond(ms)
        .unwrap_or(Timestamp::UNIX_EPOCH)
        .to_zoned(tz.clone())
}

/// The milliseconds of a moment.
pub fn millis(z: &Zoned) -> i64 {
    z.timestamp().as_millisecond()
}

/// A local date and time as a moment (a time skipped by a clock change is taken an hour later; a doubled one the
/// first time, as Android's calendar did).
pub fn at(dt: DateTime, tz: &TimeZone) -> i64 {
    tz.to_ambiguous_zoned(dt)
        .compatible()
        .map(|z| millis(&z))
        .unwrap_or(0)
}

/// The day a moment falls on.
pub fn date_of(ms: i64, tz: &TimeZone) -> Date {
    zoned(ms, tz).date()
}

/// The first moment of a day.
pub fn day_start(d: Date, tz: &TimeZone) -> i64 {
    tz.to_zoned(d.to_datetime(Time::midnight()))
        .and_then(|z| z.start_of_day())
        .map(|z| millis(&z))
        .unwrap_or(0)
}

/// The first moment of `ms`'s day.
pub fn start_of_day(ms: i64, tz: &TimeZone) -> i64 {
    day_start(date_of(ms, tz), tz)
}

/// The last moment of `ms`'s day (23:59:59.999).
pub fn end_of_day(ms: i64, tz: &TimeZone) -> i64 {
    let d = date_of(ms, tz);
    match d.tomorrow() {
        Ok(next) => day_start(next, tz) - 1,
        Err(_) => at(d.at(23, 59, 59, 999_000_000), tz),
    }
}

/// "YYYY-MM-DD" for `ms`'s day.
pub fn day_string(ms: i64, tz: &TimeZone) -> String {
    date_string(date_of(ms, tz))
}

/// "YYYY-MM-DD" for a day.
pub fn date_string(d: Date) -> String {
    format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day())
}

/// A "YYYY-MM-DD" day, exactly that shape.
pub fn parse_date(s: &str) -> Option<Date> {
    let b = s.as_bytes();
    if b.len() != 10 || b.get(4) != Some(&b'-') || b.get(7) != Some(&b'-') {
        return None;
    }
    let y: i16 = s.get(0..4)?.parse().ok()?;
    let m: i8 = s.get(5..7)?.parse().ok()?;
    let d: i8 = s.get(8..10)?.parse().ok()?;
    if !s.get(0..4)?.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Date::new(y, m, d).ok()
}

/// The start of a "YYYY-MM-DD" day.
pub fn parse_day(s: &str, tz: &TimeZone) -> Option<i64> {
    parse_date(s).map(|d| day_start(d, tz))
}

/// When a to-do is due as a moment: its time, or the start of its day for one with no time.
pub fn due_at(item: &TodoItem, tz: &TimeZone) -> Option<i64> {
    item.due_date
        .as_deref()
        .and_then(|d| parse_day(d, tz))
        .or(item.due)
}

/// Due today, or late (Today's smart list, Plenty Clock's read-out).
pub fn is_today_or_late(item: &TodoItem, now_ms: i64, tz: &TimeZone) -> bool {
    due_at(item, tz).is_some_and(|at| at <= end_of_day(now_ms, tz))
}

/// Late: a day before today, or a time already gone.
pub fn is_late(item: &TodoItem, now_ms: i64, tz: &TimeZone) -> bool {
    let Some(at) = due_at(item, tz) else {
        return false;
    };
    if item.due_date.is_some() {
        at < start_of_day(now_ms, tz)
    } else {
        at < now_ms
    }
}

/// Whole days from today to `ms`'s day (calendar days, so a 23- or 25-hour day still counts one).
pub fn days_from_today(ms: i64, now_ms: i64, tz: &TimeZone) -> i64 {
    let a = date_of(now_ms, tz);
    let b = date_of(ms, tz);
    b.since(a).map(|s| i64::from(s.get_days())).unwrap_or(0)
}

/// 12- or 24-hour times (Settings › Format).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TimeStyle {
    /// "17:30" rather than "5:30 pm".
    pub h24: bool,
}

/// A time of day: "5:30 pm" or "17:30".
pub fn time_words(hour: i8, minute: i8, style: TimeStyle) -> String {
    if style.h24 {
        format!("{hour:02}:{minute:02}")
    } else {
        let h = match hour % 12 {
            0 => 12,
            h => h,
        };
        let half = if hour < 12 { w("td_am") } else { w("td_pm") };
        format!("{h}:{minute:02} {half}")
    }
}

/// The time of a moment: "5:30 pm".
pub fn time_of(ms: i64, tz: &TimeZone, style: TimeStyle) -> String {
    let z = zoned(ms, tz);
    time_words(z.hour(), z.minute(), style)
}

/// Minutes after midnight as a time: 540 is "9:00 am".
pub fn minutes_words(minutes: i64, style: TimeStyle) -> String {
    let m = minutes.clamp(0, 24 * 60 - 1);
    time_words((m / 60) as i8, (m % 60) as i8, style)
}

fn weekday_number(d: Date) -> i8 {
    d.weekday().to_monday_one_offset()
}

/// "Mon, 8 Dec" (Android's short date with the weekday, no year).
pub fn short_date(d: Date) -> String {
    fill(
        "td_short_date",
        &[
            &w(&format!("td_wd_{}", weekday_number(d))),
            &d.day().to_string(),
            &w(&format!("td_mon_{}", d.month())),
        ],
    )
}

/// "Monday 14 December" (Format's long date, for Today's label and the widget).
pub fn long_date(d: Date) -> String {
    fill(
        "td_long_date",
        &[
            &w(&format!("td_wd_full_{}", weekday_number(d))),
            &d.day().to_string(),
            &w(&format!("td_mon_full_{}", d.month())),
        ],
    )
}

/// When a to-do is due in words (0.20.4's `TodoText.due`): "Today 5:30 pm", "Tomorrow", "Yesterday",
/// "Mon, 8 Dec 9:00 am"; `None` with no due date.
pub fn due_words(item: &TodoItem, now_ms: i64, tz: &TimeZone, style: TimeStyle) -> Option<String> {
    let at = due_at(item, tz)?;
    let day = match days_from_today(at, now_ms, tz) {
        0 => w("td_today"),
        1 => w("td_tomorrow"),
        -1 => w("td_yesterday"),
        _ => short_date(date_of(at, tz)),
    };
    Some(if item.due_date.is_some() {
        day
    } else {
        format!("{day} {}", time_of(at, tz, style))
    })
}

/// The "When" chips on New to-do and Change to-do, in the handover's order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WhenChip {
    /// Today.
    Today(Date),
    /// Tomorrow.
    Tomorrow(Date),
    /// This weekend: Saturday, shown only on Monday to Thursday (on Friday it's Tomorrow; at the weekend, Today).
    ThisWeekend(Date),
    /// Pick a date (with the date when one is picked that isn't one of the others).
    PickADate(Option<Date>),
    /// No date.
    NoDate,
}

impl WhenChip {
    /// The chip's words ("Mon, 8 Dec" for a picked date).
    pub fn words(&self) -> String {
        match self {
            WhenChip::Today(_) => w("td_today"),
            WhenChip::Tomorrow(_) => w("td_tomorrow"),
            WhenChip::ThisWeekend(_) => w("td_this_weekend"),
            WhenChip::PickADate(Some(d)) => short_date(*d),
            WhenChip::PickADate(None) => w("td_pick_date"),
            WhenChip::NoDate => w("td_no_date"),
        }
    }

    /// The day it sets (`None` for No date, or Pick a date with none picked).
    pub fn day(&self) -> Option<Date> {
        match self {
            WhenChip::Today(d) | WhenChip::Tomorrow(d) | WhenChip::ThisWeekend(d) => Some(*d),
            WhenChip::PickADate(d) => *d,
            WhenChip::NoDate => None,
        }
    }
}

/// The chips for today, with `picked` the to-do's day now; and which one is on.
pub fn when_chips(now_ms: i64, tz: &TimeZone, picked: Option<Date>) -> (Vec<WhenChip>, usize) {
    let today = date_of(now_ms, tz);
    let tomorrow = today.tomorrow().unwrap_or(today);
    let wd = weekday_number(today);
    let weekend = if wd >= 6 {
        today
    } else {
        today
            .checked_add(jiff::Span::new().days(i64::from(6 - wd)))
            .unwrap_or(today)
    };
    let mut chips = vec![WhenChip::Today(today), WhenChip::Tomorrow(tomorrow)];
    if weekend != today && weekend != tomorrow {
        chips.push(WhenChip::ThisWeekend(weekend));
    }
    let quick = picked.is_none() || chips.iter().any(|c| c.day() == picked);
    chips.push(WhenChip::PickADate(if quick { None } else { picked }));
    chips.push(WhenChip::NoDate);
    let on = chips
        .iter()
        .position(|c| match c {
            WhenChip::PickADate(d) => d.is_some(),
            WhenChip::NoDate => picked.is_none(),
            other => other.day() == picked && picked.is_some(),
        })
        .unwrap_or(0);
    (chips, on)
}

/// What the to-do screen saves for a day and an optional time (minutes after midnight): `(due, dueDate)`.
/// A day with no time is due at its start with `dueDate`; a time is that wall-clock time on that day.
pub fn due_from(
    day: Option<Date>,
    minutes: Option<i64>,
    tz: &TimeZone,
) -> (Option<i64>, Option<String>) {
    let Some(d) = day else {
        return (None, None);
    };
    match minutes {
        None => (Some(day_start(d, tz)), Some(date_string(d))),
        Some(m) => {
            let m = m.clamp(0, 24 * 60 - 1);
            let dt = d.at((m / 60) as i8, (m % 60) as i8, 0, 0);
            (Some(at(dt, tz)), None)
        }
    }
}

/// A to-do's day and time as the to-do screen shows them: `(day, minutes after midnight)`.
pub fn day_and_time(item: &TodoItem, tz: &TimeZone) -> (Option<Date>, Option<i64>) {
    let Some(at) = due_at(item, tz) else {
        return (None, None);
    };
    let z = zoned(at, tz);
    let minutes = if item.due.is_some() && item.due_date.is_none() {
        Some(i64::from(z.hour()) * 60 + i64::from(z.minute()))
    } else {
        None
    };
    (Some(z.date()), minutes)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use jiff::civil::date;

    pub fn tz(name: &str) -> TimeZone {
        TimeZone::get(name).unwrap()
    }

    pub fn ms(tz: &TimeZone, y: i16, m: i8, d: i8, h: i8, min: i8) -> i64 {
        at(date(y, m, d).at(h, min, 0, 0), tz)
    }

    fn item(due: Option<i64>, due_date: Option<&str>) -> TodoItem {
        let mut i = TodoItem::new("a", "x", 0);
        i.due = due;
        i.due_date = due_date.map(str::to_string);
        i
    }

    #[test]
    fn days_and_their_ends() {
        let syd = tz("Australia/Sydney");
        let now = ms(&syd, 2026, 12, 14, 15, 0);
        assert_eq!(start_of_day(now, &syd), ms(&syd, 2026, 12, 14, 0, 0));
        assert_eq!(end_of_day(now, &syd), ms(&syd, 2026, 12, 15, 0, 0) - 1);
        assert_eq!(day_string(now, &syd), "2026-12-14");
        assert_eq!(parse_day("2026-12-14", &syd), Some(start_of_day(now, &syd)));
        for bad in [
            "",
            "2026-13-01",
            "2026-02-30",
            "26-12-14",
            "2026/12/14",
            "2026-12-14x",
            "+026-12-14",
        ] {
            assert_eq!(parse_date(bad), None, "{bad}");
        }
    }

    #[test]
    fn daylight_saving_days_are_whole_days() {
        // Sydney: clocks go forward at 2 am on 4 October 2026 (23 hours), back at 3 am on 5 April 2026 (25)
        let syd = tz("Australia/Sydney");
        let short = ms(&syd, 2026, 10, 4, 12, 0);
        assert_eq!(
            end_of_day(short, &syd) + 1 - start_of_day(short, &syd),
            23 * 3_600_000
        );
        let long = ms(&syd, 2026, 4, 5, 12, 0);
        assert_eq!(
            end_of_day(long, &syd) + 1 - start_of_day(long, &syd),
            25 * 3_600_000
        );
        // the day before a short day: tomorrow is tomorrow
        let eve = ms(&syd, 2026, 10, 3, 23, 30);
        assert_eq!(days_from_today(ms(&syd, 2026, 10, 4, 23, 30), eve, &syd), 1);
        assert_eq!(days_from_today(ms(&syd, 2026, 10, 5, 0, 30), eve, &syd), 2);
        // 9:00 am on the short day is 9:00 am on the wall, not 10:00
        let (due, dd) = due_from(Some(date(2026, 10, 4)), Some(540), &syd);
        assert_eq!(dd, None);
        assert_eq!(time_of(due.unwrap(), &syd, TimeStyle::default()), "9:00 am");
        // 2:30 am doesn't exist that day: an hour later
        let (gap, _) = due_from(Some(date(2026, 10, 4)), Some(150), &syd);
        assert_eq!(
            time_of(gap.unwrap(), &syd, TimeStyle { h24: true }),
            "03:30"
        );
        // a day with no time is due at its start
        let (d, dd) = due_from(Some(date(2026, 10, 4)), None, &syd);
        assert_eq!(
            (d, dd.as_deref()),
            (Some(ms(&syd, 2026, 10, 4, 0, 0)), Some("2026-10-04"))
        );
        // a zone whose clocks change at midnight (Santiago): the day starts at 1 am
        let scl = tz("America/Santiago");
        let s = start_of_day(ms(&scl, 2026, 9, 6, 12, 0), &scl);
        assert_eq!(zoned(s, &scl).hour(), 1);
    }

    #[test]
    fn late_today_and_coming_up() {
        let bne = tz("Australia/Brisbane");
        let now = ms(&bne, 2026, 12, 14, 15, 0);
        let late = item(Some(now - 60_000), None);
        assert!(is_late(&late, now, &bne) && is_today_or_late(&late, now, &bne));
        let today = item(Some(start_of_day(now, &bne)), Some("2026-12-14"));
        assert!(!is_late(&today, now, &bne) && is_today_or_late(&today, now, &bne));
        let yesterday = item(None, Some("2026-12-13"));
        assert!(is_late(&yesterday, now, &bne));
        let later = item(Some(now + 3 * 86_400_000), None);
        assert!(!is_today_or_late(&later, now, &bne));
        assert!(!is_late(&item(None, None), now, &bne));
        // a day that can't be read falls back to the time
        assert_eq!(due_at(&item(Some(5), Some("soon")), &bne), Some(5));
    }

    #[test]
    fn due_in_words() {
        let bne = tz("Australia/Brisbane");
        let now = ms(&bne, 2026, 12, 14, 15, 0);
        let s = TimeStyle::default();
        assert_eq!(
            due_words(
                &item(Some(ms(&bne, 2026, 12, 14, 17, 30)), None),
                now,
                &bne,
                s
            )
            .unwrap(),
            "Today 5:30 pm"
        );
        assert_eq!(
            due_words(&item(None, Some("2026-12-15")), now, &bne, s).unwrap(),
            "Tomorrow"
        );
        assert_eq!(
            due_words(&item(None, Some("2026-12-13")), now, &bne, s).unwrap(),
            "Yesterday"
        );
        assert_eq!(
            due_words(
                &item(Some(ms(&bne, 2026, 12, 21, 9, 0)), None),
                now,
                &bne,
                s
            )
            .unwrap(),
            "Mon, 21 Dec 9:00 am"
        );
        assert_eq!(
            due_words(
                &item(Some(ms(&bne, 2026, 12, 21, 0, 5)), None),
                now,
                &bne,
                TimeStyle { h24: true }
            )
            .unwrap(),
            "Mon, 21 Dec 00:05"
        );
        assert_eq!(due_words(&item(None, None), now, &bne, s), None);
        assert_eq!(minutes_words(540, s), "9:00 am");
        assert_eq!(minutes_words(0, s), "12:00 am");
        assert_eq!(minutes_words(12 * 60, s), "12:00 pm");
        assert_eq!(long_date(date(2026, 12, 14)), "Monday 14 December");
    }

    #[test]
    fn the_when_chips() {
        let bne = tz("Australia/Brisbane");
        // Monday: Today, Tomorrow, This weekend (Saturday 19th), Pick a date, No date
        let mon = ms(&bne, 2026, 12, 14, 9, 0);
        let (chips, on) = when_chips(mon, &bne, None);
        let words: Vec<String> = chips.iter().map(WhenChip::words).collect();
        assert_eq!(
            words,
            [
                "Today",
                "Tomorrow",
                "This weekend",
                "Pick a date",
                "No date"
            ]
        );
        assert_eq!(chips[2].day(), Some(date(2026, 12, 19)));
        assert_eq!(on, 4);
        // Friday: the weekend is tomorrow, so no This weekend; Saturday: it's today
        for d in [18, 19, 20] {
            let (chips, _) = when_chips(ms(&bne, 2026, 12, d, 9, 0), &bne, None);
            assert_eq!(chips.len(), 4, "{d}");
        }
        // a picked day shows on its chip
        let (chips, on) = when_chips(mon, &bne, Some(date(2026, 12, 25)));
        assert_eq!(chips[on].words(), "Fri, 25 Dec");
        let (_, on) = when_chips(mon, &bne, Some(date(2026, 12, 15)));
        assert_eq!(on, 1);
    }

    #[test]
    fn the_to_do_screen_reads_back_what_it_saved() {
        let syd = tz("Australia/Sydney");
        let (due, dd) = due_from(Some(date(2026, 12, 24)), Some(18 * 60 + 15), &syd);
        let i = item(due, dd.as_deref());
        assert_eq!(
            day_and_time(&i, &syd),
            (Some(date(2026, 12, 24)), Some(18 * 60 + 15))
        );
        let (due, dd) = due_from(Some(date(2026, 12, 24)), None, &syd);
        let i = item(due, dd.as_deref());
        assert_eq!(day_and_time(&i, &syd), (Some(date(2026, 12, 24)), None));
        assert_eq!(due_from(None, Some(5), &syd), (None, None));
    }
}
