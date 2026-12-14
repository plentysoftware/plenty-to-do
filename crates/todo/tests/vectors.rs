//! Test vectors: Plenty To Do 0.20.4's own export files (the shape its `exportJson` writes with kotlinx: no
//! spaces, every field in order, nulls written, decimals as Java writes them, "/" and non-ASCII as they are), read
//! here and written back byte for byte, so files go both ways between the old app and the new.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use todo::data::{export, import, Format};
use todo::record::{TodoList, DEFAULT_LIST};
use todo::store::Store;

const NOW: i64 = 1_797_206_400_000;
const FILE_0_20_4: &str = include_str!("vectors/plenty-to-do-2026-12-14-0930.json");
const FILE_OLD: &str = include_str!("vectors/plenty-to-do-2025-06-01-0700-old.json");

fn tz() -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::get("Australia/Brisbane").unwrap()
}

#[test]
fn a_0_20_4_file_is_read_whole_and_written_back_byte_for_byte() {
    let s = Store::read(FILE_0_20_4, NOW).unwrap();
    assert_eq!(s.lists.len(), 8);
    assert_eq!(s.items.len(), 10);
    assert_eq!((s.since, s.left_at), (1_797_199_999_000, 0));
    let groceries = s.list("Groceries · Household").unwrap();
    assert!(groceries.is_shopping() && groceries.is_household());
    assert_eq!(groceries.plain_name(), "Groceries");
    let ha = s.list("Shopping list").unwrap();
    assert_eq!(ha.ha_list.as_deref(), Some("todo.shopping_list"));
    assert!(s.list("Sarah's jobs").unwrap().is_theirs());
    assert!(s.list("Secret").unwrap().local);
    assert_eq!(
        s.list("Old work").unwrap().was.as_deref(),
        Some("list_wwwwwwwwwwwwwwwwwwww")
    );
    assert!(s.lists[7].deleted);
    let rent = s.item("t_0123456789abcdef0123").unwrap();
    assert_eq!(
        (rent.order, rent.remind_before, rent.repeat.as_deref()),
        (-2.0, 60, Some("monthly"))
    );
    let vet = s.item("t_1111111111111111111a").unwrap();
    assert_eq!(
        vet.notes.as_deref(),
        Some("Ask about\nthe cat's teeth / food")
    );
    assert_eq!(vet.title, "Ring the vet \"Dr Lee\"");
    assert_eq!(s.item("ha.0f9e8d7c").unwrap().order, 1e7);
    assert!(s.item("t_8888888888888888888b").is_none());
    assert!(s.raw_item("t_8888888888888888888b").unwrap().deleted);
    // written back: the same bytes
    assert_eq!(s.export_text(), FILE_0_20_4);
    assert_eq!(s.store_text(), FILE_0_20_4);
    let e = export(
        &s,
        Format::Plenty,
        jiff::civil::date(2026, 12, 14).at(9, 30, 0, 0),
    );
    assert_eq!(e.file_name, "plenty-to-do-2026-12-14-0930.json");
    assert_eq!(e.text, FILE_0_20_4);
}

#[test]
fn brought_into_a_new_phone_as_0_20_4_would() {
    let mut s = Store::fresh();
    let words = import(&mut s, FILE_0_20_4.as_bytes(), NOW, &tz()).unwrap();
    // the deleted one stays out; everything else comes in
    assert_eq!(words, "Added 9 to-dos");
    let house = s.list("House").unwrap();
    assert!(house.pinned);
    assert_eq!(
        (house.was.as_deref(), house.server_id.clone()),
        (Some("list_aaaabbbbccccddddeeee"), None)
    );
    // a household list comes in under its own name (no clash here), as yours; another's list as private
    let g = s.list("Groceries").unwrap();
    assert_eq!((g.owner.clone(), g.name_suffix.as_str()), (None, ""));
    assert_eq!(s.list("Sarah's jobs").unwrap().share, "private");
    assert!(s.list("Secret").unwrap().was.is_none());
    // the to-dos follow their lists by name (a list that lost its suffix takes its to-dos along), waiting to be sent
    assert_eq!(s.items(Some("Groceries")).len(), 1);
    assert!(s.list("Groceries · Household").is_none());
    assert!(s
        .items(None)
        .iter()
        .all(|i| i.dirty && i.rev == 0 && i.list_id.is_none()));
    assert_eq!((s.since, s.left_at), (0, NOW));
    assert_eq!(
        s.lists().iter().filter(|l| l.name == DEFAULT_LIST).count(),
        1
    );
    // twice: nothing more
    let again = import(&mut s, FILE_0_20_4.as_bytes(), NOW, &tz()).unwrap();
    assert_eq!(again, "Added 0 to-dos");
}

