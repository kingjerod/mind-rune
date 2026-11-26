//! The elements a theme can colour: their ids in a file, their names on screen, and what each
//! takes while a file leaves it out.
//!
//! A key is never removed and never renamed: a theme file made today is read by every later
//! version. A key added later follows the nearest one that already exists.

use Group as G;
use Key as K;

/// A heading the keys are shown under.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Group {
    Base,
    Tiles,
    Messages,
    Input,
    Buttons,
    Status,
    Code,
}

impl Group {
    /// Every group, in the order shown.
    pub const ALL: &'static [Group] = &[
        Group::Base,
        Group::Tiles,
        Group::Messages,
        Group::Input,
        Group::Buttons,
        Group::Status,
        Group::Code,
    ];

    /// The heading's words.
    pub fn label(self) -> &'static str {
        match self {
            Group::Base => "Base",
            Group::Tiles => "Tiles",
            Group::Messages => "Messages",
            Group::Input => "Message box",
            Group::Buttons => "Buttons",
            Group::Status => "Status",
            Group::Code => "Code",
        }
    }
}

/// An element a theme can colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Key {
    WindowBackground,
    Foreground,
    DescriptionForeground,
    Border,
    Accent,
    FocusBorder,
    ErrorForeground,
    WarningForeground,
    SuccessForeground,
    TileBackground,
    MenuBackground,
    UserMessageBackground,
    UserMessageForeground,
    InputBackground,
    InputForeground,
    ButtonBackground,
    ButtonForeground,
    ButtonSecondaryBackground,
    StatusReadyBackground,
    StatusReadyForeground,
    StatusNeedsInputBackground,
    StatusNeedsInputForeground,
    CodeBackground,
    CodeForeground,
    SyntaxKeyword,
    SyntaxString,
    SyntaxNumber,
    SyntaxComment,
    SyntaxType,
    SyntaxFunction,
    SyntaxProperty,
    SyntaxPunctuation,
}

/// What is known of one key.
struct Row {
    key: Key,
    id: &'static str,
    label: &'static str,
    group: Group,
    follows: Option<Key>,
    written_on: Option<Key>,
}

const fn row(
    key: Key,
    id: &'static str,
    label: &'static str,
    group: Group,
    follows: Option<Key>,
    written_on: Option<Key>,
) -> Row {
    Row {
        key,
        id,
        label,
        group,
        follows,
        written_on,
    }
}

