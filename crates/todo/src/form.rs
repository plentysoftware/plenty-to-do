//! The two forms (0.20.4's `ListDialog` and `TodoSheet`, now the Change list dialog and the full-screen New to-do
//! and Change to-do): what's allowed, what's saved, and whether leaving would throw changes away.

use jiff::civil::Date;
use jiff::tz::TimeZone;

use crate::due::{day_and_time, due_from};
use crate::record::{TodoItem, TodoList, KIND_SHOPPING, KIND_TODO, MAX_NAME, PRIVATE};
use crate::store::Store;
use crate::words::{fill, w};

/// Why a list's name can't be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameProblem {
    /// Empty: "Give it a name first".
    Empty,
    /// Another list has it, whatever the case: "There's already a list with that name".
    Taken,
    /// Over 200 characters: "That name is too long. Keep it under 200 characters."
    TooLong,
}

impl NameProblem {
    /// In plain words.
    pub fn words(self) -> String {
        w(match self {
            NameProblem::Empty => "td_name_needed",
            NameProblem::Taken => "td_name_taken",
            NameProblem::TooLong => "td_name_too_long",
        })
    }
}

/// Checks a list's name (`old`: its name now, when changing one), in 0.20.4's order.
pub fn check_list_name(
    store: &Store,
    name: &str,
    old: Option<&str>,
) -> Result<String, NameProblem> {
    let n = name.trim();
    if n.is_empty() || n.starts_with('\u{0}') {
        return Err(NameProblem::Empty);
    }
    if store.name_taken(n, old) {
        return Err(NameProblem::Taken);
    }
    if n.chars().count() > MAX_NAME {
        return Err(NameProblem::TooLong);
    }
    Ok(n.to_string())
}

/// What the Change list dialog holds.
#[derive(Debug, Clone, PartialEq)]
pub struct ListForm {
    /// List name.
    pub name: String,
    /// Colour (0: automatic).
    pub color: i64,
    /// Shopping list.
    pub shopping: bool,
    /// Where it's kept: who it's shared with (`private`, `household`, `people:…`).
    pub share: String,
    /// Kept on this phone only.
    pub local: bool,
    /// The Home Assistant list it's kept in step with.
    pub ha_list: Option<String>,
}

impl ListForm {
    /// A new list (a shopping list from Shopping).
    pub fn new(shopping: bool) -> Self {
        ListForm {
            name: String::new(),
            color: 0,
            shopping,
            share: PRIVATE.into(),
            local: false,
            ha_list: None,
        }
    }

    /// The form for a list there is.
    pub fn of(l: &TodoList) -> Self {
        ListForm {
            name: l.name.clone(),
            color: l.color,
            shopping: l.is_shopping(),
            share: l.share.clone(),
            local: l.local,
            ha_list: l.ha_list.clone(),
        }
    }

    /// OK: checks the name, then adds the list or changes it (its to-dos follow). Returns its name.
    pub fn save(
        &self,
        store: &mut Store,
        old: Option<&TodoList>,
        now_ms: i64,
    ) -> Result<String, NameProblem> {
        let name = check_list_name(store, &self.name, old.map(|l| l.name.as_str()))?;
        let mut l = old.cloned().unwrap_or_else(|| TodoList::new(&name));
        l.name = name.clone();
        l.color = self.color;
        l.share = if self.local {
            PRIVATE.into()
        } else {
            self.share.clone()
        };
        l.ha_list = self.ha_list.clone();
        l.kind = if self.shopping {
            KIND_SHOPPING
        } else {
            KIND_TODO
        }
        .into();
        l.local = self.local;
        match old {
            None => {
                if !store.add_list(l) {
                    return Err(NameProblem::Taken);
                }
            }
            Some(o) => store.update_list(&o.name.clone(), l, now_ms),
        }
        Ok(name)
    }
}

/// What New to-do and Change to-do hold.
#[derive(Debug, Clone, PartialEq)]
pub struct TodoForm {
    /// What needs doing.
    pub title: String,
    /// Notes.
    pub notes: String,
    /// The day (When).
    pub day: Option<Date>,
    /// The time, minutes after midnight (`None`: all day).
    pub minutes: Option<i64>,
    /// Remind me.
    pub remind: bool,
    /// Minutes before.
    pub remind_before: i64,
    /// Repeat key.
    pub repeat: Option<String>,
    /// The list.
    pub list: String,
}

