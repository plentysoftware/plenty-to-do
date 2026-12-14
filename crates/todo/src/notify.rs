//! Notifications when someone else changes your lists (0.20.4's `TodoNotify`): one quiet notification per list,
//! updated without buzzing again, cleared when the app opens, and one for each new list; only while the app is
//! closed, never for the first sync after joining. Reminders are in [`crate::remind`].

use std::collections::HashSet;

use crate::json::java_hash;
use crate::settings::Settings;
use crate::words::{fill, w};

/// The channel for list changes (quiet).
pub const CHANNEL: &str = "changes";

/// One notification to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// Its id (0.20.4's: the Java hash code of "list" and the list's name), so a second change updates it.
    pub id: i32,
    /// The list it opens.
    pub list: String,
    /// "House was changed", "New list: Garden".
    pub title: String,
    /// "Tap to open it".
    pub text: String,
}

fn note(list: &str, title: String) -> Note {
    Note {
        id: java_hash(&format!("list{list}")),
        list: list.to_string(),
        title,
        text: w("td_tap_to_open"),
    }
}

/// The notifications after a sync. `first_sync`: the first after joining (it brings everything: none then);
/// `app_open`: the app is on screen (none then either).
pub fn after_sync(
    changed: &HashSet<String>,
    added: &HashSet<String>,
    settings: &Settings,
    first_sync: bool,
    app_open: bool,
) -> Vec<Note> {
    if first_sync || app_open {
        return Vec::new();
    }
    let mut out = Vec::new();
    if settings.bool("notify_changes") {
        let mut c: Vec<&String> = changed.iter().collect();
        c.sort();
        out.extend(
            c.into_iter()
                .map(|l| note(l, fill("td_list_changed", &[l]))),
        );
    }
    if settings.bool("notify_new_lists") {
        let mut a: Vec<&String> = added.iter().collect();
        a.sort();
        out.extend(a.into_iter().map(|l| note(l, fill("td_list_added", &[l]))));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn quiet_notes_for_changed_and_new_lists() {
        let changed: HashSet<String> = ["House".to_string()].into();
        let added: HashSet<String> = ["Garden".to_string()].into();
        let mut s = Settings::new();
        let n = after_sync(&changed, &added, &s, false, false);
        assert_eq!(n.len(), 2);
        assert_eq!(
            (n[0].id, n[0].title.as_str(), n[0].text.as_str()),
            (-1_245_456_094, "House was changed", "Tap to open it")
        );
        assert_eq!(n[1].title, "New list: Garden");
        assert!(after_sync(&changed, &added, &s, true, false).is_empty());
        assert!(after_sync(&changed, &added, &s, false, true).is_empty());
        s.set("notify_changes", &json!(false)).unwrap();
        assert_eq!(after_sync(&changed, &added, &s, false, false).len(), 1);
        s.set("notify_new_lists", &json!(false)).unwrap();
        assert!(after_sync(&changed, &added, &s, false, false).is_empty());
    }
}
