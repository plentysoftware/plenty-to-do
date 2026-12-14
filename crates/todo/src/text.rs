//! A list as plain text, both ways (0.20.4's `TodoText.asText` and `TodoData.importText`): what Send once puts in
//! its QR code, what Share as text and Share this to-do send, and what comes back in as a new list.
//!
//! ```text
//! House
//! [ ] Bins (Tomorrow)
//!     Green bin
//! [x] Water the garden
//! ```

use jiff::tz::TimeZone;

use crate::due::{due_words, TimeStyle};
use crate::json::take;
use crate::record::{TodoItem, TodoList, MAX_LINES, MAX_NAME, MAX_TITLE};
use crate::store::Store;
use crate::words::fill;

/// The list as text: its name, then "[ ] thing" lines (with when it's due), done ones last as "[x] thing", notes
/// indented four spaces under their to-do.
pub fn as_text(
    title: &str,
    items: &[TodoItem],
    now_ms: i64,
    tz: &TimeZone,
    style: TimeStyle,
) -> String {
    let mut s = String::new();
    s.push_str(title);
    s.push('\n');
    let mut sorted: Vec<&TodoItem> = items.iter().collect();
    sorted.sort_by_key(|i| i.done);
    for i in sorted {
        s.push_str(if i.done { "[x] " } else { "[ ] " });
        s.push_str(&i.title);
        if let Some(d) = due_words(i, now_ms, tz, style) {
            s.push_str(" (");
            s.push_str(&d);
            s.push(')');
        }
        s.push('\n');
        if let Some(n) = i.notes.as_deref().filter(|n| !n.trim().is_empty()) {
            for line in lines(n) {
                s.push_str("    ");
                s.push_str(line);
                s.push('\n');
            }
        }
    }
    s.trim_end().to_string()
}

/// Share this to-do: the to-do as a list of one, under its list's name.
pub fn todo_as_text(item: &TodoItem, now_ms: i64, tz: &TimeZone, style: TimeStyle) -> String {
    as_text(&item.list, std::slice::from_ref(item), now_ms, tz, style)
}

/// Kotlin's `lines()`: split at "\r\n", "\n" or "\r".
pub fn lines(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = s;
    loop {
        match rest.find(['\r', '\n']) {
            Some(p) => {
                out.push(rest.get(..p).unwrap_or_default());
                let skip = if rest.get(p..p + 2) == Some("\r\n") {
                    2
                } else {
                    1
                };
                rest = rest.get(p + skip..).unwrap_or_default();
            }
            None => {
                out.push(rest);
                return out;
            }
        }
    }
}

const DUE_WORDS: [&str; 10] = [
    "Today",
    "Tomorrow",
    "Yesterday",
    "Mon",
    "Tue",
    "Wed",
    "Thu",
    "Fri",
    "Sat",
    "Sun",
];

/// Takes off the due date [`as_text`] adds at the end of a line (" (Today 5:30 pm)", " (Mon, 8 Dec)"), never the
/// to-do's own brackets ("Milk (2 L)").
pub fn without_due(line: &str) -> String {
    let Some(body) = line.strip_suffix(')') else {
        return line.to_string();
    };
    let Some(open) = body.rfind('(') else {
        return line.to_string();
    };
    let inside = body.get(open + 1..).unwrap_or_default();
    if inside.contains(')') {
        return line.to_string();
    }
    let before = body.get(..open).unwrap_or_default();
    if !before.ends_with(char::is_whitespace) {
        return line.to_string();
    }
    let starts = DUE_WORDS.iter().any(|w| {
        inside.strip_prefix(w).is_some_and(|rest| {
            !rest
                .chars()
                .next()
                .is_some_and(|c| c.is_alphanumeric() || c == '_')
        })
    });
    if !starts {
        return line.to_string();
    }
    let mut cut = before.to_string();
    cut.pop();
    cut
}

