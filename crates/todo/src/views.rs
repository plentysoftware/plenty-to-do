//! What each screen shows, worked out without drawing anything (0.20.4's `MainActivity`, `ListActivity` and
//! `TodoRows`, with the handover's §5 changes): Today's three groups, the smart lists, Lists and Shopping with
//! their chips, search and sort, each note's summary, inside a list with the Done fold, the line saying where a
//! list is kept, and what the menus offer.

use std::cmp::Ordering;

use jiff::tz::TimeZone;

use crate::access::{can_change, can_share, Me};
use crate::due::{
    date_of, day_start, due_at, due_words, is_late, long_date, start_of_day, TimeStyle,
};
use crate::record::{TodoItem, TodoList, DEFAULT_LIST};
use crate::store::Store;
use crate::words::{count, fill, w};

/// Does a to-do match a search (its title or notes, whatever the case)? An empty search matches everything.
pub fn matches(item: &TodoItem, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    q.is_empty()
        || item.title.to_lowercase().contains(&q)
        || item
            .notes
            .as_deref()
            .is_some_and(|n| n.to_lowercase().contains(&q))
}

/// Does a list match a search (its name, or any of its to-dos)?
pub fn list_matches(list: &TodoList, items: &[TodoItem], query: &str) -> bool {
    let q = query.trim();
    q.is_empty()
        || list.name.to_lowercase().contains(&q.to_lowercase())
        || items.iter().any(|i| i.list == list.name && matches(i, q))
}

fn by_due(a: Option<i64>, b: Option<i64>) -> Ordering {
    a.unwrap_or(i64::MAX).cmp(&b.unwrap_or(i64::MAX))
}

/// The lists (by name) whose to-dos Today leaves out: archived and shopping lists.
fn left_out_of_today(store: &Store) -> Vec<String> {
    store
        .lists()
        .into_iter()
        .filter(|l| l.archived || l.is_shopping())
        .map(|l| l.name)
        .collect()
}

/// Today's screen: Overdue, Today, Coming up (the next week), and the words when there's nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct TodayView {
    /// Open to-dos due before today (or a time already gone today, before today's start), oldest first.
    pub overdue: Vec<TodoItem>,
    /// Due today: open ones by time, then the ones ticked today.
    pub today: Vec<TodoItem>,
    /// Open to-dos due in the next seven days after today.
    pub coming: Vec<TodoItem>,
    /// What to say under Today when it has nothing.
    pub empty: Option<String>,
}

/// Works out Today. Shopping lists and archived lists are left out.
pub fn today(store: &Store, query: &str, now_ms: i64, tz: &TimeZone) -> TodayView {
    let skip = left_out_of_today(store);
    let all: Vec<TodoItem> = store
        .items(None)
        .into_iter()
        .filter(|i| !skip.contains(&i.list) && matches(i, query))
        .collect();
    let today = start_of_day(now_ms, tz);
    let tomorrow = crate::due::end_of_day(now_ms, tz) + 1;
    let week = date_of(now_ms, tz)
        .checked_add(jiff::Span::new().days(8))
        .map(|d| day_start(d, tz))
        .unwrap_or(i64::MAX);
    let mut overdue: Vec<TodoItem> = all
        .iter()
        .filter(|i| !i.done && is_late(i, now_ms, tz) && due_at(i, tz).unwrap_or(0) < today)
        .cloned()
        .collect();
    overdue.sort_by(|a, b| by_due(due_at(a, tz), due_at(b, tz)));
    let mut due_today: Vec<TodoItem> = all
        .iter()
        .filter(|i| {
            due_at(i, tz).is_some_and(|d| d >= today && d < tomorrow)
                && (!i.done || i.updated >= today)
                && !overdue.iter().any(|o| o.id == i.id)
        })
        .cloned()
        .collect();
    due_today.sort_by(|a, b| {
        a.done
            .cmp(&b.done)
            .then_with(|| by_due(due_at(a, tz), due_at(b, tz)))
    });
    let mut coming: Vec<TodoItem> = all
        .iter()
        .filter(|i| !i.done && due_at(i, tz).is_some_and(|d| d >= tomorrow && d < week))
        .cloned()
        .collect();
    coming.sort_by(|a, b| by_due(due_at(a, tz), due_at(b, tz)));
    let searching = !query.trim().is_empty();
    let empty = if !due_today.is_empty() {
        None
    } else if searching {
        Some(w("td_nothing_found"))
    } else if overdue.is_empty() && coming.is_empty() {
        Some(w("td_nothing_due"))
    } else {
        Some(w("td_nothing_today"))
    };
    TodayView {
        overdue,
        today: due_today,
        coming,
        empty,
    }
}

/// "Overdue".
pub fn overdue_label() -> String {
    w("td_overdue")
}

/// "Today · Monday 14 December".
pub fn today_label(now_ms: i64, tz: &TimeZone) -> String {
    fill("td_today_label", &[&long_date(date_of(now_ms, tz))])
}

/// "Coming up".
pub fn coming_label() -> String {
    w("td_coming_up")
}

/// The two smart lists, which gather to-dos from every list (not shopping lists).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Smart {
    /// Due today, or late.
    Today,
    /// Due after today.
    Upcoming,
}