/// Every key in the order of [`Key`]'s variants, which is the order shown and written.
#[rustfmt::skip]
const ROWS: &[Row] = &[
    row(K::WindowBackground, "window.background", "Window", G::Base, None, None),
    row(K::Foreground, "foreground", "Text", G::Base, None, Some(K::TileBackground)),
    row(K::DescriptionForeground, "descriptionForeground", "Quieter text", G::Base, None, Some(K::TileBackground)),
    row(K::Border, "border", "Lines and edges", G::Base, None, None),
    row(K::Accent, "accent", "Accent", G::Base, None, None),
    row(K::FocusBorder, "focusBorder", "Keyboard focus", G::Base, Some(K::Accent), None),
    row(K::ErrorForeground, "errorForeground", "Errors", G::Base, None, Some(K::TileBackground)),
    row(K::WarningForeground, "warningForeground", "Warnings", G::Base, None, Some(K::TileBackground)),
    row(K::SuccessForeground, "successForeground", "Ticks and gains", G::Base, None, Some(K::TileBackground)),
    row(K::TileBackground, "tile.background", "Tiles and boxes", G::Tiles, None, None),
    row(K::MenuBackground, "menu.background", "Menus and dialogs", G::Tiles, Some(K::WindowBackground), None),
    row(K::UserMessageBackground, "userMessage.background", "Your messages", G::Messages, None, None),
    row(K::UserMessageForeground, "userMessage.foreground", "Text of your messages", G::Messages, Some(K::Foreground), Some(K::UserMessageBackground)),
    row(K::InputBackground, "input.background", "Message box", G::Input, Some(K::TileBackground), None),
    row(K::InputForeground, "input.foreground", "Text you type", G::Input, Some(K::Foreground), Some(K::InputBackground)),
    row(K::ButtonBackground, "button.background", "Strong button", G::Buttons, Some(K::Foreground), None),
    row(K::ButtonForeground, "button.foreground", "Text on the strong button", G::Buttons, None, Some(K::ButtonBackground)),
    row(K::ButtonSecondaryBackground, "button.secondaryBackground", "Plainer buttons", G::Buttons, None, None),
    row(K::StatusReadyBackground, "status.readyBackground", "Ready", G::Status, None, None),
    row(K::StatusReadyForeground, "status.readyForeground", "Text on ready", G::Status, None, Some(K::StatusReadyBackground)),
    row(K::StatusNeedsInputBackground, "status.needsInputBackground", "Needs input", G::Status, None, None),
    row(K::StatusNeedsInputForeground, "status.needsInputForeground", "Text on needs input", G::Status, None, Some(K::StatusNeedsInputBackground)),
    row(K::CodeBackground, "code.background", "Code blocks", G::Code, Some(K::WindowBackground), None),
    row(K::CodeForeground, "code.foreground", "Code", G::Code, Some(K::Foreground), Some(K::CodeBackground)),
    row(K::SyntaxKeyword, "syntax.keyword", "Keywords", G::Code, None, None),
    row(K::SyntaxString, "syntax.string", "Strings", G::Code, None, None),
    row(K::SyntaxNumber, "syntax.number", "Numbers", G::Code, None, None),
    row(K::SyntaxComment, "syntax.comment", "Comments", G::Code, None, None),
    row(K::SyntaxType, "syntax.type", "Types", G::Code, None, None),
    row(K::SyntaxFunction, "syntax.function", "Functions", G::Code, None, None),
    row(K::SyntaxProperty, "syntax.property", "Properties", G::Code, None, None),
    row(K::SyntaxPunctuation, "syntax.punctuation", "Punctuation", G::Code, None, None),
];

/// Each key's row is at its variant's place: checked when the crate is built, so looking a
/// key up never fails. The first line names the last variant.
const _: () = {
    assert!(ROWS.len() == K::SyntaxPunctuation as usize + 1);
    let mut i = 0;
    while i < ROWS.len() {
        assert!(ROWS[i].key as usize == i);
        i += 1;
    }
};

/// [`ROWS`]'s keys, in order.
const KEYS: [Key; ROWS.len()] = {
    let mut keys = [K::WindowBackground; ROWS.len()];
    let mut i = 0;
    while i < ROWS.len() {
        keys[i] = ROWS[i].key;
        i += 1;
    }
    keys
};

impl Key {
    /// Every key, in the order shown and written.
    pub const ALL: &'static [Key] = &KEYS;