/// Text from Send once or Share as text ("House\n[ ] Bins\n[x] Water the garden") as a new list: the first line is
/// its name ("House (2)" if taken). `None` when it isn't a list. Returns "Added the list House with 2 to-dos".
pub fn import_text(store: &mut Store, text: &str, now_ms: i64, tz: &TimeZone) -> Option<String> {
    let all: Vec<&str> = lines(text)
        .into_iter()
        .map(str::trim_end)
        .filter(|l| !l.trim().is_empty())
        .collect();
    let (first, rest) = all.split_first()?;
    if rest.is_empty()
        || !rest.iter().any(|l| {
            let t = l.trim_start();
            t.starts_with('[') || t.starts_with("- ")
        })
    {
        return None;
    }
    let base = take(first.trim(), MAX_NAME);
    if base.is_empty() {
        return None;
    }
    let mut name = base.clone();
    let mut n = 2;
    while store.name_taken(&name, None) || name.starts_with('\u{0}') {
        name = format!("{base} ({n})");
        n += 1;
    }
    if !store.add_list(TodoList::new(&name)) {
        return None;
    }
    let mut added = 0;
    for line in rest.iter().take(MAX_LINES).rev() {
        let t = line.trim();
        let done = t.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("[x]"));
        let mut title = t;
        for p in ["[x]", "[X]", "[ ]", "- "] {
            title = title.strip_prefix(p).unwrap_or(title);
        }
        let title = take(without_due(title.trim()).trim(), MAX_TITLE);
        if title.is_empty() || line.starts_with("    ") {
            continue;
        }
        let mut item = store.add_item(&name, &title, true, now_ms);
        if done {
            item.done = true;
            store.update(item, now_ms, tz);
        }
        added += 1;
    }
    Some(fill("td_imported_list", &[&name, &added.to_string()]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::due::tests::{ms, tz};

    #[test]
    fn takes_off_due_dates_only() {
        for (line, want) in [
            ("Bins (Tomorrow)", "Bins"),
            ("Pay rent (Today 5:30 pm)", "Pay rent"),
            ("Dentist (Mon, 8 Dec 9:00 am)", "Dentist"),
            ("Call the bank (Yesterday)", "Call the bank"),
            ("Milk (2 L)", "Milk (2 L)"),
            ("Eggs (free range)", "Eggs (free range)"),
            ("Milk (2 L) (Tomorrow)", "Milk (2 L)"),
            ("Monday plans (Monday)", "Monday plans (Monday)"),
            ("x(Today)", "x(Today)"),
        ] {
            assert_eq!(without_due(line).trim(), want, "{line}");
        }
    }

    #[test]
    fn a_list_as_text() {
        let bne = tz("Australia/Brisbane");
        let now = ms(&bne, 2026, 12, 14, 9, 0);
        let mut a = TodoItem::new("House", "Water the garden", 0);
        a.done = true;
        let mut b = TodoItem::new("House", "Bins", 0);
        b.due_date = Some("2026-12-15".into());
        b.notes = Some("Green bin\r\nYellow too".into());
        let c = TodoItem::new("House", "Milk (2 L)", 0);
        let text = as_text("House", &[a, b.clone(), c], now, &bne, TimeStyle::default());
        assert_eq!(
            text,
            "House\n[ ] Bins (Tomorrow)\n    Green bin\n    Yellow too\n[ ] Milk (2 L)\n[x] Water the garden"
        );
        assert_eq!(
            todo_as_text(&b, now, &bne, TimeStyle::default())
                .lines()
                .next(),
            Some("House")
        );
        // and back in, as a new list
        let mut s = Store::fresh();
        s.add_list(TodoList::new("House"));
        let words = import_text(&mut s, &text, now, &bne).unwrap();
        assert_eq!(words, "Added the list House (2) with 3 to-dos");
        let titles: Vec<(String, bool)> = s
            .items(Some("House (2)"))
            .into_iter()
            .map(|i| (i.title, i.done))
            .collect();
        assert_eq!(
            titles,
            [
                ("Bins".into(), false),
                ("Milk (2 L)".into(), false),
                ("Water the garden".into(), true)
            ]
        );
    }

    #[test]
    fn what_isnt_a_list() {
        let bne = tz("UTC");
        let mut s = Store::fresh();
        for bad in ["", "Just one line", "House\nno ticks here", "   \n[ ] x"] {
            assert_eq!(import_text(&mut s, bad, 0, &bne), None, "{bad:?}");
        }
        // "- " lines count too, and a very long name is cut to 200
        let long = "n".repeat(300);
        let words = import_text(&mut s, &format!("{long}\n- milk\n- eggs"), 0, &bne).unwrap();
        assert!(words.contains(&"n".repeat(200)) && !words.contains(&"n".repeat(201)));
        assert_eq!(lines("a\r\nb\rc\n"), ["a", "b", "c", ""]);
    }
}
