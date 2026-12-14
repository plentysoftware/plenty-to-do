//! How lists look (0.20.4's `TodoPrefs` colours): the eight pale note colours, a list's automatic colour from its
//! name, and the Home Assistant badge colour. The two looks and their app colours are in [`crate::settings::Look`].

use crate::json::java_hash;
use crate::record::TodoList;
use crate::words::{fill, w};

/// The eight note colours (Android colour ints, light pages, dark ink); a list's `color` 0 is automatic.
pub const NOTE_COLOURS: [u32; 8] = [
    0xFFFF_F1B8,
    0xFFFF_D9B8,
    0xFFFF_C9C1,
    0xFFFA_D3E6,
    0xFFD5_F0DB,
    0xFFCD_EFF0,
    0xFFD6_E6FB,
    0xFFE6_DDFF,
];

/// The Home Assistant badge colour (Make it yours › Home Assistant colour to start with).
pub const HA_COLOUR: u32 = 0xFF18_BCF2;

/// The late colour (before it's made readable on the page).
pub const LATE_COLOUR: u32 = 0xFFD3_2F2F;

/// A colour as Java's int (what a list's `color` holds).
pub fn as_int(c: u32) -> i64 {
    i64::from(c as i32)
}

/// The colour a list's note is shown in: its own, or one of the eight picked by its name.
pub fn note_colour(list: &TodoList) -> u32 {
    if list.color != 0 {
        return list.color as u32;
    }
    let i = java_hash(&list.name).rem_euclid(NOTE_COLOURS.len() as i32) as usize;
    NOTE_COLOURS.get(i).copied().unwrap_or(NOTE_COLOURS[0])
}

/// The colour choices in Change list and the selecting bar's Colour: Automatic, then Colour 1 to 8, each with its
/// spoken words.
pub fn colour_choices() -> Vec<(i64, String)> {
    let mut out = vec![(0, w("td_colour_auto"))];
    for (n, c) in NOTE_COLOURS.iter().enumerate() {
        out.push((as_int(*c), fill("td_colour_n", &[&(n + 1).to_string()])));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_colours_from_the_name() {
        // "House" hashes to 69916416: 69916416 mod 8 = 0
        assert_eq!(note_colour(&TodoList::new("House")), 0xFFFF_F1B8);
        let mut l = TodoList::new("House");
        l.color = as_int(0xFFD5_F0DB);
        assert_eq!(note_colour(&l), 0xFFD5_F0DB);
        // a negative hash still picks one
        let picked = note_colour(&TodoList::new("t_0123456789abcdef0123"));
        assert_eq!(picked, NOTE_COLOURS[5]);
        let c = colour_choices();
        assert_eq!(c.len(), 9);
        assert_eq!(c[0], (0, "Automatic".to_string()));
        assert_eq!(c[3].1, "Colour 3");
        assert_eq!(c[1].0, -3_656);
    }
}