impl Smart {
    /// The name 0.20.4 opened it by (no list can be called this).
    pub fn key(self) -> &'static str {
        match self {
            Smart::Today => "\u{0}today",
            Smart::Upcoming => "\u{0}upcoming",
        }
    }

    /// From a list name, if it's one of these.
    pub fn of(name: &str) -> Option<Smart> {
        [Smart::Today, Smart::Upcoming]
            .into_iter()
            .find(|s| s.key() == name)
    }

    /// Its title.
    pub fn title(self) -> String {
        w(match self {
            Smart::Today => "td_today",
            Smart::Upcoming => "td_upcoming",
        })
    }

    /// The line under its bar.
    pub fn info(self) -> String {
        w(match self {
            Smart::Today => "td_today_detail",
            Smart::Upcoming => "td_upcoming_detail",
        })
    }

    /// Its to-dos: open ones, soonest first.
    pub fn items(self, store: &Store, now_ms: i64, tz: &TimeZone) -> Vec<TodoItem> {
        let shopping: Vec<String> = store
            .lists()
            .into_iter()
            .filter(TodoList::is_shopping)
            .map(|l| l.name)
            .collect();
        let mut out: Vec<TodoItem> = store
            .items(None)
            .into_iter()
            .filter(|i| !i.done && !shopping.contains(&i.list))
            .filter(|i| {
                let soon = crate::due::is_today_or_late(i, now_ms, tz);
                match self {
                    Smart::Today => soon,
                    Smart::Upcoming => due_at(i, tz).is_some() && !soon,
                }
            })
            .collect();
        out.sort_by(|a, b| by_due(due_at(a, tz), due_at(b, tz)));
        out
    }
}

/// How lists are sorted on Lists and Shopping (`list_sort`). Pinned lists always come first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListSort {
    /// Your own order, by dragging.
    Custom,
    /// A to Z.
    Az,
    /// Z to A.
    Za,
    /// Soonest due first, no date last.
    Due,
}

impl ListSort {
    /// Its key in Settings.
    pub fn key(self) -> &'static str {
        match self {
            ListSort::Custom => "custom",
            ListSort::Az => "az",
            ListSort::Za => "za",
            ListSort::Due => "due",
        }
    }

    /// From its key (anything else: Custom).
    pub fn parse(key: &str) -> ListSort {
        match key {
            "az" => ListSort::Az,
            "za" => ListSort::Za,
            "due" => ListSort::Due,
            _ => ListSort::Custom,
        }
    }

    /// Its words.
    pub fn words(self) -> String {
        w(match self {
            ListSort::Custom => "td_sort_custom",
            ListSort::Az => "td_sort_az",
            ListSort::Za => "td_sort_za",
            ListSort::Due => "td_sort_due",
        })
    }

    /// The sort menu: `(words, ticked, what picking it chooses)`. A to Z, tapped again, is Z to A.
    pub fn menu(self) -> Vec<(String, bool, ListSort)> {
        let az = matches!(self, ListSort::Az | ListSort::Za);
        let (words, next) = if self == ListSort::Az {
            (ListSort::Za.words(), ListSort::Za)
        } else {
            (ListSort::Az.words(), ListSort::Az)
        };
        vec![
            (
                ListSort::Custom.words(),
                self == ListSort::Custom,
                ListSort::Custom,
            ),
            (words, az, next),
            (ListSort::Due.words(), self == ListSort::Due, ListSort::Due),
        ]
    }
}

/// The chips on Lists and Shopping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chip {
    /// Every list not archived.
    All,
    /// Pinned ones (not archived).
    Pinned,
    /// Shared ones and Home Assistant's (not archived). Not on Shopping.
    Shared,
    /// Archived ones.
    Archived,
}

impl Chip {
    /// The chips for Lists, or Shopping (no Shared).
    pub fn for_tab(shopping: bool) -> Vec<Chip> {
        if shopping {
            vec![Chip::All, Chip::Pinned, Chip::Archived]
        } else {
            vec![Chip::All, Chip::Pinned, Chip::Shared, Chip::Archived]
        }
    }

    /// Its words.
    pub fn words(self) -> String {
        w(match self {
            Chip::All => "td_chip_all",
            Chip::Pinned => "td_chip_pinned",
            Chip::Shared => "td_chip_shared",
            Chip::Archived => "td_chip_archived",
        })
    }

    fn keeps(self, l: &TodoList) -> bool {
        match self {
            Chip::All => !l.archived,
            Chip::Pinned => l.pinned && !l.archived,
            Chip::Shared => (l.is_shared() || l.ha_list.is_some()) && !l.archived,
            Chip::Archived => l.archived,
        }
    }

    /// What to say when this chip (or a search) shows nothing.
    pub fn empty_words(self, searching: bool) -> String {
        w(if searching {
            "td_empty_search"
        } else {
            match self {
                Chip::Archived => "td_empty_archived",
                Chip::Pinned => "td_empty_pinned",
                Chip::Shared => "td_empty_shared",
                Chip::All => "td_no_lists",
            }
        })
    }
}

