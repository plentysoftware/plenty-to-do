//! Plenty To Do's engine: the rules and data, with no screens and no phone calls. It keeps 0.20.4's facts exactly
//! (the record shapes, the setting keys and defaults, the repeat rules, the due-date and reminder maths, sorting
//! and grouping, the smart lists, the shopping list, the file formats, the share payloads, the Home Assistant
//! mapping and the words), and works out days and times with `jiff` and its bundled time zone database.
//!
//! ```
//! use todo::store::Store;
//!
//! let tz = jiff::tz::TimeZone::get("Australia/Brisbane").unwrap_or(jiff::tz::TimeZone::UTC);
//! let mut s = Store::fresh();
//! let bins = s.add_item("To do", "Bins", true, 0);
//! assert_eq!(s.items(Some("To do")).len(), 1);
//! assert!(!s.update(bins, 0, &tz));
//! ```

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod access;
pub mod bin;
pub mod data;
pub mod due;
pub mod form;
pub mod ics;
pub mod ids;
pub mod json;
pub mod look;
pub mod markdown;
pub mod notify;
pub mod phone;
pub mod record;
pub mod remind;
pub mod repeat;
pub mod settings;
pub mod shopping;
pub mod store;
pub mod sync;
pub mod text;
pub mod today;
pub mod views;
pub mod widget;
pub mod words;
