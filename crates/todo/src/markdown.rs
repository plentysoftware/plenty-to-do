//! Markdown (.md), both ways (new in the rewrite, handover §6.3; our own code, no crate): a `# List name` heading for
//! each list, then `- [ ] to-do` and `- [x] to-do` lines, notes indented under their to-do. Reading takes the same
//! shape (and `* [ ]`), with to-dos before any heading going to "To do".

use crate::data::{ImportGroup, ImportTodo};
use crate::json::take;
use crate::record::{DEFAULT_LIST, MAX_LINES, MAX_NAME, MAX_TITLE};
use crate::store::Store;
use crate::text::lines;

/// Every list not deleted, with its to-dos (open ones first, in their order).
pub fn export(store: &Store) -> String {
    let mut out = String::new();
    for list in store.lists() {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str("# ");
        out.push_str(list.plain_name());
        out.push_str("\n\n");
        for i in store.items(Some(&list.name)) {
            out.push_str(if i.done { "- [x] " } else { "- [ ] " });
            out.push_str(&i.title.replace(['\r', '\n'], " "));
            out.push('\n');
            if let Some(n) = i.notes.as_deref().filter(|n| !n.trim().is_empty()) {
                for line in lines(n) {
                    out.push_str("    ");
                    out.push_str(line);
                    out.push('\n');
                }
            }
        }
    }
    out
}

fn item_line(t: &str) -> Option<(bool, &str)> {
    let rest = t.strip_prefix("- ").or_else(|| t.strip_prefix("* "))?;
    let rest = rest.trim_start();
    for (p, done) in [("[ ]", false), ("[x]", true), ("[X]", true)] {
        if let Some(r) = rest.strip_prefix(p) {
            return Some((done, r.trim()));
        }
    }
    None
}

/// Reads Markdown in this shape. `None` when it has no `- [ ]` lines at all.
pub fn read(text: &str) -> Option<Vec<ImportGroup>> {
    let mut groups: Vec<ImportGroup> = Vec::new();
    let mut current = DEFAULT_LIST.to_string();
    let mut last: Option<(usize, usize)> = None;
    let mut taken = 0;
    for line in lines(text) {
        let t = line.trim();
        if let Some(h) = t.strip_prefix("# ") {
            let name = take(h.trim(), MAX_NAME);
            if !name.is_empty() {
                current = name;
            }
            last = None;
            continue;
        }
        if let Some((done, title)) = item_line(t) {
            if line.starts_with("    ") || line.starts_with('\t') {
                // a to-do indented under another: kept as a line of its notes
            } else {
                let title = take(title, MAX_TITLE);
                if title.is_empty() || taken >= MAX_LINES {
                    last = None;
                    continue;
                }
                taken += 1;
                let todo = ImportTodo {
                    title,
                    done,
                    ..ImportTodo::default()
                };
                let g = match groups
                    .iter()
                    .position(|g| crate::store::same_name(&g.name, &current))
                {
                    Some(g) => g,
                    None => {
                        groups.push(ImportGroup {
                            name: current.clone(),
                            items: Vec::new(),
                        });
                        groups.len() - 1
                    }
                };
                if let Some(grp) = groups.get_mut(g) {
                    grp.items.push(todo);
                    last = Some((g, grp.items.len() - 1));
                }
                continue;
            }
        }
        if (line.starts_with("  ") || line.starts_with('\t')) && !t.is_empty() {
            if let Some(todo) =
                last.and_then(|(g, i)| groups.get_mut(g).and_then(|g| g.items.get_mut(i)))
            {
                let note = line
                    .strip_prefix("    ")
                    .or_else(|| line.strip_prefix('\t'))
                    .unwrap_or(t);
                let note = note.trim_end();
                match &mut todo.notes {
                    Some(n) => {
                        n.push('\n');
                        n.push_str(note);
                    }
                    None => todo.notes = Some(note.to_string()),
                }
            }
        } else if !t.is_empty() {
            last = None;
        }
    }
    if groups.is_empty() {
        None
    } else {
        Some(groups)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::TodoList;

    #[test]
    fn written_and_read_back() {
        let tz = jiff::tz::TimeZone::UTC;
        let mut s = Store::fresh();
        s.add_list(TodoList::new("Garden"));
        let mut a = s.add_item("Garden", "Mow", false, 0);
        a.notes = Some("Front first\nthen back".into());
        s.update(a, 0, &tz);
        let mut b = s.add_item("Garden", "Weed", false, 0);
        b.done = true;
        s.update(b, 0, &tz);
        let text = export(&s);
        assert_eq!(
            text,
            "# To do\n\n\n# Garden\n\n- [ ] Mow\n    Front first\n    then back\n- [x] Weed\n"
        );
        let g = read(&text).unwrap();
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].name, "Garden");
        assert_eq!(
            g[0].items[0].notes.as_deref(),
            Some("Front first\nthen back")
        );
        assert!(g[0].items[1].done);
    }

    #[test]
    fn others_markdown() {
        let g = read("- [ ] before any heading\n# Shop\n* [X] milk\n- [ ]   \n- plain bullet\n  a stray line\n- [ ] eggs\n\tfree range\n").unwrap();
        assert_eq!(g[0].name, "To do");
        assert_eq!(g[1].name, "Shop");
        let titles: Vec<&str> = g[1].items.iter().map(|i| i.title.as_str()).collect();
        assert_eq!(titles, ["milk", "eggs"]);
        assert!(g[1].items[0].done);
        assert_eq!(g[1].items[0].notes, None);
        assert_eq!(g[1].items[1].notes.as_deref(), Some("free range"));
        assert_eq!(read("# Just a heading\n\nsome words"), None);
        assert_eq!(read(""), None);
    }
}
