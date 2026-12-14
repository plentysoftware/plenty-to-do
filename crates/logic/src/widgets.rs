//! The home-screen widgets (new in 0.21.0, handover §6.1), drawn by plenty-shell from To Do's layouts with what
//! these say; the tile's and shortcuts' places.
//!
//! - **Today** (`TodayWidget`, layout `td_widget_today`): the header in the app colour, "Today" ·
//!   "Monday 14 December · 3 to do", a + (New to-do); overdue and today's open to-dos with their circles (tap to
//!   tick), then today's ticked ones crossed out. Tap a title: Change to-do. Empty: "Nothing due today."
//! - **A list** (`ListWidget`, layout `td_widget_list`): picked when it's added (shopping lists too), its name and
//!   "9 to do", its open to-dos with boxes to tick; tap the name: the list. In the Sticky notes look, the note's
//!   colour.
//!
//! Widget style (Make it yours): Match the app, Light, Dark. View-only lists show but can't be ticked.

use plenty_shell::widget::{WidgetRow, WidgetView};
use todo::due::{due_at, is_late, time_of, TimeStyle};
use todo::settings::Look;

use crate::keep::Todo;
use crate::phone::{tz, Phone};
use crate::w;

/// The Today widget's provider (a one-line stub of plenty-shell's `PlentyWidget`).
pub const TODAY: &str = "org.plentysoftware.todo.TodayWidget";
/// The list widget's provider.
pub const LIST: &str = "org.plentysoftware.todo.ListWidget";

/// The places the app opens at: New to-do (the tile, the + and the shortcut).
pub const NEW_TODO: &str = "new_todo";
/// The Shopping tab (the shortcut).
pub const SHOPPING: &str = "shopping";

/// The colours a widget is drawn in: (background, header, ink, quiet ink, accent, on accent).
struct Colours {
    back: u32,
    head: u32,
    head_ink: u32,
    ink: u32,
    quiet: u32,
    accent: u32,
    on_accent: u32,
}

fn argb(c: u32) -> u32 {
    0xFF00_0000 | (c & 0xFF_FFFF)
}

fn colours(t: &Todo) -> Colours {
    let accent = t.shared.choices.accent.unwrap_or(crate::ACCENT);
    let bar = t.shared.choices.bar.unwrap_or(crate::BAR);
    match t.shared.choices.widget_style {
        1 => Colours {
            back: argb(0xFFFFFF),
            head: argb(0xFFFFFF),
            head_ink: argb(0x1C1B1F),
            ink: argb(0x1C1B1F),
            quiet: argb(0x5F5B66),
            accent: argb(accent),
            on_accent: argb(0x1C1B1F),
        },
        2 => Colours {
            back: argb(0x1E1E1E),
            head: argb(0x1E1E1E),
            head_ink: argb(0xFFFFFF),
            ink: argb(0xFFFFFF),
            quiet: argb(0xB8B8B8),
            accent: argb(accent),
            on_accent: argb(0x1C1B1F),
        },
        _ => Colours {
            back: argb(0x141414),
            head: argb(bar),
            head_ink: argb(0xFFFFFF),
            ink: argb(0xFFFFFF),
            quiet: argb(0xB8B8B8),
            accent: argb(accent),
            on_accent: argb(0x1C1B1F),
        },
    }
}

fn tick_row(
    item: &todo::record::TodoItem,
    can: bool,
    line: &str,
    c: &Colours,
    round: bool,
) -> WidgetRow {
    let picture = match (item.done, round) {
        (true, true) => "td_tick_done",
        (false, true) => "td_tick_open",
        (true, false) => "td_box_done",
        (false, false) => "td_box_open",
    };
    let mut r = WidgetRow::new()
        .text("row_title", &item.title)
        .text_colour("row_title", c.ink)
        .crossed_out("row_title", item.done)
        .text("row_line", line)
        .text_colour("row_line", c.quiet)
        .shown("row_line", !line.is_empty())
        .image("row_tick", picture)
        .tint("row_tick", if item.done { c.accent } else { c.quiet })
        .spoken("row_tick", &todo::views::tick_words(item))
        .open("row_title", &format!("todo:{}", item.id));
    if can {
        r = r.tap("row_tick", &format!("tick:{}", item.id));
    }
    r
}

/// The Today widget.
pub fn today(t: &Todo, now_ms: i64, zone: &jiff::tz::TimeZone, h24: bool) -> WidgetView {
    let c = colours(t);
    let wg = todo::widget::today(&t.store, &crate::act::me(t), now_ms, zone);
    let rows = wg
        .rows
        .iter()
        .map(|r| {
            let i = &r.item;
            let line = if i.done {
                String::new()
            } else if is_late(i, now_ms, zone) {
                format!("{} · {}", w("td_overdue"), i.list)
            } else if i.due.is_some() && i.due_date.is_none() {
                let at = due_at(i, zone).unwrap_or(now_ms);
                format!("{} · {}", time_of(at, zone, TimeStyle { h24 }), i.list)
            } else {
                i.list.clone()
            };
            tick_row(i, r.can_tick, &line, &c, true)
        })
        .collect();
    WidgetView::new("td_widget_today")
        .background("w_root", c.back)
        .background("w_head", c.head)
        .text("w_title", &wg.title)
        .text_colour("w_title", c.head_ink)
        .text("w_line", &wg.line)
        .text_colour("w_line", c.head_ink)
        .open("w_head", "today")
        .background("w_add", c.accent)
        .tint("w_add", c.on_accent)
        .spoken("w_add", &w("td_new_todo"))
        .open("w_add", NEW_TODO)
        .text("w_empty", &wg.empty.unwrap_or_default())
        .text_colour("w_empty", c.quiet)
        .empty("w_list", "w_empty")
        .rows("w_list", "td_widget_row", rows)
}

