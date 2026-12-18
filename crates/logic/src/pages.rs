//! To Do's own Settings pages (handover §7) and what Plenty Core's shared pages need from To Do: the main page's
//! description (Plenty Connect, Other ways to sync, Your data, Backups, Recycle bin; **Your lists**: Lists and look,
//! Home Assistant; Notifications; Permissions; Make it yours with Widgets first; Privacy with Share what's due today).

use plenty_ui::settings::{make, App, Need, NeedGroup, Page, Row, Section, Value};
use todo::sync::SendKind;

use crate::keep::Todo;
use crate::{fill, w};

/// Lists and look.
pub const LISTS: &str = "td_lists";
/// Home Assistant.
pub const HA: &str = "td_ha";

/// What Settings' main page holds (Plenty Core builds it in the fixed order).
pub fn app() -> App {
    App {
        name: w("app_name"),
        description: w("ta_settings_line"),
        connect: true,
        other_sync: true,
        backups: true,
        bin: true,
        own: vec![make::section(
            Some(&w("app_home_name")),
            vec![
                make::opens(&w("ts_lists"), "checklist", LISTS),
                make::opens(&w("ts_ha"), "home", HA),
            ],
        )],
        notifications: true,
        permissions: true,
        advanced: false,
        help_page: Some("https://github.com/plentysoftware/plenty-to-do#help".into()),
        version: crate::VERSION.into(),
        home_assistant: true,
        widgets: vec![
            make::action(
                &w("ta_widget_today"),
                Some(&w("ta_widget_how")),
                "td_widget_today",
                None,
                false,
            ),
            make::action(
                &w("ta_widget_list"),
                Some(&w("ta_widget_how")),
                "td_widget_list",
                None,
                false,
            ),
            make::note(&w("td_shortcuts_line")),
        ],
        bottom_bar: true,
        export: Default::default(),
    }
}