impl TodoForm {
    /// New to-do in a list (from Today: due today).
    pub fn new(list: &str, day: Option<Date>) -> Self {
        TodoForm {
            title: String::new(),
            notes: String::new(),
            day,
            minutes: None,
            remind: true,
            remind_before: 0,
            repeat: None,
            list: list.to_string(),
        }
    }

    /// Change to-do.
    pub fn of(item: &TodoItem, tz: &TimeZone) -> Self {
        let (day, minutes) = day_and_time(item, tz);
        TodoForm {
            title: item.title.clone(),
            notes: item.notes.clone().unwrap_or_default(),
            day,
            minutes,
            remind: item.remind,
            remind_before: item.remind_before,
            repeat: item.repeat.clone(),
            list: item.list.clone(),
        }
    }

    /// No date: the time and repeat go too.
    pub fn clear_day(&mut self) {
        self.day = None;
        self.minutes = None;
        self.repeat = None;
    }

    /// Whether anything differs from `item` (or, for a new one, from `start`).
    pub fn changed(&self, item: Option<&TodoItem>, start: &TodoForm, tz: &TimeZone) -> bool {
        let (due, due_date) = due_from(self.day, self.minutes, tz);
        match item {
            Some(i) => {
                self.title.trim() != i.title
                    || self.notes.trim() != i.notes.as_deref().unwrap_or("")
                    || self.list != i.list
                    || due != i.due
                    || due_date != i.due_date
                    || self.repeat != i.repeat
                    || self.remind != i.remind
                    || self.remind_before != i.remind_before
            }
            None => {
                let (sd, sdd) = due_from(start.day, start.minutes, tz);
                !self.title.trim().is_empty()
                    || !self.notes.trim().is_empty()
                    || self.list != start.list
                    || due != sd
                    || due_date != sdd
                    || self.repeat != start.repeat
            }
        }
    }

    /// Leaving asks "Throw away your changes?" only when something typed or changed would be lost.
    pub fn asks_on_leaving(
        &self,
        item: Option<&TodoItem>,
        start: &TodoForm,
        tz: &TimeZone,
    ) -> bool {
        self.changed(item, start, tz)
            && (item.is_some() || !self.title.trim().is_empty() || !self.notes.trim().is_empty())
    }

