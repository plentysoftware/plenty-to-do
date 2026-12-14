//! Calendar files (.ics), both ways (new in the rewrite, handover §6.3), with our own small reader and writer: every
//! to-do as a `VTODO` (`SUMMARY`, `DESCRIPTION` for notes, `DUE` with or without a time, `STATUS:COMPLETED` and
//! `COMPLETED` when done, `RRULE` for repeats, `CATEGORIES` for the list's name). Reading takes `VTODO`s only;
//! events are skipped and counted. A bad file never crashes: what can't be read is left out.

use jiff::civil::{Date, DateTime};
use jiff::tz::TimeZone;
use jiff::Timestamp;

use crate::data::{ImportGroup, ImportTodo};
use crate::due::{at, date_string, parse_day};
use crate::json::take;
use crate::record::{TodoItem, DEFAULT_LIST, MAX_LINES, MAX_NAME, MAX_TITLE};
use crate::repeat::Repeat;
use crate::store::Store;

/// Escapes text for a property value.
fn escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            ';' => o.push_str("\\;"),
            ',' => o.push_str("\\,"),
            '\n' => o.push_str("\\n"),
            '\r' => {}
            c => o.push(c),
        }
    }
    o
}

/// Undoes [`escape`].
fn unescape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            o.push(c);
            continue;
        }
        match it.next() {
            Some('n') | Some('N') => o.push('\n'),
            Some(x) => o.push(x),
            None => o.push('\\'),
        }
    }
    o
}

/// Folds a content line at 75 bytes (never inside a character), lines ending CRLF.
fn fold(line: &str, out: &mut String) {
    let mut len = 0;
    for c in line.chars() {
        let n = c.len_utf8();
        if len + n > 75 {
            out.push_str("\r\n ");
            len = 1;
        }
        out.push(c);
        len += n;
    }
    out.push_str("\r\n");
}

fn utc(ms: i64) -> String {
    let t = Timestamp::from_millisecond(ms).unwrap_or(Timestamp::UNIX_EPOCH);
    let z = t.to_zoned(TimeZone::UTC);
    format!(
        "{:04}{:02}{:02}T{:02}{:02}{:02}Z",
        z.year(),
        z.month(),
        z.day(),
        z.hour(),
        z.minute(),
        z.second()
    )
}

fn rrule(repeat: Repeat) -> &'static str {
    match repeat {
        Repeat::Daily => "FREQ=DAILY",
        Repeat::Weekdays => "FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR",
        Repeat::Weekly => "FREQ=WEEKLY",
        Repeat::Fortnightly => "FREQ=WEEKLY;INTERVAL=2",
        Repeat::Monthly => "FREQ=MONTHLY",
        Repeat::Yearly => "FREQ=YEARLY",
    }
}

/// Every to-do not deleted as a calendar file, list by list in their order (times in UTC).
pub fn export(store: &Store) -> String {
    let mut out = String::new();
    for l in [
        "BEGIN:VCALENDAR",
        "VERSION:2.0",
        "PRODID:-//Plenty Software//Plenty To Do//EN",
        "CALSCALE:GREGORIAN",
    ] {
        fold(l, &mut out);
    }
    for list in store.lists() {
        for i in store.items(Some(&list.name)) {
            vtodo(&i, list.plain_name(), &mut out);
        }
    }
    fold("END:VCALENDAR", &mut out);
    out
}

fn vtodo(i: &TodoItem, list: &str, out: &mut String) {
    fold("BEGIN:VTODO", out);
    fold(&format!("UID:{}", escape(&i.id)), out);
    fold(&format!("DTSTAMP:{}", utc(i.updated)), out);
    fold(&format!("SUMMARY:{}", escape(&i.title)), out);
    if let Some(n) = i.notes.as_deref().filter(|n| !n.is_empty()) {
        fold(&format!("DESCRIPTION:{}", escape(n)), out);
    }
    if let Some(d) = i.due_date.as_deref().and_then(crate::due::parse_date) {
        fold(
            &format!(
                "DUE;VALUE=DATE:{:04}{:02}{:02}",
                d.year(),
                d.month(),
                d.day()
            ),
            out,
        );
    } else if let Some(d) = i.due {
        fold(&format!("DUE:{}", utc(d)), out);
    }
    if i.done {
        fold("STATUS:COMPLETED", out);
        fold(&format!("COMPLETED:{}", utc(i.updated)), out);
    } else {
        fold("STATUS:NEEDS-ACTION", out);
    }
    if let Some(r) = i.repeat.as_deref().and_then(Repeat::parse) {
        if i.due.is_some() {
            fold(&format!("RRULE:{}", rrule(r)), out);
        }
    }
    fold(&format!("CATEGORIES:{}", escape(list)), out);
    fold("END:VTODO", out);
}

