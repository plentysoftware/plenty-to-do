//! The shopping list's rules, in one place (0.20.4's, with the handover's §8): a list with `kind: "shopping"`
//! (sent as `shopping: true`) shows only in Shopping, as cards, never in Lists or Today (nor Plenty Clock's read-out);
//! the Shopping tab shows once there's a shopping list (or when the setting is on); Home Assistant's shopping list
//! comes in as one; ticked items slide to the bottom (the "Move ticked to-dos to the bottom" setting, on). Also the
//! bottom bar's tabs and the icon's shortcuts, which follow these rules.

use crate::record::TodoList;
use crate::settings::Settings;
use crate::store::Store;
use crate::words::w;

/// The bottom bar's tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    /// Today.
    Today,
    /// Lists.
    Lists,
    /// Shopping.
    Shopping,
}

impl Tab {
    /// Its key (the `tab` setting, this phone's own).
    pub fn key(self) -> &'static str {
        match self {
            Tab::Today => "today",
            Tab::Lists => "lists",
            Tab::Shopping => "shopping",
        }
    }

    /// From its key.
    pub fn parse(key: &str) -> Option<Tab> {
        [Tab::Today, Tab::Lists, Tab::Shopping]
            .into_iter()
            .find(|t| t.key() == key)
    }

    /// Its name under the icon.
    pub fn words(self) -> String {
        w(match self {
            Tab::Today => "td_today",
            Tab::Lists => "td_lists",
            Tab::Shopping => "td_shopping",
        })
    }
}

/// Whether the Shopping tab shows: "Always show the Shopping tab", or any shopping list (archived ones too).
pub fn show_tab(store: &Store, settings: &Settings) -> bool {
    settings.bool("shopping_tab") || store.lists().iter().any(TodoList::is_shopping)
}

/// The tabs along the bottom, in order.
pub fn tabs(store: &Store, settings: &Settings) -> Vec<Tab> {
    let mut t = vec![Tab::Today, Tab::Lists];
    if show_tab(store, settings) {
        t.push(Tab::Shopping);
    }
    t
}

/// The tab to open on: the one asked for, or the one left on, or Today; Shopping falls back to Lists when it
/// isn't there.
pub fn open_tab(asked: Option<&str>, store: &Store, settings: &Settings) -> Tab {
    let saved = settings.text("tab");
    let t = asked
        .and_then(Tab::parse)
        .or_else(|| Tab::parse(&saved))
        .unwrap_or(Tab::Today);
    if t == Tab::Shopping && !show_tab(store, settings) {
        Tab::Lists
    } else {
        t
    }
}

/// The hint in a to-do's title box: "What do you need?" on a shopping list, else "What needs doing".
pub fn title_hint(list: Option<&TodoList>) -> String {
    w(if list.is_some_and(TodoList::is_shopping) {
        "td_title_shopping"
    } else {
        "td_title"
    })
}

/// The icon's shortcut ids (kept so pinned shortcuts keep working).
pub const SHORTCUT_NEW_TODO: &str = "new_todo";
/// The Shopping shortcut's id.
pub const SHORTCUT_SHOPPING: &str = "shopping";

/// Where the Shopping shortcut goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShoppingShortcut {
    /// The Shopping tab.
    Tab,
    /// New shopping list (there's none yet).
    NewList,
}

/// The Shopping shortcut: the Shopping tab, or a new shopping list if there's none.
pub fn shopping_shortcut(store: &Store) -> ShoppingShortcut {
    if store.lists().iter().any(TodoList::is_shopping) {
        ShoppingShortcut::Tab
    } else {
        ShoppingShortcut::NewList
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::KIND_SHOPPING;
    use serde_json::json;

    #[test]
    fn the_shopping_tab_comes_and_goes() {
        let mut s = Store::fresh();
        let mut set = Settings::new();
        assert_eq!(tabs(&s, &set), [Tab::Today, Tab::Lists]);
        assert_eq!(shopping_shortcut(&s), ShoppingShortcut::NewList);
        set.set("shopping_tab", &json!(true)).unwrap();
        assert_eq!(tabs(&s, &set).len(), 3);
        set.reset("shopping_tab");
        let mut l = TodoList::new("Groceries");
        l.kind = KIND_SHOPPING.into();
        l.archived = true;
        s.add_list(l.clone());
        assert_eq!(tabs(&s, &set), [Tab::Today, Tab::Lists, Tab::Shopping]);
        assert_eq!(shopping_shortcut(&s), ShoppingShortcut::Tab);
        assert_eq!(title_hint(Some(&l)), "What do you need?");
        assert_eq!(title_hint(None), "What needs doing");
        assert_eq!(Tab::Shopping.words(), "Shopping");
    }

    #[test]
    fn which_tab_opens() {
        let s = Store::fresh();
        let mut set = Settings::new();
        assert_eq!(open_tab(None, &s, &set), Tab::Today);
        set.set("tab", &json!("lists")).unwrap();
        assert_eq!(open_tab(None, &s, &set), Tab::Lists);
        assert_eq!(open_tab(Some("today"), &s, &set), Tab::Today);
        // Shopping isn't there yet
        assert_eq!(open_tab(Some("shopping"), &s, &set), Tab::Lists);
        assert_eq!(open_tab(Some("nonsense"), &s, &set), Tab::Lists);
    }
}