    fn row(self) -> &'static Row {
        &ROWS[self as usize]
    }

    /// The key's id in a theme file: `button.background`.
    pub fn id(self) -> &'static str {
        self.row().id
    }

    /// The key of an id in a theme file, if this version knows it.
    pub fn from_id(id: &str) -> Option<Key> {
        ROWS.iter().find(|row| row.id == id).map(|row| row.key)
    }

    /// What the key is called on screen: "Strong button".
    pub fn label(self) -> &'static str {
        self.row().label
    }

    /// The heading the key is shown under.
    pub fn group(self) -> Group {
        self.row().group
    }

    /// The key whose colour this one takes while a theme leaves it out. None: the base
    /// theme's own colour.
    pub fn follows(self) -> Option<Key> {
        self.row().follows
    }

    /// For a colour of writing, the key of what it is written on.
    pub fn written_on(self) -> Option<Key> {
        self.row().written_on
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn every_key_ever_shipped_is_still_read() {
        // This list only grows. A key is never taken out of it and never renamed in it.
        const SHIPPED: &[&str] = &[
            "window.background",
            "foreground",
            "descriptionForeground",
            "border",
            "accent",
            "focusBorder",
            "errorForeground",
            "warningForeground",
            "successForeground",
            "tile.background",
            "menu.background",
            "userMessage.background",
            "userMessage.foreground",
            "input.background",
            "input.foreground",
            "button.background",
            "button.foreground",
            "button.secondaryBackground",
            "status.readyBackground",
            "status.readyForeground",
            "status.needsInputBackground",
            "status.needsInputForeground",
            "code.background",
            "code.foreground",
            "syntax.keyword",
            "syntax.string",
            "syntax.number",
            "syntax.comment",
            "syntax.type",
            "syntax.function",
            "syntax.property",
            "syntax.punctuation",
        ];
        for id in SHIPPED {
            assert!(Key::from_id(id).is_some(), "{id} is gone");
        }
        assert_eq!(Key::ALL.len(), SHIPPED.len());
    }

    #[test]
    fn ids_are_unique_and_follow_chains_end() {
        let ids: HashSet<&str> = Key::ALL.iter().map(|key| key.id()).collect();
        assert_eq!(ids.len(), Key::ALL.len());
        for &key in Key::ALL {
            assert_eq!(Key::from_id(key.id()), Some(key));
            let mut at = key;
            let mut steps = 0;
            while let Some(next) = at.follows() {
                at = next;
                steps += 1;
                assert!(steps <= Key::ALL.len(), "{} follows in a circle", key.id());
            }
        }
        assert_eq!(Key::from_id("sparkle.glow"), None);
        assert_eq!(Key::from_id("Foreground"), None);
    }

    #[test]
    fn the_keys_are_in_their_groups_in_order() {
        let mut groups: Vec<Group> = Key::ALL.iter().map(|key| key.group()).collect();
        groups.dedup();
        assert_eq!(groups, Group::ALL);
        let labels: Vec<&str> = Group::ALL.iter().map(|group| group.label()).collect();
        assert_eq!(
            labels,
            [
                "Base",
                "Tiles",
                "Messages",
                "Message box",
                "Buttons",
                "Status",
                "Code"
            ]
        );
        assert_eq!(Key::ButtonBackground.id(), "button.background");
        assert_eq!(Key::ButtonBackground.label(), "Strong button");
        assert_eq!(Key::FocusBorder.follows(), Some(Key::Accent));
        assert_eq!(
            Key::StatusReadyForeground.written_on(),
            Some(Key::StatusReadyBackground)
        );
        assert_eq!(Key::SyntaxPunctuation.label(), "Punctuation");
        assert_eq!(Key::SyntaxPunctuation.group(), Group::Code);
    }

    /// The page for makers of themes and the schema beside it.
    const PAGE: &str = include_str!("../../../../docs/themes.md");
    const SCHEMA: &str = include_str!("../../../../docs/theme.schema.json");

    /// Whether `text` matches the schema's `pattern` of a colour, read as what it is: `^#(`,
    /// then alternatives of `[0-9a-fA-F]{n}`, then `)$`. No regex engine is among the
    /// dependencies, so the pattern's text is held to that shape and its lengths read from it.
    fn matches_colour(pattern: &str, text: &str) -> bool {
        let inner = pattern
            .strip_prefix("^#(")
            .and_then(|rest| rest.strip_suffix(")$"))
            .unwrap_or_else(|| panic!("the pattern's shape: {pattern}"));
        let lengths: Vec<usize> = inner
            .split('|')
            .map(|alternative| {
                alternative
                    .strip_prefix("[0-9a-fA-F]{")
                    .and_then(|n| n.strip_suffix('}'))
                    .and_then(|n| n.parse().ok())
                    .unwrap_or_else(|| panic!("an alternative's shape: {alternative}"))
            })
            .collect();
        assert_eq!(lengths, [3, 4, 6, 8], "the four shapes");
        text.strip_prefix('#').is_some_and(|digits| {
            lengths.contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_hexdigit())
        })
    }

    #[test]
    fn the_schema_and_the_page_name_every_key() {
        use serde_json::Value;

        use crate::theme::color::Rgba;

        let schema: Value = serde_json::from_str(SCHEMA).expect("the schema is JSON");
        assert_eq!(
            schema["$schema"],
            "https://json-schema.org/draft/2020-12/schema"
        );
        assert!(schema["title"].is_string());
        assert_eq!(schema["additionalProperties"], true);
        let fields = schema["properties"].as_object().expect("the fields");
        for field in ["format", "name", "author", "base", "colors"] {
            let description = fields[field]["description"].as_str().unwrap_or_default();
            assert!(!description.is_empty(), "{field} is described");
        }
        assert_eq!(fields["base"]["enum"], serde_json::json!(["dark", "light"]));
        let colors = &fields["colors"];
        assert_eq!(colors["additionalProperties"], true);
        let properties = colors["properties"].as_object().expect("the colours");
        assert_eq!(properties.len(), Key::ALL.len(), "no key the app lacks");
        let pattern = schema["$defs"]["color"]["pattern"]
            .as_str()
            .expect("the colour's pattern");
        let mut at = 0;
        for &key in Key::ALL {
            let id = key.id();
            let property = &properties[id];
            assert_eq!(property["$ref"], "#/$defs/color", "{id}");
            let description = property["description"].as_str().unwrap_or_default();
            assert!(description.starts_with(key.label()), "{id}: {description}");
            assert!(PAGE.contains(&format!("`{id}`")), "{id} is on the page");
            // The page's table lists the keys in the app's order, each with its label and what
            // it takes when a file leaves it out.
            let row = format!("| `{id}` |");
            let found = PAGE[at..]
                .find(&row)
                .unwrap_or_else(|| panic!("{id}'s row"));
            let line = PAGE[at + found..].lines().next().unwrap_or_default();
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            assert_eq!(cells.len(), 6, "{id}'s row has four cells: {line}");
            assert_eq!(cells[2], key.label(), "{id}'s label");
            let left_out = match key.follows() {
                Some(followed) => format!("follows `{}`", followed.id()),
                None => "the built-in theme".to_owned(),
            };
            assert_eq!(cells[4], left_out, "{id} left out");
            at += found + row.len();
        }
        // The same strings the colour tests use: the pattern takes what the app reads.
        for good in ["#0f8", "#0F8C", "#3D7FD9", "#3d7fd980"] {
            assert!(matches_colour(pattern, good), "{good}");
            assert!(Rgba::parse(good).is_some(), "{good}");
        }
        for bad in [
            "",
            "#",
            "#12",
            "#12345",
            "3d7fd9",
            "#3d7fdg",
            "red",
            " #fff",
            "#ffffffffff",
        ] {
            assert!(!matches_colour(pattern, bad), "{bad:?}");
            assert!(Rgba::parse(bad).is_none(), "{bad:?}");
        }
        // The kept file of format 1 has no field and no key the schema lacks.
        let kept: Value = serde_json::from_slice(include_bytes!(
            "../../tests/fixtures/themes/format-1-harbour.json"
        ))
        .unwrap();
        for field in kept.as_object().unwrap().keys() {
            assert!(fields.contains_key(field), "{field}");
        }
        for id in kept["colors"].as_object().unwrap().keys() {
            assert!(properties.contains_key(id), "{id}");
        }
    }

    #[test]
    fn the_page_s_example_is_a_theme_read_whole() {
        use crate::theme::{Base, Theme};

        let (_, after) = PAGE.split_once("```json\n").expect("an example");
        let (example, _) = after.split_once("\n```").expect("its end");
        let theme = Theme::parse(example.as_bytes(), "example").unwrap();
        assert_eq!((theme.name(), theme.author()), ("Harbour", Some("alex")));
        assert_eq!(
            (theme.base(), theme.skipped(), theme.newer()),
            (Base::Dark, 0, false)
        );
        let file: serde_json::Value = serde_json::from_str(example).unwrap();
        for id in file["colors"].as_object().unwrap().keys() {
            let key = Key::from_id(id).unwrap_or_else(|| panic!("{id} is a key"));
            assert!(theme.get(key).is_some(), "{id}");
        }
    }
}