    /// Save: "Give it a name first" when the title is empty. Adds the list if it's gone, adds or changes the
    /// to-do (moving lists takes the new list's sharing and Home Assistant list). Returns the to-do and, when it
    /// moved, "Moved to House".
    pub fn save(
        &self,
        store: &mut Store,
        item: Option<&TodoItem>,
        new_at_top: bool,
        now_ms: i64,
        tz: &TimeZone,
    ) -> Result<(TodoItem, Option<String>), String> {
        let title = self.title.trim();
        if title.is_empty() {
            return Err(w("td_name_needed"));
        }
        let (due, due_date) = due_from(self.day, self.minutes, tz);
        if store.list(&self.list).is_none() {
            store.add_list(TodoList::new(&self.list));
        }
        let target = store.list(&self.list);
        let base = match item {
            Some(i) => i.clone(),
            None => store.add_item(&self.list, title, new_at_top, now_ms),
        };
        let moved = self.list != base.list;
        let mut n = base.clone();
        n.title = title.to_string();
        let notes = self.notes.trim_end();
        n.notes = (!notes.is_empty()).then(|| notes.to_string());
        n.due = due;
        n.due_date = due_date;
        n.remind = self.remind;
        n.remind_before = self.remind_before;
        n.repeat = if due.is_none() {
            None
        } else {
            self.repeat.clone()
        };
        n.list = self.list.clone();
        if moved {
            n.share = target
                .as_ref()
                .map(|l| l.share.clone())
                .unwrap_or(base.share.clone());
            n.ha_list = target.and_then(|l| l.ha_list);
            n.ha = None;
        }
        store.update(n.clone(), now_ms, tz);
        let words = (item.is_some() && moved).then(|| fill("td_moved_to", &[&self.list]));
        Ok((n, words))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::due::tests::{ms, tz};
    use jiff::civil::date;

    #[test]
    fn list_names() {
        let s = Store::fresh();
        assert_eq!(check_list_name(&s, "  ", None), Err(NameProblem::Empty));
        assert_eq!(
            check_list_name(&s, "\u{0}today", None),
            Err(NameProblem::Empty)
        );
        assert_eq!(check_list_name(&s, "TO DO", None), Err(NameProblem::Taken));
        assert_eq!(
            check_list_name(&s, "To Do", Some("To do")),
            Ok("To Do".into())
        );
        assert_eq!(
            check_list_name(&s, &"x".repeat(201), None),
            Err(NameProblem::TooLong)
        );
        assert_eq!(
            check_list_name(&s, &"x".repeat(200), None),
            Ok("x".repeat(200))
        );
        assert_eq!(
            NameProblem::TooLong.words(),
            "That name is too long. Keep it under 200 characters."
        );
    }

    #[test]
    fn the_change_list_dialog() {
        let mut s = Store::fresh();
        let mut f = ListForm::new(true);
        f.name = " Groceries ".into();
        assert_eq!(f.save(&mut s, None, 0), Ok("Groceries".into()));
        assert!(s.list("Groceries").unwrap().is_shopping());
        s.add_item("Groceries", "milk", true, 0);
        let old = s.list("Groceries").unwrap();
        let mut f = ListForm::of(&old);
        f.name = "Shop".into();
        f.local = true;
        f.share = "household".into();
        assert_eq!(f.save(&mut s, Some(&old), 0), Ok("Shop".into()));
        let l = s.list("Shop").unwrap();
        assert!(l.local && l.share == "private");
        assert_eq!(s.items(Some("Shop")).len(), 1);
        let mut f = ListForm::new(false);
        f.name = "shop".into();
        assert_eq!(f.save(&mut s, None, 0), Err(NameProblem::Taken));
    }

    #[test]
    fn new_and_change_to_do() {
        let bne = tz("Australia/Brisbane");
        let now = ms(&bne, 2026, 12, 14, 9, 0);
        let mut s = Store::fresh();
        s.add_list(TodoList::new("House"));
        let start = TodoForm::new("To do", Some(date(2026, 12, 14)));
        let mut f = start.clone();
        assert!(!f.asks_on_leaving(None, &start, &bne));
        assert_eq!(
            f.save(&mut s, None, true, now, &bne),
            Err("Give it a name first".into())
        );
        f.title = " Bins ".into();
        f.minutes = Some(18 * 60);
        f.repeat = Some("weekly".into());
        f.remind_before = 10;
        assert!(f.asks_on_leaving(None, &start, &bne));
        let (item, moved) = f.save(&mut s, None, true, now, &bne).unwrap();
        assert_eq!(moved, None);
        let got = s.item(&item.id).unwrap();
        assert_eq!(
            (got.title.as_str(), got.due, got.due_date.clone()),
            ("Bins", Some(ms(&bne, 2026, 12, 14, 18, 0)), None)
        );
        assert_eq!(
            (got.repeat.as_deref(), got.remind_before),
            (Some("weekly"), 10)
        );
        // change it: same form, nothing to ask
        let mut c = TodoForm::of(got, &bne);
        let item = got.clone();
        assert!(!c.asks_on_leaving(Some(&item), &c.clone(), &bne));
        c.list = "House".into();
        c.clear_day();
        assert!(c.asks_on_leaving(Some(&item), &c.clone(), &bne));
        let (moved_item, words) = c.save(&mut s, Some(&item), true, now, &bne).unwrap();
        assert_eq!(words.as_deref(), Some("Moved to House"));
        assert_eq!((moved_item.due, moved_item.repeat.clone()), (None, None));
        // a list that's gone is made again
        let mut g = TodoForm::new("Gone", None);
        g.title = "x".into();
        g.repeat = Some("daily".into());
        let (x, _) = g.save(&mut s, None, false, now, &bne).unwrap();
        assert!(s.list("Gone").is_some());
        assert_eq!(x.repeat, None); // no date, no repeat
    }
}