#[test]
fn an_older_file_reads_with_the_defaults() {
    let s = Store::read(FILE_OLD, NOW).unwrap();
    assert_eq!(s.lists.len(), 2);
    let shop = &s.lists[1];
    assert_eq!(
        (shop.kind.as_str(), shop.pinned, shop.local),
        ("todo", false, false)
    );
    assert!(shop.key.starts_with("l_"));
    let bread = s.raw_item("t_old0000000000000002").unwrap();
    assert_eq!(
        (bread.remind_before, bread.repeat.clone(), bread.due),
        (0, None, None)
    );
    assert!(bread.dirty);
    // written the new way, every field 0.20.4 reads is there, in its order
    let text = s.export_text();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    let keys: Vec<&str> = v["lists"][0]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        [
            "name",
            "color",
            "share",
            "haList",
            "order",
            "kind",
            "pinned",
            "archived",
            "serverId",
            "owner",
            "local",
            "nameSuffix",
            "rev",
            "dirty",
            "deleted",
            "was",
            "key"
        ]
    );
    let keys: Vec<&str> = v["items"][1]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        [
            "id",
            "list",
            "title",
            "done",
            "due",
            "dueDate",
            "notes",
            "order",
            "remind",
            "remindBefore",
            "repeat",
            "by",
            "updated",
            "rev",
            "dirty",
            "deleted",
            "share",
            "ha",
            "haList",
            "listId"
        ]
    );
    assert_eq!(v["leftAt"], 0);
    // and reads back the same
    assert_eq!(Store::read(&text, NOW).unwrap(), s);
}

#[test]
fn ics_and_markdown_round_trips() {
    let tz = tz();
    let s = Store::read(FILE_0_20_4, NOW).unwrap();
    let ics = export(
        &s,
        Format::Ics,
        jiff::civil::date(2026, 12, 14).at(9, 30, 0, 0),
    );
    assert_eq!(ics.file_name, "plenty-to-do-2026-12-14-0930.ics");
    let mut fresh = Store::empty();
    let words = import(&mut fresh, ics.text.as_bytes(), NOW, &tz).unwrap();
    assert!(words.starts_with("Added 9 to-dos"), "{words}");
    let vet = fresh.item("t_1111111111111111111a").unwrap();
    assert_eq!(vet.due_date.as_deref(), Some("2026-12-14"));
    assert_eq!(
        vet.notes.as_deref(),
        Some("Ask about\nthe cat's teeth / food")
    );
    let rent = fresh.item("t_0123456789abcdef0123").unwrap();
    assert_eq!(
        (rent.due, rent.repeat.as_deref()),
        (Some(1_797_238_800_000), Some("monthly"))
    );
    assert!(fresh.item("t_3333333333333333333c").unwrap().done);
    // household names go out plain
    assert!(fresh.list("Groceries").is_some());
    let md = export(
        &s,
        Format::Markdown,
        jiff::civil::date(2026, 12, 14).at(9, 30, 0, 0),
    );
    let mut fresh = Store::empty();
    fresh.add_list(TodoList::new("house"));
    let words = import(&mut fresh, md.text.as_bytes(), NOW, &tz).unwrap();
    assert_eq!(words, "Added 9 to-dos");
    let titles: Vec<String> = fresh
        .items(Some("house"))
        .into_iter()
        .map(|i| i.title)
        .collect();
    assert_eq!(titles, ["Bins", "Water the garden 🌱"]);
}

#[test]
fn outside_input_never_crashes() {
    let tz = tz();
    // pieces of real files, cut and mixed, and bytes that aren't text
    let parts: [&[u8]; 12] = [
        FILE_0_20_4.as_bytes(),
        FILE_OLD.as_bytes(),
        b"BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nSUMMARY:x\r\nDUE;TZID=Nowhere/Land:20261301T250000\r\n",
        b"# Heading\n- [x] \n\t\t\n- [ ] ok\n",
        b"House\n[ ] (Today\n[x]\n    ",
        b"{\"lists\":[{\"name\":null,\"order\":1e400}],\"items\":[{\"list\":\"a\",\"title\":\"b\",\"order\":\"NaN\",\"due\":-9223372036854775808}]}",
        b"\xff\xfe\x00\x00",
        b"{\"lists\":{},\"items\":\"x\",\"since\":\"later\"}",
        b"\r\r\n\n",
        b"END:VCALENDAR\r\nBEGIN:VCALENDAR\r\n",
        "é😀\u{0}".as_bytes(),
        b"{\"items\":[{\"list\":\"\\u0000gone:x\",\"title\":\"t\"},{\"list\":\" \",\"title\":\"t\"}]}",
    ];
    let mut seed: u64 = 12345;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for _ in 0..400 {
        let mut bytes: Vec<u8> = Vec::new();
        for _ in 0..(next() % 4 + 1) {
            let p = parts[(next() % parts.len() as u64) as usize];
            let a = (next() as usize) % (p.len() + 1);
            let b = a + (next() as usize) % (p.len() - a + 1);
            bytes.extend_from_slice(&p[a..b]);
        }
        let mut s = Store::fresh();
        let _ = import(&mut s, &bytes, NOW, &tz);
        let text = String::from_utf8_lossy(&bytes);
        let _ = Store::read(&text, NOW);
        let _ = todo::ics::read(&text, &tz);
        let _ = todo::markdown::read(&text);
        if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&bytes) {
            let _ = todo::sync::read_change(&v, Some("me"), NOW);
            let _ = todo::sync::read_answer(&v);
            let _ = todo::sync::read_hello(&v);
            if let Some(o) = v.as_object() {
                let _ = todo::phone::write(&mut s, None, o, NOW);
                let mut set = todo::settings::Settings::new();
                let _ = set.apply(o);
                let _ = set.apply_file(o);
            }
        }
        // whatever came in can always be written out and read back
        let out = s.export_text();
        assert!(Store::read(&out, NOW).is_ok());
    }
    // an order that isn't a number reads as 0
    let s = Store::read(
        "{\"lists\":[{\"name\":\"a\"}],\"items\":[{\"list\":\"a\",\"title\":\"b\",\"order\":\"NaN\"}]}",
        NOW,
    )
    .unwrap();
    assert_eq!(s.items[0].order, 0.0);
}
