//! To Do's words: `words/en.json` (exactly 0.20.4's strings, by their keys, made by `tools/words.py`) and
//! `words/new.json` (words the rewrite adds, never replacing one of 0.20.4's). Every word the engine gives a person
//! comes from here.

use std::collections::HashMap;
use std::sync::OnceLock;

fn read(text: &str) -> HashMap<String, String> {
    let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
    v.get("words")
        .and_then(|w| w.as_object())
        .map(|o| {
            o.iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                .collect()
        })
        .unwrap_or_default()
}

fn table() -> &'static HashMap<String, String> {
    static T: OnceLock<HashMap<String, String>> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = read(include_str!("../words/en.json"));
        for (k, v) in read(include_str!("../words/new.json")) {
            t.entry(k).or_insert(v);
        }
        t
    })
}

/// Whether there's a word for `key`.
pub fn has(key: &str) -> bool {
    table().contains_key(key)
}

/// A word by its key. A key with no word gives the key itself (a mistake a test catches, never a crash).
pub fn w(key: &str) -> String {
    table().get(key).cloned().unwrap_or_else(|| key.to_string())
}

/// A word with its blanks filled, in order: `%1$s`, `%2$d`... by number, then plain `%s` and `%d` in turn.
pub fn fill(key: &str, args: &[&str]) -> String {
    fill_text(&w(key), args)
}

/// [`fill`] for text already looked up.
pub fn fill_text(text: &str, args: &[&str]) -> String {
    let mut s = text.to_string();
    for (i, a) in args.iter().enumerate() {
        s = s
            .replace(&format!("%{}$s", i + 1), a)
            .replace(&format!("%{}$d", i + 1), a);
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s.as_str();
    let mut next = args.iter();
    while let Some(p) = rest.find('%') {
        let (before, after) = rest.split_at(p);
        out.push_str(before);
        if after.starts_with("%s") || after.starts_with("%d") {
            match next.next() {
                Some(a) => out.push_str(a),
                None => out.push_str(after.get(..2).unwrap_or_default()),
            }
            rest = after.get(2..).unwrap_or_default();
        } else {
            out.push('%');
            rest = after.get(1..).unwrap_or_default();
        }
    }
    out.push_str(rest);
    out
}

/// A counted word: `key#one` for 1, else `key#other`, with the count filled in.
pub fn count(key: &str, n: i64) -> String {
    let k = if n == 1 {
        format!("{key}#one")
    } else {
        format!("{key}#other")
    };
    fill(&k, &[&n.to_string()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_from_0_20_4() {
        assert_eq!(w("td_today"), "Today");
        assert_eq!(w("tb_not_backup"), "That file isn't a Plenty To Do backup.");
        assert_eq!(fill("td_imported", &["12"]), "Added 12 to-dos");
        assert_eq!(
            fill("td_imported_list", &["Garden", "4"]),
            "Added the list Garden with 4 to-dos"
        );
        assert_eq!(
            fill("td_delete_list_confirm", &["House"]),
            "Delete the list \"House\" and every to-do in it?"
        );
        assert_eq!(count("td_to_do_count", 1), "1 to do");
        assert_eq!(count("td_bin_items", 3), "3 to-dos");
        assert_eq!(
            count("ts_more_problems", 2),
            "(2 more changes weren't kept either.)"
        );
    }

    #[test]
    fn new_words_never_replace_old_ones() {
        let old = read(include_str!("../words/en.json"));
        let new = read(include_str!("../words/new.json"));
        assert!(old.len() > 200);
        for k in new.keys() {
            assert!(!old.contains_key(k), "{k} is already one of 0.20.4's words");
        }
    }

    #[test]
    fn filling() {
        assert_eq!(fill_text("%s and %d", &["a", "2"]), "a and 2");
        assert_eq!(fill_text("100% sure, %s", &["yes"]), "100% sure, yes");
        assert_eq!(fill_text("%s %s", &["one"]), "one %s");
        assert_eq!(w("no_such_word"), "no_such_word");
    }

    #[test]
    fn every_word_the_engine_asks_for_is_there() {
        let sources = [
            include_str!("access.rs"),
            include_str!("bin.rs"),
            include_str!("data.rs"),
            include_str!("due.rs"),
            include_str!("form.rs"),
            include_str!("ics.rs"),
            include_str!("look.rs"),
            include_str!("markdown.rs"),
            include_str!("notify.rs"),
            include_str!("phone.rs"),
            include_str!("record.rs"),
            include_str!("remind.rs"),
            include_str!("repeat.rs"),
            include_str!("settings.rs"),
            include_str!("shopping.rs"),
            include_str!("store.rs"),
            include_str!("sync.rs"),
            include_str!("text.rs"),
            include_str!("today.rs"),
            include_str!("views.rs"),
            include_str!("widget.rs"),
        ];
        let mut asked = 0;
        for src in sources {
            for (call, plural) in [
                ("w(\"", false),
                ("fill(\"", false),
                ("count(\"", true),
                ("\"td_", false),
                ("\"ts_", false),
                ("\"tb_", false),
            ] {
                let mut rest = src;
                while let Some(p) = rest.find(call) {
                    let after = &rest[p + call.len()..];
                    let before = rest[..p].chars().last().unwrap_or(' ');
                    let start = if call.starts_with('"') {
                        &rest[p + 1..]
                    } else {
                        after
                    };
                    if !call.starts_with('"')
                        && (before.is_ascii_alphanumeric() || before == '_' || before == '.')
                    {
                        rest = after;
                        continue;
                    }
                    let key: String = start
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    rest = after;
                    if key.is_empty()
                        || key.ends_with('_')
                        || key.starts_with("td_wd")
                        || key.starts_with("td_mon")
                    {
                        continue;
                    }
                    asked += 1;
                    if plural || (!has(&key) && has(&format!("{key}#one"))) {
                        assert!(
                            has(&format!("{key}#one")) && has(&format!("{key}#other")),
                            "{key}"
                        );
                    } else {
                        assert!(has(&key), "{key}");
                    }
                }
            }
        }
        assert!(asked > 150);
        for n in 1..=7 {
            assert!(has(&format!("td_wd_{n}")) && has(&format!("td_wd_full_{n}")));
        }
        for n in 1..=12 {
            assert!(has(&format!("td_mon_{n}")) && has(&format!("td_mon_full_{n}")));
        }
    }
}