/// The lists on Lists (or Shopping): the chip, the search, the sort, pinned first.
pub fn notes(
    store: &Store,
    shopping: bool,
    chip: Chip,
    query: &str,
    sort: ListSort,
    tz: &TimeZone,
) -> Vec<TodoList> {
    let items = store.items(None);
    let mut lists: Vec<TodoList> = store
        .lists()
        .into_iter()
        .filter(|l| l.is_shopping() == shopping && chip.keeps(l))
        .filter(|l| list_matches(l, &items, query))
        .collect();
    let soonest = |l: &TodoList| {
        items
            .iter()
            .filter(|i| i.list == l.name && !i.done)
            .filter_map(|i| due_at(i, tz))
            .min()
    };
    match sort {
        ListSort::Az => lists.sort_by_key(|l| l.name.to_lowercase()),
        ListSort::Za => lists.sort_by_key(|l| std::cmp::Reverse(l.name.to_lowercase())),
        ListSort::Due => lists.sort_by(|a, b| by_due(soonest(a), soonest(b))),
        ListSort::Custom => {}
    }
    lists.sort_by_key(|l| !l.pinned);
    lists
}

/// No lists of this kind at all: the empty screen ("No lists yet" · its line · Make a list).
pub fn no_lists_yet(store: &Store, shopping: bool) -> Option<(String, String, String)> {
    if store.lists().iter().any(|l| l.is_shopping() == shopping) {
        None
    } else {
        Some((w("td_no_lists_title"), w("td_no_lists"), w("td_make_list")))
    }
}

/// The badge a list wears.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Badge {
    /// Kept in step with Home Assistant (in the Home Assistant colour).
    HomeAssistant,
    /// The household's.
    Household,
    /// Shared.
    Shared,
}

impl Badge {
    /// A list's badge, if any (Home Assistant first, then Household, then Shared).
    pub fn of(l: &TodoList) -> Option<Badge> {
        if l.ha_list.is_some() {
            Some(Badge::HomeAssistant)
        } else if l.is_household() {
            Some(Badge::Household)
        } else if l.is_shared() {
            Some(Badge::Shared)
        } else {
            None
        }
    }

    /// Its words on the badge ("HA").
    pub fn words(self) -> String {
        w(match self {
            Badge::HomeAssistant => "td_ha_short",
            Badge::Household => "td_household",
            Badge::Shared => "td_shared",
        })
    }

    /// Its words for screen readers ("Home Assistant").
    pub fn spoken(self) -> String {
        w(match self {
            Badge::HomeAssistant => "td_ha_badge",
            Badge::Household => "td_household",
            Badge::Shared => "td_shared",
        })
    }
}

/// What a list's note (or Planner card) shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteSummary {
    /// "4 to do", "All done" or "Nothing on it yet".
    pub count: String,
    /// The first few open to-dos (3 in a grid, 2 in one column).
    pub preview: Vec<String>,
    /// "and 2 more".
    pub more: Option<String>,
    /// Planner: "2 of 6 done".
    pub done_of: String,
    /// Planner's bar: done out of all, 0 to 100.
    pub progress: u8,
    /// Its badge.
    pub badge: Option<Badge>,
    /// The pin's words for screen readers: "Pin House" or "Unpin House".
    pub pin_words: String,
    /// The whole note for screen readers: "House, Pinned, Household, 4 to do".
    pub spoken: String,
}

/// A list's note.
pub fn summary(store: &Store, list: &TodoList, grid: bool, selected: bool) -> NoteSummary {
    let items = store.items(Some(&list.name));
    let open: Vec<&TodoItem> = items.iter().filter(|i| !i.done).collect();
    let count_words = if items.is_empty() {
        w("td_list_empty")
    } else if open.is_empty() {
        w("td_all_done")
    } else {
        count("td_to_do_count", open.len() as i64)
    };
    let showing = if grid { 3 } else { 2 };
    let done = items.len() - open.len();
    let badge = Badge::of(list);
    let mut spoken = vec![list.name.clone()];
    if list.pinned {
        spoken.push(w("td_pinned"));
    }
    if let Some(b) = badge {
        spoken.push(b.spoken());
    }
    spoken.push(count_words.clone());
    if selected {
        spoken.push(w("td_selected"));
    }
    NoteSummary {
        count: count_words,
        preview: open.iter().take(showing).map(|i| i.title.clone()).collect(),
        more: (open.len() > showing)
            .then(|| fill("td_and_more", &[&(open.len() - showing).to_string()])),
        done_of: fill("td_done_of", &[&done.to_string(), &items.len().to_string()]),
        progress: if items.is_empty() {
            0
        } else {
            (100 * done / items.len()) as u8
        },
        badge,
        pin_words: fill(
            if list.pinned {
                "td_unpin_named"
            } else {
                "td_pin_named"
            },
            &[&list.name],
        ),
        spoken: spoken.join(", "),
    }
}

