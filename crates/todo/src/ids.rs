//! New ids, shaped as 0.20.4's: a to-do `t_` and 20 hex letters, a list's key `l_` and 20, a list's record on
//! Plenty Connect `list_` and 20. Random enough that two phones never make the same one (no crate needed: the
//! standard library's randomly keyed hasher, the time and a counter).

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn random_u64() -> u64 {
    let mut h = RandomState::new().build_hasher();
    h.write_u64(COUNTER.fetch_add(1, Ordering::Relaxed));
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    h.write_u128(now);
    h.finish()
}

/// `n` random hex letters (as a UUID's, without dashes).
pub fn hex(n: usize) -> String {
    let mut s = String::with_capacity(n + 16);
    while s.len() < n {
        s.push_str(&format!("{:016x}", random_u64()));
    }
    s.truncate(n);
    s
}

/// A new to-do id (`t_` and 20 letters and numbers).
pub fn new_item_id() -> String {
    format!("t_{}", hex(20))
}

/// A new list key (`l_` and 20 letters and numbers).
pub fn new_key() -> String {
    format!("l_{}", hex(20))
}

/// A new list record id on Plenty Connect (`list_` and 20 letters and numbers).
pub fn new_list_record_id() -> String {
    format!("list_{}", hex(20))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_and_never_the_same() {
        let a = new_item_id();
        assert!(a.starts_with("t_") && a.len() == 22);
        assert!(a[2..].chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(new_key().len(), 22);
        assert_eq!(new_list_record_id().len(), 25);
        let many: std::collections::HashSet<String> = (0..1000).map(|_| new_item_id()).collect();
        assert_eq!(many.len(), 1000);
    }
}
