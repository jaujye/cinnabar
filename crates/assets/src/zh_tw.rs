//! Traditional Chinese (Taiwan) for the client's own hard-coded English UI text.
//!
//! Vanilla text already follows the selected language pack; this covers the launcher and
//! menu strings written directly in English. Lookup is exact, so text with values formatted
//! into it stays English. Active only while the selected language is `zh_TW`.

use std::sync::atomic::{AtomicBool, Ordering};

#[path = "zh_tw_table.rs"]
mod table;

static ACTIVE: AtomicBool = AtomicBool::new(false);

/// Follows the client's active language; any language other than `zh_TW` turns it off.
pub fn set_active_language(code: &str) {
    ACTIVE.store(code == "zh_TW", Ordering::Relaxed);
}

/// Whether the selected language is `zh_TW`.
pub fn is_active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

/// The translation of `english` while zh_TW is selected, else `None`.
pub fn translate(english: &str) -> Option<&'static str> {
    if !is_active() {
        return None;
    }
    lookup(english)
}

fn lookup(english: &str) -> Option<&'static str> {
    table::TABLE
        .binary_search_by(|(key, _)| (*key).cmp(english))
        .ok()
        .map(|index| table::TABLE[index].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_sorted_without_duplicates() {
        for pair in table::TABLE.windows(2) {
            assert!(
                pair[0].0 < pair[1].0,
                "{:?} before {:?}",
                pair[0].0,
                pair[1].0
            );
        }
    }

    #[test]
    fn every_entry_is_found_and_translated() {
        for (english, chinese) in table::TABLE {
            assert_eq!(lookup(english), Some(*chinese));
            assert!(!chinese.is_empty() && chinese != english, "{english:?}");
        }
        assert_eq!(lookup("not a ui string"), None);
    }
}