/// The crates About thanks.
pub fn credits() -> Vec<String> {
    [
        "Slint",
        "jiff",
        "serde_json",
        "rusqlite",
        "zip",
        "zxing-android-embedded",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect()
}

/// What the phone allows, for Notifications and Permissions.
#[derive(Debug, Clone, Copy, Default)]
pub struct Allowed {
    /// Notifications.
    pub notifications: bool,
    /// Alarms and reminders.
    pub exact: bool,
    /// The camera.
    pub camera: bool,
    /// Joined to Plenty Connect.
    pub joined: bool,
    /// 24-hour times.
    pub h24: bool,
}

fn b(on: bool) -> Value {
    Value::Bool(on)
}

/// One of To Do's own pages, or one of the shared pages To Do fills (Notifications, Permissions).
pub fn page(t: &Todo, id: &str, a: Allowed) -> Option<Page> {
    let s = &t.settings;
    match id {
        LISTS => {
            let look = s.text("look");
            let sort = s.text("list_sort");
            Some(make::page(
                LISTS,
                &w("ts_lists"),
                &w("ts_lists_desc"),
                vec![
                    make::section(
                        None,
                        vec![
                            make::choice(
                                &w("td_look"),
                                Some(&w("td_look_info_plain")),
                                "look",
                                vec![
                                    (Value::Text("sticky".into()), w("td_look_sticky_name")),
                                    (Value::Text("planner".into()), w("td_look_planner")),
                                ],
                                Value::Text(look),
                            ),
                            make::choice(
                                &w("td_sort"),
                                Some(&w("td_sort_info")),
                                "list_sort",
                                ["custom", "az", "za", "due"]
                                    .iter()
                                    .map(|k| {
                                        (
                                            Value::Text((*k).into()),
                                            todo::views::ListSort::parse(k).words(),
                                        )
                                    })
                                    .collect(),
                                Value::Text(sort),
                            ),
                            make::choice(
                                &w("td_view"),
                                None,
                                "grid",
                                vec![(b(true), w("td_view_grid")), (b(false), w("td_view_list"))],
                                b(s.bool("grid")),
                            ),
                        ],
                    ),
                    make::section(
                        Some(&w("ts_inside_list")),
                        vec![
                            make::choice(
                                &w("td_new_items"),
                                None,
                                "new_at_top",
                                vec![
                                    (b(true), w("td_new_items_top")),
                                    (b(false), w("td_new_items_bottom")),
                                ],
                                b(s.bool("new_at_top")),
                            ),
                            make::toggle(
                                &w("td_ticked_bottom"),
                                Some(&w("td_ticked_bottom_info")),
                                "ticked_to_bottom",
                                s.bool("ticked_to_bottom"),
                                None,
                            ),
                        ],
                    ),
                    make::section(
                        Some(&w("td_shopping")),
                        vec![make::toggle(
                            &w("td_shopping_tab"),
                            Some(&w("td_shopping_tab_info")),
                            "shopping_tab",
                            s.bool("shopping_tab"),
                            None,
                        )
                        .lined(&w("ts_shopping_tab_line"))],
                    ),
                ],
            ))
        }
        HA => {
            let status = todo::sync::ha_status(a.joined, &t.own.hello);
            let mut sections = vec![make::section(
                None,
                vec![make::action(
                    &w("ts_ha_status"),
                    None,
                    "td_ha_status",
                    Some(&status),
                    false,
                )],
            )];
            if a.joined && t.own.hello.ha_connected {
                let rows: Vec<Row> = todo::sync::ha_rows(&t.own.hello, &t.store)
                    .into_iter()
                    .map(|(name, here)| Row::Action {
                        title: name,
                        info: None,
                        id: "td_ha_list",
                        value: Some(here),
                        danger: false,
                        icon: None,
                    })
                    .collect();
                if !rows.is_empty() {
                    sections.push(make::section(Some(&w("ts_ha_lists")), rows));
                }
            }
            sections.push(make::section(None, vec![make::note(&w("ta_ha_note"))]));
            Some(make::page(HA, &w("ts_ha"), &w("ts_ha_desc"), sections))
        }
        plenty_ui::settings::ids::NOTIFICATIONS => {
            let at =
                todo::due::minutes_words(s.day_reminder_at(), todo::due::TimeStyle { h24: a.h24 });
            Some(plenty_ui::settings::notifications(
                vec![
                    make::section(
                        Some(&w("ts_reminders")),
                        vec![
                            make::toggle(
                                &w("ts_remind"),
                                Some(&w("ts_remind_info")),
                                "reminders",
                                s.bool("reminders"),
                                None,
                            ),
                            make::action(
                                &w("td_day_reminder"),
                                Some(&w("td_day_reminder_info")),
                                "td_day_reminder",
                                Some(&at),
                                false,
                            ),
                            make::note(&w("ts_reminders_note")),
                        ],
                    ),
                    make::section(
                        Some(&w("ts_list_changes")),
                        vec![
                            make::toggle(
                                &w("td_notify_changes"),
                                Some(&w("td_notify_changes_info")),
                                "notify_changes",
                                s.bool("notify_changes"),
                                None,
                            ),
                            make::toggle(
                                &w("td_notify_new"),
                                Some(&w("td_notify_new_info")),
                                "notify_new_lists",
                                s.bool("notify_new_lists"),
                                None,
                            ),
                        ],
                    ),
                ],
                true,
            ))
            .map(|mut p| {
                p.description = w("ts_notifications_desc");
                p
            })
        }
        plenty_ui::settings::ids::PERMISSIONS => Some(plenty_ui::settings::permissions_grouped(
            &[
                NeedGroup {
                    label: w("ta_perm_label"),
                    needs: vec![
                        Need {
                            id: "notifications",
                            title: w("ta_notifications"),
                            why: w("ts_perm_notifications_why"),
                            allowed: a.notifications,
                        },
                        Need {
                            id: "exact_alarms",
                            title: w("ta_exact"),
                            why: w("ts_exact_info"),
                            allowed: a.exact,
                        },
                    ],
                },
                NeedGroup {
                    label: w("ta_perm_label_more"),
                    needs: vec![Need {
                        id: "camera",
                        title: w("ta_camera"),
                        why: w("ts_perm_camera_why"),
                        allowed: a.camera,
                    }],
                },
            ],
            None,
        )),
        _ => None,
    }
}

/// Privacy and security: Plenty Core's page, then **Other Plenty apps** (Share what's due today) and **What leaves
/// this phone**.
pub fn privacy(t: &Todo, lock_on: bool, lock_after: i64) -> Page {
    let mut p = plenty_ui::settings::privacy(lock_on, lock_after, t.shared.hide_screens, &[]);
    p.sections.push(Section {
        label: Some(w("ts_other_apps")),
        rows: vec![make::toggle(
            &w("ts_share_today"),
            Some(&w("ts_share_today_info")),
            "share_today",
            t.settings.bool("share_today"),
            None,
        )],
    });
    p.sections.push(Section {
        label: Some(w("ts_privacy_leaves")),
        rows: vec![make::note(&w("ts_privacy_leaves_note"))],
    });
    p
}

/// What this app sends, for Plenty Connect's page: (kind, words, on).
pub fn kinds(t: &Todo) -> Vec<(String, String, bool)> {
    SendKind::ALL
        .iter()
        .map(|k| (k.key().to_string(), k.words(), t.own.sends.is_on(*k)))
        .collect()
}

/// What never leaves this phone, for the Stays on this phone note.
pub fn stays_here() -> Vec<String> {
    todo::settings::stays_on_phone_parts()
}

/// Sets one of To Do's own settings from a page. True when it was one of To Do's.
pub fn set(t: &mut Todo, key: &str, v: &Value) -> bool {
    let json = match v {
        Value::Bool(b) => serde_json::Value::Bool(*b),
        Value::Int(i) => serde_json::json!(i),
        Value::Text(s) => serde_json::Value::String(s.clone()),
    };
    if todo::settings::find(key).is_none() {
        return false;
    }
    if key == "look" {
        crate::act::pick_look(
            t,
            todo::settings::Look::parse(json.as_str().unwrap_or_default()),
        );
    } else {
        let _ = t.settings.set(key, &json);
    }
    t.save_app();
    true
}

/// The Home Assistant row's dialog when it isn't linked on the server: how to link it.
pub fn ha_how() -> (String, String) {
    (w("ta_ha_link_title"), w("ts_ha_note"))
}

/// "New list: Garden" for a list someone added.
pub fn new_list_words(name: &str) -> String {
    fill("ta_new_list_named", &[name])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(p: &Page) -> Vec<String> {
        p.sections
            .iter()
            .flat_map(|s| &s.rows)
            .map(|r| r.title().to_string())
            .collect()
    }

    #[test]
    fn the_main_page_has_your_lists() {
        let a = app();
        let main = plenty_ui::settings::main(&a);
        let titles = rows(&main);
        assert!(titles.iter().any(|t| t == "Lists and look"));
        assert!(titles.iter().any(|t| t == "Home Assistant"));
        assert!(titles.iter().any(|t| t == "Plenty Connect"));
    }

    #[test]
    fn own_pages_and_their_settings() {
        let mut t = Todo::default();
        let p = page(&t, LISTS, Allowed::default()).unwrap();
        assert_eq!(p.title, "Lists and look");
        assert!(rows(&p)
            .iter()
            .any(|r| r == "Move ticked to-dos to the bottom"));
        assert!(set(&mut t, "look", &Value::Text("planner".into())));
        assert_eq!(t.settings.text("look"), "planner");
        assert_eq!(t.shared.choices.accent, Some(0xC9B8FF));
        assert!(!set(&mut t, "plenty_bold", &Value::Bool(true)));
        let n = page(
            &t,
            plenty_ui::settings::ids::NOTIFICATIONS,
            Allowed::default(),
        )
        .unwrap();
        assert!(rows(&n).iter().any(|r| r == "Reminder time for a day"));
        let ha = page(&t, HA, Allowed::default()).unwrap();
        assert!(ha.sections[0].rows[0]
            .shown()
            .is_some_and(|v| v == "Needs Plenty Connect"));
        let perm = page(
            &t,
            plenty_ui::settings::ids::PERMISSIONS,
            Allowed::default(),
        )
        .unwrap();
        assert!(rows(&perm).iter().any(|r| r == "Camera"));
        let pr = privacy(&t, false, 0);
        assert!(rows(&pr).iter().any(|r| r == "Share what's due today"));
        assert_eq!(kinds(&t).len(), 3);
    }
}