/// A to-do's detail line: its list (on Today), when it's due ("Due" first when late, or "Done" on Today), its
/// repeat and the first line of its notes, joined with " · ".
pub fn detail_line(
    item: &TodoItem,
    show_list: bool,
    now_ms: i64,
    tz: &TimeZone,
    style: TimeStyle,
) -> String {
    let mut parts: Vec<String> = Vec::new();
    if show_list {
        parts.push(item.list.clone());
    }
    if item.done && show_list {
        parts.push(w("td_done"));
    } else if let Some(d) = due_words(item, now_ms, tz, style) {
        if !item.done && is_late(item, now_ms, tz) {
            parts.push(format!("{} {d}", w("td_due")));
        } else {
            parts.push(d);
        }
    }
    if let Some(r) = item
        .repeat
        .as_deref()
        .and_then(crate::repeat::Repeat::parse)
    {
        parts.push(r.words());
    }
    if let Some(first) = item
        .notes
        .as_deref()
        .and_then(|n| n.lines().next())
        .filter(|l| !l.is_empty())
    {
        parts.push(first.to_string());
    }
    parts.join(" · ")
}

/// Whether a to-do shows the HA badge.
pub fn ha_badge(item: &TodoItem, list: Option<&TodoList>) -> bool {
    item.ha_list.is_some() || list.is_some_and(|l| l.ha_list.is_some())
}

/// What screen readers say for a to-do: its title and detail line.
pub fn spoken_row(item: &TodoItem, detail: &str) -> String {
    [item.title.as_str(), detail]
        .iter()
        .filter(|s| !s.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(", ")
}

/// The tick's words for screen readers: "Mark done: Bins".
pub fn tick_words(item: &TodoItem) -> String {
    format!(
        "{}: {}",
        w(if item.done {
            "td_mark_not_done"
        } else {
            "td_mark_done"
        }),
        item.title
    )
}

/// Inside a list.
#[derive(Debug, Clone, PartialEq)]
pub struct ListRows {
    /// The to-dos in the list's body (open ones; or all, crossed out where done, without the fold).
    pub open: Vec<TodoItem>,
    /// The Done fold's to-dos (empty without the fold, or while it's hidden).
    pub done: Vec<TodoItem>,
    /// "Done (2), tap to hide".
    pub fold: Option<String>,
    /// A quiet line when nothing is left to do.
    pub empty: Option<String>,
}

/// A list's rows. `ticked_to_bottom`: the setting; `show_done`: the fold is open.
pub fn list_rows(
    items: Vec<TodoItem>,
    ticked_to_bottom: bool,
    show_done: bool,
    smart: bool,
) -> ListRows {
    let any = !items.is_empty();
    let (open, done): (Vec<TodoItem>, Vec<TodoItem>) = if ticked_to_bottom {
        items.into_iter().partition(|i| !i.done)
    } else {
        let mut all = items;
        all.sort_by(|a, b| a.order.partial_cmp(&b.order).unwrap_or(Ordering::Equal));
        (all, Vec::new())
    };
    let empty = if open.iter().all(|i| i.done) {
        Some(w(if smart {
            "td_nothing_due"
        } else if any {
            "td_all_done"
        } else {
            "td_add_first"
        }))
    } else {
        None
    };
    let fold = (!done.is_empty()).then(|| {
        fill(
            if show_done {
                "td_done_count_hide"
            } else {
                "td_done_count_show"
            },
            &[&done.len().to_string()],
        )
    });
    ListRows {
        open,
        done: if show_done { done } else { Vec::new() },
        fold,
        empty,
    }
}

/// The line under a list's bar saying where it's kept. `share_words`: Plenty Core's words for its share ("Everyone
/// in the household").
pub fn info_line(list: &TodoList, me: &Me, share_words: &str) -> Option<String> {
    if list.ha_list.is_some() {
        Some(w("td_ha_list_info"))
    } else if !can_change(Some(list), me) {
        Some(w("td_view_only_info"))
    } else if list.is_household() {
        Some(w("td_household_info"))
    } else if list.is_shared() {
        Some(fill("td_shared_info", &[share_words]))
    } else if list.local {
        Some(w("td_on_phone_only"))
    } else {
        None
    }
}

/// What a list's screen offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListMenu {
    /// The Add a to-do bar (gone on a view-only list).
    pub add_bar: bool,
    /// Change list (the pencil).
    pub change_list: bool,
    /// Archive, with its words ("Archive" or "Take out of Archived").
    pub archive: Option<String>,
    /// Clear done ones.
    pub clear_done: bool,
    /// Delete list.
    pub delete: bool,
    /// Send once, Share as text, Share.
    pub share: bool,
}

/// The menu for a list (or a smart list: no Change list, Archive, Clear done ones or Delete).
pub fn list_menu(list: Option<&TodoList>, smart: bool, me: &Me) -> ListMenu {
    let change = !smart && can_change(list, me);
    ListMenu {
        add_bar: change,
        change_list: change,
        archive: (!smart && list.is_some()).then(|| {
            w(if list.is_some_and(|l| l.archived) {
                "td_unarchive"
            } else {
                "td_archive"
            })
        }),
        clear_done: change,
        delete: !smart && can_share(list, me),
        share: true,
    }
}

/// The selecting bar's actions for the lists picked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    /// "2 selected".
    pub title: String,
    /// "Pin", or "Unpin" when every one is pinned.
    pub pin: String,
    /// "Archive", or "Take out of Archived" when every one is archived.
    pub archive: String,
    /// Delete is offered (every one is yours to delete).
    pub delete: bool,
    /// The line when it isn't: "You can only delete lists you made."
    pub delete_line: Option<String>,
}