/// One content line: its name, parameters and value.
struct Prop {
    name: String,
    params: Vec<(String, String)>,
    value: String,
}

fn parse_prop(line: &str) -> Option<Prop> {
    let mut in_quotes = false;
    let mut colon = None;
    for (i, c) in line.char_indices() {
        match c {
            '"' => in_quotes = !in_quotes,
            ':' if !in_quotes => {
                colon = Some(i);
                break;
            }
            _ => {}
        }
    }
    let colon = colon?;
    let head = line.get(..colon)?;
    let value = line.get(colon + 1..)?.to_string();
    let mut parts = head.split(';');
    let name = parts.next()?.trim().to_ascii_uppercase();
    let params = parts
        .filter_map(|p| {
            let (k, v) = p.split_once('=')?;
            Some((
                k.trim().to_ascii_uppercase(),
                v.trim().trim_matches('"').to_string(),
            ))
        })
        .collect();
    Some(Prop {
        name,
        params,
        value,
    })
}

fn param<'a>(p: &'a Prop, key: &str) -> Option<&'a str> {
    p.params
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

fn digits(s: &str, from: usize, n: usize) -> Option<i64> {
    let part = s.get(from..from + n)?;
    if part.bytes().all(|b| b.is_ascii_digit()) {
        part.parse().ok()
    } else {
        None
    }
}

fn read_date(s: &str) -> Option<Date> {
    Date::new(
        digits(s, 0, 4)? as i16,
        digits(s, 4, 2)? as i8,
        digits(s, 6, 2)? as i8,
    )
    .ok()
}

/// A `DUE` as `(due, dueDate)`.
fn read_due(p: &Prop, tz: &TimeZone) -> Option<(i64, Option<String>)> {
    let v = p.value.trim();
    if param(p, "VALUE").is_some_and(|x| x.eq_ignore_ascii_case("DATE")) || v.len() == 8 {
        let d = read_date(v)?;
        let s = date_string(d);
        return Some((parse_day(&s, tz)?, Some(s)));
    }
    let d = read_date(v)?;
    if v.as_bytes().get(8) != Some(&b'T') {
        return None;
    }
    let dt = DateTime::new(
        d.year(),
        d.month(),
        d.day(),
        digits(v, 9, 2)? as i8,
        digits(v, 11, 2)? as i8,
        digits(v, 13, 2).unwrap_or(0) as i8,
        0,
    )
    .ok()?;
    let zone = if v.ends_with('Z') || v.ends_with('z') {
        TimeZone::UTC
    } else {
        param(p, "TZID")
            .and_then(|id| TimeZone::get(id).ok())
            .unwrap_or_else(|| tz.clone())
    };
    Some((at(dt, &zone), None))
}

fn read_rrule(v: &str) -> Option<Repeat> {
    let mut freq = "";
    let mut interval = 1;
    let mut byday = "";
    for part in v.split(';') {
        let (k, x) = part.split_once('=')?;
        match k.trim().to_ascii_uppercase().as_str() {
            "FREQ" => freq = x.trim(),
            "INTERVAL" => interval = x.trim().parse().unwrap_or(0),
            "BYDAY" => byday = x.trim(),
            _ => {}
        }
    }
    match (freq.to_ascii_uppercase().as_str(), interval) {
        ("DAILY", 1) => Some(Repeat::Daily),
        ("WEEKLY", 1) if byday.eq_ignore_ascii_case("MO,TU,WE,TH,FR") => Some(Repeat::Weekdays),
        ("WEEKLY", 1) if byday.is_empty() => Some(Repeat::Weekly),
        ("WEEKLY", 2) if byday.is_empty() => Some(Repeat::Fortnightly),
        ("MONTHLY", 1) => Some(Repeat::Monthly),
        ("YEARLY", 1) => Some(Repeat::Yearly),
        _ => None,
    }
}

/// What a calendar file holds.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Read {
    /// The to-dos, grouped by list name (`CATEGORIES`, else "To do"), in the file's order.
    pub groups: Vec<ImportGroup>,
    /// Events and journal entries left out.
    pub skipped: usize,
}