/// A list widget for `list` (the list's key or name); one whose list is gone, or not picked yet, says so.
pub fn list(t: &Todo, list: Option<&str>) -> WidgetView {
    let mut c = colours(t);
    let name = list.and_then(|k| {
        t.store
            .list_by_key(k)
            .map(|l| l.name.clone())
            .or_else(|| t.store.list(k).map(|l| l.name))
    });
    let Some(wg) = name
        .as_deref()
        .and_then(|n| todo::widget::list(&t.store, n, &crate::act::me(t)))
    else {
        return WidgetView::new("td_widget_list")
            .background("w_root", c.back)
            .text("w_name", &w("td_list_gone"))
            .text_colour("w_name", c.ink)
            .text("w_count", "")
            .open("w_name", "")
            .text("w_empty", "")
            .empty("w_list", "w_empty")
            .rows("w_list", "td_widget_row", Vec::new());
    };
    let sticky = t.settings.look() == Look::Sticky;
    let l = t.store.list(&wg.title);
    if sticky && t.shared.choices.widget_style == 0 {
        if let Some(l) = &l {
            c.back = argb(todo::look::note_colour(l));
            c.ink = argb(0x2A2A2A);
            c.quiet = argb(0x55524A);
            c.accent = argb(0x2A2A2A);
        }
    }
    let rows = wg
        .rows
        .iter()
        .map(|r| tick_row(&r.item, r.can_tick, "", &c, !sticky))
        .collect();
    WidgetView::new("td_widget_list")
        .background("w_root", c.back)
        .text("w_name", &wg.title)
        .text_colour("w_name", c.ink)
        .text("w_count", &wg.line)
        .text_colour("w_count", c.quiet)
        .open("w_name", &format!("list:{}", wg.title))
        .text("w_empty", &wg.empty.unwrap_or_default())
        .text_colour("w_empty", c.quiet)
        .empty("w_list", "w_empty")
        .rows("w_list", "td_widget_row", rows)
}

/// A widget's view after a tap (`tick:<id>` ticks or unticks it, then every widget is drawn again).
pub fn view(
    phone: &dyn Phone,
    t: &mut Todo,
    provider: &str,
    widget: i32,
    tap: Option<&str>,
    h24: bool,
) -> WidgetView {
    if let Some(id) = tap.and_then(|k| k.strip_prefix("tick:")) {
        if let Some(done) = t.store.item(id).map(|i| !i.done) {
            let _ = crate::act::tick(phone, t, id, done);
        }
    }
    if provider == LIST {
        let key = t.own.widgets.get(&widget).cloned();
        list(t, key.as_deref())
    } else {
        today(t, phone.now(), &tz(phone), h24)
    }
}

/// A list widget set up (Add a list widget, or the widget's own setup): it shows this list (kept by its key).
pub fn set_list(t: &mut Todo, widget: i32, list: &str) {
    let key = t
        .store
        .list(list)
        .map(|l| l.key.clone())
        .filter(|k| !k.is_empty())
        .unwrap_or_else(|| list.to_string());
    t.own.widgets.insert(widget, key);
    t.save_app();
}

/// The icon's shortcuts, with 0.20.4's ids: New to-do and Shopping.
pub fn shortcuts(phone: &dyn Phone) {
    phone.set_shortcuts(&[
        (
            todo::shopping::SHORTCUT_NEW_TODO.into(),
            w("td_new_todo"),
            "td_ic_add".into(),
            NEW_TODO.into(),
        ),
        (
            todo::shopping::SHORTCUT_SHOPPING.into(),
            w("td_shopping"),
            "td_ic_cart".into(),
            SHOPPING.into(),
        ),
    ]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{Fake, MONDAY_8AM};

    #[test]
    fn today_ticks_from_the_widget() {
        let p = Fake::new();
        let mut t = Todo::default();
        let mut a = t.store.add_item("To do", "Bins", true, MONDAY_8AM);
        a.due = Some(MONDAY_8AM + 3_600_000);
        t.store.update(a.clone(), MONDAY_8AM, &tz(&p));
        let v = view(&p, &mut t, TODAY, 1, None, false).encode();
        assert!(v.iter().any(|l| l.contains("Bins")));
        assert!(v.iter().any(|l| l.contains(&format!("tick:{}", a.id))));
        view(&p, &mut t, TODAY, 1, Some(&format!("tick:{}", a.id)), false);
        assert!(t.store.raw_item(&a.id).is_some_and(|i| i.done));
    }

    #[test]
    fn a_list_widget_follows_its_list() {
        let p = Fake::new();
        let mut t = Todo::default();
        t.store.add_item("To do", "Milk", true, MONDAY_8AM);
        set_list(&mut t, 4, "To do");
        let v = view(&p, &mut t, LIST, 4, None, false).encode();
        assert!(v.iter().any(|l| l.contains("Milk")));
        assert!(v.iter().any(|l| l.contains("1 to do")));
        let gone = view(&p, &mut t, LIST, 5, None, false).encode();
        assert!(gone
            .iter()
            .any(|l| l.contains("That list isn't here any more")));
    }
}