/// The selecting bar for these lists.
pub fn selection(lists: &[&TodoList], me: &Me) -> Selection {
    let all_pinned = !lists.is_empty() && lists.iter().all(|l| l.pinned);
    let all_archived = !lists.is_empty() && lists.iter().all(|l| l.archived);
    let delete = crate::access::can_delete_all(lists, me);
    Selection {
        title: fill("td_arranging", &[&lists.len().to_string()]),
        pin: w(if all_pinned { "td_unpin" } else { "td_pin" }),
        archive: w(if all_archived {
            "td_unarchive"
        } else {
            "td_archive"
        }),
        delete,
        delete_line: (!delete).then(|| w("td_only_delete_yours")),
    }
}

/// What the + on Today opens New to-do in: the first list you can add to (not a shopping list if there's
/// another), else "To do".
pub fn list_for_new_todo(store: &Store, me: &Me) -> String {
    let lists = store.lists();
    lists
        .iter()
        .find(|l| !l.archived && !l.is_shopping() && can_change(Some(l), me))
        .or_else(|| {
            lists
                .iter()
                .find(|l| !l.archived && can_change(Some(l), me))
        })
        .map(|l| l.name.clone())
        .unwrap_or_else(|| DEFAULT_LIST.into())
}

/// The lists the to-do screen's List row offers: ones you can add to, not archived (and the to-do's own).
pub fn lists_for_editor(store: &Store, current: &str, me: &Me) -> Vec<String> {
    store
        .lists()
        .into_iter()
        .filter(|l| (!l.archived && can_change(Some(l), me)) || l.name == current)
        .map(|l| l.name)
        .collect()
}