/// Reads a calendar file's `VTODO`s. `None` when it isn't a calendar file at all.
pub fn read(text: &str, tz: &TimeZone) -> Option<Read> {
    // unfold: a line starting with a space or tab carries on the one before
    let mut unfolded: Vec<String> = Vec::new();
    for raw in crate::text::lines(text) {
        if (raw.starts_with(' ') || raw.starts_with('\t')) && !unfolded.is_empty() {
            if let Some(last) = unfolded.last_mut() {
                last.push_str(raw.get(1..).unwrap_or_default());
            }
        } else {
            unfolded.push(raw.to_string());
        }
    }
    if !unfolded
        .iter()
        .any(|l| l.trim().eq_ignore_ascii_case("BEGIN:VCALENDAR"))
    {
        return None;
    }
    let mut out = Read::default();
    let mut depth: Vec<String> = Vec::new();
    let mut cur: Option<(ImportTodo, String)> = None;
    let mut taken = 0;
    for line in &unfolded {
        let Some(p) = parse_prop(line.trim_end()) else {
            continue;
        };
        match p.name.as_str() {
            "BEGIN" => {
                let what = p.value.trim().to_ascii_uppercase();
                if depth.last().map(String::as_str) == Some("VCALENDAR") {
                    if what == "VTODO" {
                        cur = Some((ImportTodo::default(), DEFAULT_LIST.to_string()));
                    } else if what == "VEVENT" || what == "VJOURNAL" {
                        out.skipped += 1;
                    }
                }
                depth.push(what);
            }
            "END" => {
                let what = depth.pop().unwrap_or_default();
                if what == "VTODO" {
                    if let Some((todo, list)) = cur.take() {
                        if !todo.title.is_empty() && taken < MAX_LINES {
                            taken += 1;
                            push(&mut out.groups, &list, todo);
                        }
                    }
                }
            }
            _ if depth.last().map(String::as_str) == Some("VTODO") => {
                let Some((todo, list)) = cur.as_mut() else {
                    continue;
                };
                match p.name.as_str() {
                    "SUMMARY" => todo.title = take(unescape(&p.value).trim(), MAX_TITLE),
                    "DESCRIPTION" => {
                        let n = unescape(&p.value);
                        todo.notes = (!n.trim().is_empty()).then_some(n);
                    }
                    "DUE" => {
                        if let Some((due, dd)) = read_due(&p, tz) {
                            todo.due = Some(due);
                            todo.due_date = dd;
                        }
                    }
                    "STATUS" => {
                        if p.value.trim().eq_ignore_ascii_case("COMPLETED") {
                            todo.done = true;
                        }
                    }
                    "COMPLETED" => todo.done = true,
                    "PERCENT-COMPLETE" => {
                        if p.value.trim() == "100" {
                            todo.done = true;
                        }
                    }
                    "RRULE" => todo.repeat = read_rrule(&p.value).map(|r| r.key().to_string()),
                    "UID" => todo.id = Some(unescape(&p.value)),
                    "CATEGORIES" => {
                        let first = split_list(&p.value).into_iter().next().unwrap_or_default();
                        let name = take(first.trim(), MAX_NAME);
                        if !name.is_empty() {
                            *list = name;
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    Some(out)
}

/// A comma-separated value, with escaped commas kept.
fn split_list(v: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut it = v.chars();
    while let Some(c) = it.next() {
        match c {
            '\\' => {
                cur.push('\\');
                if let Some(n) = it.next() {
                    cur.push(n);
                }
            }
            ',' => out.push(unescape(&std::mem::take(&mut cur))),
            c => cur.push(c),
        }
    }
    out.push(unescape(&cur));
    out
}

fn push(groups: &mut Vec<ImportGroup>, list: &str, todo: ImportTodo) {
    match groups
        .iter_mut()
        .find(|g| crate::store::same_name(&g.name, list))
    {
        Some(g) => g.items.push(todo),
        None => groups.push(ImportGroup {
            name: list.to_string(),
            items: vec![todo],
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::due::tests::{ms, tz};
    use crate::record::TodoList;

    #[test]
    fn written_and_read_back() {
        let bne = tz("Australia/Brisbane");
        let mut s = Store::fresh();
        s.add_list(TodoList::new("Garden, front"));
        let mut a = s.add_item("Garden, front", "Mow; edge", false, 0);
        a.notes = Some("Front first\nthen back".into());
        a.due_date = Some("2026-12-19".into());
        a.due = Some(ms(&bne, 2026, 12, 19, 0, 0));
        a.repeat = Some("fortnightly".into());
        s.update(a, ms(&bne, 2026, 12, 14, 9, 0), &bne);
        let mut b = s.add_item("To do", "Ring the vet", false, 0);
        b.due = Some(ms(&bne, 2026, 12, 15, 17, 30));
        b.done = true;
        s.update(b, ms(&bne, 2026, 12, 14, 9, 0), &bne);
        let text = export(&s);
        assert!(text.contains("SUMMARY:Mow\\; edge\r\n"));
        assert!(text.contains("DESCRIPTION:Front first\\nthen back\r\n"));
        assert!(text.contains("DUE;VALUE=DATE:20261219\r\n"));
        assert!(text.contains("RRULE:FREQ=WEEKLY;INTERVAL=2\r\n"));
        assert!(text.contains("CATEGORIES:Garden\\, front\r\n"));
        assert!(text.contains("DUE:20261215T073000Z\r\n"));
        assert!(text.contains("STATUS:COMPLETED\r\nCOMPLETED:20261213T230000Z\r\n"));
        assert!(text.lines().all(|l| l.len() <= 76));
        let r = read(&text, &bne).unwrap();
        assert_eq!(r.skipped, 0);
        let names: Vec<&str> = r.groups.iter().map(|g| g.name.as_str()).collect();
        assert_eq!(names, ["To do", "Garden, front"]);
        let mow = &r.groups[1].items[0];
        assert_eq!(mow.title, "Mow; edge");
        assert_eq!(mow.notes.as_deref(), Some("Front first\nthen back"));
        assert_eq!(mow.due_date.as_deref(), Some("2026-12-19"));
        assert_eq!(mow.repeat.as_deref(), Some("fortnightly"));
        let vet = &r.groups[0].items[0];
        assert!(vet.done);
        assert_eq!(vet.due, Some(ms(&bne, 2026, 12, 15, 17, 30)));
    }

    #[test]
    fn other_apps_files() {
        let syd = tz("Australia/Sydney");
        // Tasks.org / Nextcloud style: folded lines, a time zone, events, an alarm inside
        let text = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nSUMMARY:Party\r\nEND:VEVENT\r\n\
BEGIN:VTODO\r\nUID:abc@tasks\r\nSUMMARY:A very long title that goes on and on and on and on and on and o\r\n n and on\r\n\
DUE;TZID=Europe/London:20261220T090000\r\nRRULE:FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR\r\nCATEGORIES:Work,Other\r\n\
BEGIN:VALARM\r\nSUMMARY:Not this\r\nEND:VALARM\r\nPERCENT-COMPLETE:100\r\nEND:VTODO\r\n\
BEGIN:VTODO\r\nSUMMARY:\r\nEND:VTODO\r\nBEGIN:VTODO\r\nSUMMARY:Floating\r\nDUE:20261220T090000\r\nRRULE:FREQ=HOURLY\r\nEND:VTODO\r\n\
BEGIN:VJOURNAL\r\nEND:VJOURNAL\r\nEND:VCALENDAR\r\n";
        let r = read(text, &syd).unwrap();
        assert_eq!(r.skipped, 2);
        assert_eq!(r.groups.len(), 2);
        let w = &r.groups[0];
        assert_eq!(w.name, "Work");
        let t = &w.items[0];
        assert!(t.title.ends_with("on and on") && !t.title.contains("Not this"));
        assert_eq!(t.repeat.as_deref(), Some("weekdays"));
        assert!(t.done);
        assert_eq!(t.id.as_deref(), Some("abc@tasks"));
        assert_eq!(
            t.due,
            Some(at(
                jiff::civil::date(2026, 12, 20).at(9, 0, 0, 0),
                &tz("Europe/London")
            ))
        );
        let f = &r.groups[1].items[0];
        assert_eq!(f.due, Some(ms(&syd, 2026, 12, 20, 9, 0)));
        assert_eq!(f.repeat, None);
    }

    #[test]
    fn bad_files_never_crash() {
        let utc = TimeZone::UTC;
        assert_eq!(read("", &utc), None);
        assert_eq!(read("hello", &utc), None);
        for bad in [
            "BEGIN:VCALENDAR",
            "BEGIN:VCALENDAR\nEND:VTODO\nEND:VTODO\nEND:VCALENDAR",
            "BEGIN:VCALENDAR\nBEGIN:VTODO\nSUMMARY:x\nDUE:2026\nDUE;VALUE=DATE:20261399\nRRULE:FREQ\nDUE:20261212Tab\n",
            "BEGIN:VCALENDAR\nBEGIN:VTODO\nSUMMARY:\\\nCATEGORIES:\\\nEND:VTODO",
            "BEGIN:VCALENDAR\n:\n;;;\n\"::\"\nBEGIN:VTODO\nSUMMARY:é\u{0}\nEND:VTODO\nEND:VCALENDAR",
        ] {
            let _ = read(bad, &utc);
        }
        let r = read(
            "BEGIN:VCALENDAR\nBEGIN:VTODO\nSUMMARY:x\nDUE:2026\nEND:VTODO\nEND:VCALENDAR",
            &utc,
        )
        .unwrap();
        assert_eq!(r.groups[0].items[0].due, None);
        assert_eq!(unescape("a\\,b\\\\c\\"), "a,b\\c\\");
        assert_eq!(split_list("a\\,b,c"), ["a,b", "c"]);
    }
}
