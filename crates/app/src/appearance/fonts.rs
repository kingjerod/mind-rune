//! The fonts the computer has, for the Appearance window's font lists: read once a run, on a
//! thread of their own, as Rune itself finds a font by its name (`fontique`), and made a list of
//! plain names. A font's name from the system is a stranger's text: it is only ever shown.

use std::collections::HashSet;

use fontique::{Collection, CollectionOptions};
use mr_core::theme::font_name;

/// The most fonts a list holds.
pub const MAX_FONTS: usize = 5000;

/// The fonts the Appearance window lists, as far as they are known.
#[derive(Clone, Debug, PartialEq)]
pub enum Fonts {
    /// Nothing was asked for yet: the window has not opened in this run.
    NotAsked,
    /// They are being read.
    Reading,
    /// They were read ([`read`]): empty when none could be.
    Known(Vec<String>),
}

/// What a list shows of the names the system gave: those the settings could keep as they are
/// (`font_name` gives them back unchanged: plain text, no comma or quote, at most 60
/// characters) and that do not start with a dot, which marks a family the system hides. Names
/// equal without regard to case are one, the first kept; they are ordered without regard to
/// case, and at most [`MAX_FONTS`] are kept.
pub fn cleaned(names: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut kept: Vec<String> = names
        .into_iter()
        .filter(|name| !name.starts_with('.') && font_name(name).as_deref() == Some(name.as_str()))
        .filter(|name| seen.insert(name.to_lowercase()))
        .collect();
    kept.sort_by_cached_key(|name| name.to_lowercase());
    kept.truncate(MAX_FONTS);
    kept
}

/// The font families of the system, one name for each (not its other names, which a family may
/// have many of), [`cleaned`]. Empty when none can be read, also when reading them fails. It
/// takes a while: it never runs on a window's thread.
pub fn read() -> Vec<String> {
    let names = std::panic::catch_unwind(|| {
        let mut collection = Collection::new(CollectionOptions {
            shared: false,
            system_fonts: true,
        });
        let ids: Vec<_> = collection.family_ids().collect();
        ids.into_iter()
            .filter_map(|id| collection.family_name(id).map(str::to_owned))
            .collect::<Vec<String>>()
    });
    cleaned(names.unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_is_plain_ordered_and_bounded() {
        // Review Focus 5
        let long = "x".repeat(500);
        let given = [
            "Noto Sans",
            "noto sans",
            ".Hidden",
            "A, B",
            "It's",
            "Zed\u{202e}",
            "a\nb",
            &long,
            "Fira Sans",
            "",
        ];
        assert_eq!(cleaned(given.map(String::from)), ["Fira Sans", "Noto Sans"]);
        // Ordered without regard to case, the first of names equal so kept.
        let given = ["b Sans", "a Sans", "B SANS", "C Sans"];
        assert_eq!(
            cleaned(given.map(String::from)),
            ["a Sans", "b Sans", "C Sans"]
        );
        // A name of 60 characters is kept, one of 61 is not.
        let at_most = "y".repeat(60);
        let over = "z".repeat(61);
        assert_eq!(cleaned([at_most.clone(), over]), [at_most]);
        // 6000 names give the first MAX_FONTS in order.
        let kept = cleaned((0..6000).rev().map(|n| format!("Font {n:04}")));
        assert_eq!(kept.len(), MAX_FONTS);
        assert_eq!(kept.first().map(String::as_str), Some("Font 0000"));
        assert_eq!(kept.last().map(String::as_str), Some("Font 4999"));
        assert!(cleaned(Vec::new()).is_empty());
    }
}