/// What the Add a to-do bar adds: each line pasted becomes a to-do ("- " and "[ ] " taken off), in the order
/// pasted; `None` when nothing is typed (the full New to-do screen opens instead). Add each with
/// [`Store::add_item`] in the order given.
pub fn add_bar_lines(text: &str, new_at_top: bool) -> Option<Vec<String>> {
    let lines: Vec<String> = text
        .lines()
        .map(|l| {
            let t = l.trim();
            let t = t.strip_prefix("- ").unwrap_or(t);
            let t = t.strip_prefix("[ ] ").unwrap_or(t);
            t.trim().to_string()
        })
        .filter(|l| !l.is_empty())
        .collect();
    if lines.is_empty() {
        return None;
    }
    Some(if new_at_top {
        lines.into_iter().rev().collect()
    } else {
        lines
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::due::tests::{ms, tz};
    use crate::record::{HOUSEHOLD, KIND_SHOPPING};

    fn bne() -> TimeZone {
        tz("Australia/Brisbane")
    }

    fn add(
        s: &mut Store,
        list: &str,
        title: &str,
        due: Option<i64>,
        due_date: Option<&str>,
        done: bool,
        now: i64,
    ) {
        let mut i = s.add_item(list, title, false, now);
        i.due = due;
        i.due_date = due_date.map(str::to_string);
        i.done = done;
        s.update(i, now, &bne());
    }

    fn titles(items: &[TodoItem]) -> Vec<&str> {
        items.iter().map(|i| i.title.as_str()).collect()
    }

    #[test]
    fn todays_three_groups() {
        let tz = bne();
        let now = ms(&tz, 2026, 12, 14, 15, 0);
        let mut s = Store::fresh();
        let mut shop = TodoList::new("Shop");
        shop.kind = KIND_SHOPPING.into();
        s.add_list(shop);
        let mut old = TodoList::new("Old");
        old.archived = true;
        s.add_list(old);
        add(
            &mut s,
            "To do",
            "Later today",
            Some(ms(&tz, 2026, 12, 14, 18, 0)),
            None,
            false,
            now,
        );
        add(
            &mut s,
            "To do",
            "Earlier today",
            Some(ms(&tz, 2026, 12, 14, 9, 0)),
            None,
            false,
            now,
        );
        add(
            &mut s,
            "To do",
            "All day",
            Some(ms(&tz, 2026, 12, 14, 0, 0)),
            Some("2026-12-14"),
            false,
            now,
        );
        add(
            &mut s,
            "To do",
            "Ticked today",
            Some(ms(&tz, 2026, 12, 14, 8, 0)),
            None,
            true,
            now,
        );
        add(
            &mut s,
            "To do",
            "Yesterday",
            None,
            Some("2026-12-13"),
            false,
            now,
        );
        add(
            &mut s,
            "To do",
            "Last week",
            Some(ms(&tz, 2026, 12, 7, 9, 0)),
            None,
            false,
            now,
        );
        add(
            &mut s,
            "To do",
            "Tomorrow",
            None,
            Some("2026-12-15"),
            false,
            now,
        );
        add(
            &mut s,
            "To do",
            "In a week",
            None,
            Some("2026-12-21"),
            false,
            now,
        );
        add(
            &mut s,
            "To do",
            "Too far",
            None,
            Some("2026-12-22"),
            false,
            now,
        );
        add(&mut s, "To do", "No date", None, None, false, now);
        add(&mut s, "Shop", "Milk", None, Some("2026-12-14"), false, now);
        add(
            &mut s,
            "Old",
            "Archived one",
            None,
            Some("2026-12-14"),
            false,
            now,
        );
        let v = today(&s, "", now, &tz);
        assert_eq!(titles(&v.overdue), ["Last week", "Yesterday"]);
        // a time earlier today is late, but stays under Today
        assert_eq!(
            titles(&v.today),
            ["All day", "Earlier today", "Later today", "Ticked today"]
        );
        assert_eq!(titles(&v.coming), ["Tomorrow", "In a week"]);
        assert_eq!(v.empty, None);
        let v = today(&s, "TOMORROW", now, &tz);
        assert_eq!(titles(&v.coming), ["Tomorrow"]);
        assert_eq!(v.empty.as_deref(), Some("No to-dos match"));
        assert_eq!(today_label(now, &tz), "Today · Monday 14 December");
        assert_eq!(overdue_label(), "Overdue");
        assert_eq!(coming_label(), "Coming up");
        // nothing at all due
        let empty = Store::fresh();
        assert_eq!(
            today(&empty, "", now, &tz).empty.as_deref(),
            Some("Nothing due. Nice.")
        );
        let mut only_later = Store::fresh();
        add(
            &mut only_later,
            "To do",
            "Tomorrow",
            None,
            Some("2026-12-15"),
            false,
            now,
        );
        assert_eq!(
            today(&only_later, "", now, &tz).empty.as_deref(),
            Some("Nothing due today. Tap + to add something.")
        );
    }

    #[test]
    fn a_to_do_ticked_yesterday_leaves_today() {
        let tz = bne();
        let yesterday = ms(&tz, 2026, 12, 13, 15, 0);
        let mut s = Store::fresh();
        add(
            &mut s,
            "To do",
            "Done early",
            None,
            Some("2026-12-14"),
            true,
            yesterday,
        );
        let v = today(&s, "", ms(&tz, 2026, 12, 14, 9, 0), &tz);
        assert!(v.today.is_empty());
    }

    #[test]
    fn smart_lists() {
        let tz = bne();
        let now = ms(&tz, 2026, 12, 14, 15, 0);
        let mut s = Store::fresh();
        add(
            &mut s,
            "To do",
            "Late",
            None,
            Some("2026-12-10"),
            false,
            now,
        );
        add(
            &mut s,
            "To do",
            "Today",
            Some(now + 60_000),
            None,
            false,
            now,
        );
        add(
            &mut s,
            "To do",
            "Next year",
            None,
            Some("2027-12-10"),
            false,
            now,
        );
        add(
            &mut s,
            "To do",
            "Next week",
            None,
            Some("2026-12-21"),
            false,
            now,
        );
        add(&mut s, "To do", "Done", None, Some("2026-12-14"), true, now);
        add(&mut s, "To do", "Undated", None, None, false, now);
        assert_eq!(titles(&Smart::Today.items(&s, now, &tz)), ["Late", "Today"]);
        assert_eq!(
            titles(&Smart::Upcoming.items(&s, now, &tz)),
            ["Next week", "Next year"]
        );
        assert_eq!(Smart::of("\u{0}today"), Some(Smart::Today));
        assert_eq!(Smart::of("today"), None);
        assert_eq!(Smart::Upcoming.info(), "Due after today");
        let menu = list_menu(None, true, &Me::default());
        assert!(
            !menu.change_list
                && menu.archive.is_none()
                && !menu.clear_done
                && !menu.delete
                && !menu.add_bar
        );
    }

    #[test]
    fn lists_chips_search_and_sort() {
        let tz = bne();
        let now = ms(&tz, 2026, 12, 14, 15, 0);
        let mut s = Store::empty();
        for n in ["banana", "Apple", "cherry", "Date"] {
            s.add_list(TodoList::new(n));
        }
        let mut shop = TodoList::new("Groceries");
        shop.kind = KIND_SHOPPING.into();
        s.add_list(shop);
        s.set_list_flags("cherry", Some(true), None, None, None);
        s.set_list_flags("Date", None, Some(true), None, None);
        let mut house = TodoList::new("House");
        house.share = HOUSEHOLD.into();
        s.add_list(house);
        let mut ha = TodoList::new("HA");
        ha.ha_list = Some("todo.ha".into());
        s.add_list(ha);
        add(
            &mut s,
            "banana",
            "Peel",
            None,
            Some("2026-12-20"),
            false,
            now,
        );
        add(
            &mut s,
            "Apple",
            "Core it",
            None,
            Some("2026-12-16"),
            false,
            now,
        );
        add(&mut s, "Apple", "Old", None, Some("2026-12-01"), true, now);
        let names = |v: Vec<TodoList>| v.into_iter().map(|l| l.name).collect::<Vec<_>>();
        assert_eq!(
            names(notes(&s, false, Chip::All, "", ListSort::Custom, &tz)),
            ["cherry", "banana", "Apple", "House", "HA"]
        );
        assert_eq!(
            names(notes(&s, false, Chip::All, "", ListSort::Az, &tz)),
            ["cherry", "Apple", "banana", "HA", "House"]
        );
        assert_eq!(
            names(notes(&s, false, Chip::All, "", ListSort::Za, &tz)),
            ["cherry", "House", "HA", "banana", "Apple"]
        );
        assert_eq!(
            names(notes(&s, false, Chip::All, "", ListSort::Due, &tz)),
            ["cherry", "Apple", "banana", "House", "HA"]
        );
        assert_eq!(
            names(notes(&s, false, Chip::Pinned, "", ListSort::Custom, &tz)),
            ["cherry"]
        );
        assert_eq!(
            names(notes(&s, false, Chip::Shared, "", ListSort::Custom, &tz)),
            ["House", "HA"]
        );
        assert_eq!(
            names(notes(&s, false, Chip::Archived, "", ListSort::Custom, &tz)),
            ["Date"]
        );
        assert_eq!(
            names(notes(&s, false, Chip::All, "peel", ListSort::Custom, &tz)),
            ["banana"]
        );
        assert_eq!(
            names(notes(&s, false, Chip::All, " app ", ListSort::Custom, &tz)),
            ["Apple"]
        );
        assert_eq!(
            names(notes(&s, true, Chip::All, "", ListSort::Custom, &tz)),
            ["Groceries"]
        );
        assert_eq!(Chip::for_tab(true).len(), 3);
        assert_eq!(Chip::Shared.empty_words(false), "No shared lists yet. Lists you share through Plenty Connect, and Home Assistant's lists, show here.");
        assert_eq!(
            Chip::Pinned.empty_words(true),
            "No lists match your search."
        );
        assert!(no_lists_yet(&s, true).is_none());
        let (title, line, button) = no_lists_yet(&Store::empty(), false).unwrap();
        assert_eq!(
            (title.as_str(), button.as_str()),
            ("No lists yet", "Make a list")
        );
        assert_eq!(
            line,
            "Lists you make, and lists people share with you, show up here."
        );
    }

    #[test]
    fn the_sort_menu() {
        let words = |s: ListSort| s.menu().into_iter().map(|m| (m.0, m.1)).collect::<Vec<_>>();
        assert_eq!(
            words(ListSort::Custom),
            [
                ("Custom".into(), true),
                ("A to Z".into(), false),
                ("Due date".into(), false)
            ]
        );
        assert_eq!(words(ListSort::Az)[1], ("Z to A".into(), true));
        assert_eq!(ListSort::Az.menu()[1].2, ListSort::Za);
        assert_eq!(ListSort::Za.menu()[1].2, ListSort::Az);
        assert_eq!(ListSort::parse("nonsense"), ListSort::Custom);
        for s in [ListSort::Custom, ListSort::Az, ListSort::Za, ListSort::Due] {
            assert_eq!(ListSort::parse(s.key()), s);
        }
    }

    #[test]
    fn note_summaries() {
        let tz = bne();
        let mut s = Store::fresh();
        let l = s.list("To do").unwrap();
        assert_eq!(summary(&s, &l, true, false).count, "Nothing on it yet");
        for t in ["a", "b", "c", "d", "e"] {
            add(&mut s, "To do", t, None, None, false, 0);
        }
        add(&mut s, "To do", "f", None, None, true, 0);
        let n = summary(&s, &l, true, false);
        assert_eq!(n.count, "5 to do");
        assert_eq!(n.preview, ["a", "b", "c"]);
        assert_eq!(n.more.as_deref(), Some("and 2 more"));
        assert_eq!((n.done_of.as_str(), n.progress), ("1 of 6 done", 16));
        assert_eq!(n.pin_words, "Pin To do");
        assert_eq!(n.spoken, "To do, 5 to do");
        let n = summary(&s, &l, false, true);
        assert_eq!(n.preview.len(), 2);
        assert_eq!(n.more.as_deref(), Some("and 3 more"));
        assert!(n.spoken.ends_with("Selected"));
        let _ = tz;
        let mut ha = TodoList::new("H");
        ha.ha_list = Some("todo.h".into());
        ha.share = "household".into();
        ha.owner = Some(HOUSEHOLD.into());
        assert_eq!(Badge::of(&ha), Some(Badge::HomeAssistant));
        assert_eq!(Badge::HomeAssistant.words(), "HA");
        ha.ha_list = None;
        assert_eq!(Badge::of(&ha), Some(Badge::Household));
        ha.owner = None;
        assert_eq!(Badge::of(&ha), Some(Badge::Shared));
        ha.share = "private".into();
        assert_eq!(Badge::of(&ha), None);
    }

    #[test]
    fn detail_lines() {
        let tz = bne();
        let now = ms(&tz, 2026, 12, 14, 15, 0);
        let s = TimeStyle::default();
        let mut i = TodoItem::new("House", "Bins", 0);
        i.due = Some(ms(&tz, 2026, 12, 14, 17, 30));
        i.repeat = Some("weekly".into());
        i.notes = Some("Green bin\nand the yellow".into());
        assert_eq!(
            detail_line(&i, true, now, &tz, s),
            "House · Today 5:30 pm · Every week · Green bin"
        );
        assert_eq!(
            detail_line(&i, false, now, &tz, s),
            "Today 5:30 pm · Every week · Green bin"
        );
        i.done = true;
        assert_eq!(
            detail_line(&i, true, now, &tz, s),
            "House · Done · Every week · Green bin"
        );
        let mut late = TodoItem::new("House", "Rent", 0);
        late.due_date = Some("2026-12-13".into());
        assert_eq!(
            detail_line(&late, true, now, &tz, s),
            "House · Due Yesterday"
        );
        assert_eq!(
            detail_line(&TodoItem::new("a", "b", 0), false, now, &tz, s),
            ""
        );
        assert_eq!(
            spoken_row(&late, "House · Due Yesterday"),
            "Rent, House · Due Yesterday"
        );
        assert_eq!(tick_words(&late), "Mark done: Rent");
        assert!(!ha_badge(&late, None));
    }

    #[test]
    fn inside_a_list() {
        let mut a = TodoItem::new("L", "a", 0);
        a.order = 2.0;
        let mut b = TodoItem::new("L", "b", 0);
        b.order = 1.0;
        b.done = true;
        let r = list_rows(vec![a.clone(), b.clone()], true, true, false);
        assert_eq!((titles(&r.open), titles(&r.done)), (vec!["a"], vec!["b"]));
        assert_eq!(r.fold.as_deref(), Some("Done (1), tap to hide"));
        let r = list_rows(vec![a.clone(), b.clone()], true, false, false);
        assert!(r.done.is_empty());
        assert_eq!(r.fold.as_deref(), Some("Done (1), tap to show"));
        // off: they stay where they are
        let r = list_rows(vec![a.clone(), b.clone()], false, true, false);
        assert_eq!(titles(&r.open), ["b", "a"]);
        assert!(r.fold.is_none());
        assert_eq!(
            list_rows(vec![b.clone()], true, true, false)
                .empty
                .as_deref(),
            Some("All done")
        );
        assert_eq!(
            list_rows(vec![], true, true, false).empty.as_deref(),
            Some("Nothing here yet. Type below to add your first to-do.")
        );
        assert_eq!(
            list_rows(vec![], true, true, true).empty.as_deref(),
            Some("Nothing due. Nice.")
        );
    }

    #[test]
    fn where_a_list_is_kept_and_its_menu() {
        let me = Me::default();
        let mut l = TodoList::new("House");
        assert_eq!(info_line(&l, &me, ""), None);
        l.local = true;
        assert_eq!(
            info_line(&l, &me, "").as_deref(),
            Some("This list is only on this phone: not backed up or synced.")
        );
        l.local = false;
        l.share = "household".into();
        assert_eq!(
            info_line(&l, &me, "Everyone in the household").as_deref(),
            Some("Shared through Plenty Connect: Everyone in the household.")
        );
        l.owner = Some(HOUSEHOLD.into());
        assert!(info_line(&l, &me, "")
            .unwrap()
            .starts_with("The household's list"));
        l.share = "household:view".into();
        assert!(info_line(&l, &me, "").unwrap().starts_with("View only"));
        let menu = list_menu(Some(&l), false, &me);
        assert!(!menu.add_bar && !menu.change_list && !menu.delete && !menu.clear_done);
        assert_eq!(menu.archive.as_deref(), Some("Archive"));
        l.ha_list = Some("todo.x".into());
        assert_eq!(
            info_line(&l, &me, "").as_deref(),
            Some("Kept in step with Home Assistant through Plenty Connect.")
        );
        let mine = TodoList::new("Mine");
        let menu = list_menu(Some(&mine), false, &me);
        assert!(menu.add_bar && menu.change_list && menu.delete && menu.clear_done);
    }

    #[test]
    fn selecting() {
        let me = Me::default();
        let mut a = TodoList::new("A");
        a.pinned = true;
        let mut b = TodoList::new("B");
        b.pinned = true;
        b.archived = true;
        let sel = selection(&[&a, &b], &me);
        assert_eq!(
            (sel.title.as_str(), sel.pin.as_str(), sel.archive.as_str()),
            ("2 selected", "Unpin", "Archive")
        );
        assert!(sel.delete && sel.delete_line.is_none());
        let mut theirs = TodoList::new("T");
        theirs.owner = Some("sarah".into());
        let sel = selection(&[&a, &theirs], &me);
        assert!(!sel.delete);
        assert_eq!(
            sel.delete_line.as_deref(),
            Some("You can only delete lists you made.")
        );
    }

    #[test]
    fn where_new_to_dos_go_and_the_add_bar() {
        let me = Me::default();
        let mut s = Store::empty();
        assert_eq!(list_for_new_todo(&s, &me), "To do");
        let mut shop = TodoList::new("Shop");
        shop.kind = KIND_SHOPPING.into();
        s.add_list(shop);
        assert_eq!(list_for_new_todo(&s, &me), "Shop");
        s.add_list(TodoList::new("House"));
        assert_eq!(list_for_new_todo(&s, &me), "House");
        assert_eq!(lists_for_editor(&s, "Gone", &me), ["Shop", "House"]);
        assert_eq!(add_bar_lines("  ", true), None);
        assert_eq!(
            add_bar_lines("- milk\n[ ] eggs\n\nbread", false).unwrap(),
            ["milk", "eggs", "bread"]
        );
        assert_eq!(add_bar_lines("milk\neggs", true).unwrap(), ["eggs", "milk"]);
    }
}
