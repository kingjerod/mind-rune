//! A theme as a file holds it: a name, a base theme, and the colours that differ from it.
//!
//! A theme file is a stranger's input. Whatever it holds, reading it never fails but for the
//! three [`ThemeError`]s, and nothing in it is used but its texts, cut plain, and its colours.
//! What this version does not know is kept and written back as it was, and so is a known
//! field whose value it cannot read, until the app sets that field itself.

mod built_in;
pub mod color;
pub mod keys;
pub mod settings;

use std::collections::BTreeMap;
use std::fmt;

use mr_agent::plain_text;
use serde::ser::{Serialize, SerializeMap, Serializer};
use serde_json::{Map, Value};

use color::Rgba;
use keys::Key;

pub use built_in::BuiltIn;
pub use settings::{
    MAX_FONT, Mode, RESERVED_STEMS, Settings, TEXT_SIZE, TEXT_SIZES, file_stem, font_name,
    held_size, is_file_stem,
};

/// The format of the theme files this version writes. It stays 1 for as long as changes only
/// add keys.
pub const FORMAT: u32 = 1;
/// The largest theme file read, in bytes.
pub const MAX_FILE_BYTES: usize = 256 * 1024;
/// The most characters kept of a theme's name and of its author.
pub const MAX_NAME: usize = 60;
/// The luminance above which black writing reads better than white: a window paler than this
/// makes a file without a base a light theme.
const PALE: f32 = 0.179;

/// The built-in theme that fills in what a theme leaves out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Base {
    Dark,
    Light,
}

impl Base {
    fn id(self) -> &'static str {
        match self {
            Base::Dark => "dark",
            Base::Light => "light",
        }
    }
}

/// Why a file is not a theme.
#[derive(Clone, Debug, PartialEq)]
pub enum ThemeError {
    TooLarge,
    NotJson,
    NotAnObject,
}

impl fmt::Display for ThemeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ThemeError::TooLarge => "That file is too large to be a theme.",
            ThemeError::NotJson => "That file is not a theme: it is not JSON.",
            ThemeError::NotAnObject => "That file is not a theme: it is not a JSON object.",
        })
    }
}

impl std::error::Error for ThemeError {}

/// A theme: what its file says, known or not.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    /// The file's own `format`, as the file has it, written back so and so never lowered:
    /// [`FORMAT`] for a theme whose file has none.
    format: Value,
    name: String,
    author: Option<String>,
    base: Base,
    /// Every entry of the file's `colors`, read or not, known or not.
    colors: Map<String, Value>,
    /// The known fields whose value this version cannot read (`name`, `author`, `base`,
    /// `colors`), as the file has them: each is written back in its place as it was, until the
    /// theme sets that field itself.
    unread: Map<String, Value>,
    /// Every top-level field this version does not know.
    rest: Map<String, Value>,
}

impl Theme {
    /// A theme that sets no colour.
    pub fn new(name: &str, base: Base) -> Theme {
        Theme {
            format: Value::from(FORMAT),
            name: plain_text(name, MAX_NAME),
            author: None,
            base,
            colors: Map::new(),
            unread: Map::new(),
            rest: Map::new(),
        }
    }

    /// Reads a theme file. Anything that is a JSON object loads: a field it cannot read takes
    /// its default, and is kept as the file has it, to be written back; a name it lacks is
    /// `file_stem`.
    pub fn parse(bytes: &[u8], file_stem: &str) -> Result<Theme, ThemeError> {
        if bytes.len() > MAX_FILE_BYTES {
            return Err(ThemeError::TooLarge);
        }
        // Some editors start a file with a byte order mark; the file is a theme all the same.
        let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
        let file: Value = serde_json::from_slice(bytes).map_err(|_| ThemeError::NotJson)?;
        let Value::Object(mut rest) = file else {
            return Err(ThemeError::NotAnObject);
        };
        // A known field there whose value cannot be read is kept as it is, to be written back.
        let mut unread = Map::new();
        let mut text = |field: &str, rest: &mut Map<String, Value>| {
            let value = rest.remove(field)?;
            let text = value
                .as_str()
                .map(|text| plain_text(text, MAX_NAME))
                .filter(|text| !text.is_empty());
            if text.is_none() {
                unread.insert(field.to_owned(), value);
            }
            text
        };
        let name = text("name", &mut rest).unwrap_or_else(|| plain_text(file_stem, MAX_NAME));
        let author = text("author", &mut rest);
        let format = rest.remove("format").unwrap_or(Value::from(FORMAT));
        let base = match rest.remove("base") {
            Some(Value::String(base)) if base == "dark" => Some(Base::Dark),
            Some(Value::String(base)) if base == "light" => Some(Base::Light),
            Some(other) => {
                unread.insert("base".to_owned(), other);
                None
            }
            None => None,
        };
        let colors = match rest.remove("colors") {
            Some(Value::Object(colors)) => colors,
            Some(other) => {
                unread.insert("colors".to_owned(), other);
                Map::new()
            }
            None => Map::new(),
        };
        let mut theme = Theme {
            format,
            name,
            author,
            base: Base::Dark,
            colors,
            unread,
            rest,
        };
        theme.base = base.unwrap_or_else(|| match theme.get(Key::WindowBackground) {
            Some(window) if window.luminance() > PALE => Base::Light,
            _ => Base::Dark,
        });
        Ok(theme)
    }

    /// The theme as a file: pretty JSON with two spaces and a newline at the end. The known
    /// fields come first; `colors` holds the known keys in [`Key::ALL`]'s order, then the
    /// others in the order of their ids.
    pub fn to_json(&self) -> String {
        let mut json = serde_json::to_string_pretty(&Written(self))
            .expect("a theme is strings, numbers and JSON values, which always serialize");
        json.push('\n');
        json
    }

    /// The theme's name: plain text, never longer than [`MAX_NAME`].
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Renames the theme to `name` as plain text, in place of a name the file had that could not
    /// be read. A name with nothing plain in it changes nothing.
    pub fn set_name(&mut self, name: &str) {
        let name = plain_text(name, MAX_NAME);
        if !name.is_empty() {
            self.name = name;
            self.unread.remove("name");
        }
    }

    /// Who made the theme, if the file says.
    pub fn author(&self) -> Option<&str> {
        self.author.as_deref()
    }

    /// The built-in theme that fills in what this one leaves out.
    pub fn base(&self) -> Base {
        self.base
    }

    /// Whether the file was made for a newer version than this one.
    pub fn newer(&self) -> bool {
        format_number(&self.format) > u64::from(FORMAT)
    }

    /// How many known keys have a value that could not be read as a colour.
    pub fn skipped(&self) -> usize {
        Key::ALL
            .iter()
            .filter(|key| self.colors.contains_key(key.id()) && self.get(**key).is_none())
            .count()
    }

    /// The colour the file itself sets for `key`.
    pub fn get(&self, key: Key) -> Option<Rgba> {
        self.colors
            .get(key.id())
            .and_then(Value::as_str)
            .and_then(Rgba::parse)
    }

    /// Sets `key`'s colour, or with None takes the key out of the file. No other entry
    /// changes. A `colors` of the file that is no object cannot be kept beside a colour: once
    /// one is set, the file's `colors` is an object holding it. A base the file did not say in a
    /// way this version reads was worked out from the window colour: once that changes, the
    /// file says the base the theme has, so it keeps it.
    pub fn set(&mut self, key: Key, colour: Option<Rgba>) {
        let changed = match colour {
            Some(colour) => {
                self.unread.remove("colors");
                self.colors
                    .insert(key.id().to_owned(), Value::String(colour.to_hex()));
                true
            }
            None => self.colors.remove(key.id()).is_some(),
        };
        if changed && key == Key::WindowBackground {
            self.unread.remove("base");
        }
    }

    /// Every key's colour: its own, else what the key it follows resolves to.
    pub fn resolved(&self) -> Resolved {
        let mut colours = BTreeMap::new();
        for &key in Key::ALL {
            // The keys' table has no cycle, so a chain ends within as many steps as keys.
            let mut at = Some(key);
            for _ in 0..Key::ALL.len() {
                let Some(now) = at else { break };
                if let Some(colour) = self.get(now) {
                    colours.insert(key, colour);
                    break;
                }
                at = now.follows();
            }
        }
        Resolved { colours }
    }
}

/// Each key's colour in a theme, its own or followed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Resolved {
    colours: BTreeMap<Key, Rgba>,
}

impl Resolved {
    /// The key's colour. None means the base theme's own.
    pub fn get(&self, key: Key) -> Option<Rgba> {
        self.colours.get(&key).copied()
    }
}

/// What a file's `format` says, as a number: a whole number of 0 or more in any JSON spelling
/// (`2` and `2.0` are both 2), the largest number there is for one too large to hold, so such a
/// file counts as newer; anything else (a string, a negative, a fraction) is [`FORMAT`].
fn format_number(format: &Value) -> u64 {
    if let Some(number) = format.as_u64() {
        return number;
    }
    match format.as_f64() {
        Some(number) if number >= 0.0 && number.fract() == 0.0 => {
            // A float cast to an integer is held to the integer's range.
            number as u64
        }
        _ => u64::from(FORMAT),
    }
}

/// A theme in the order its file is written.
struct Written<'a>(&'a Theme);

impl Serialize for Written<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let theme = self.0;
        let unread = |field: &str| theme.unread.get(field);
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("format", &theme.format)?;
        match unread("name") {
            Some(name) => map.serialize_entry("name", name)?,
            None => map.serialize_entry("name", &theme.name)?,
        }
        match (&theme.author, unread("author")) {
            (Some(author), _) => map.serialize_entry("author", author)?,
            (None, Some(author)) => map.serialize_entry("author", author)?,
            (None, None) => {}
        }
        match unread("base") {
            Some(base) => map.serialize_entry("base", base)?,
            None => map.serialize_entry("base", theme.base.id())?,
        }
        match unread("colors") {
            Some(colors) => map.serialize_entry("colors", colors)?,
            None => map.serialize_entry("colors", &Colors(&theme.colors))?,
        }
        for (field, value) in &theme.rest {
            map.serialize_entry(field, value)?;
        }
        map.end()
    }
}

/// A theme's `colors`: the known keys in their order, then the others.
struct Colors<'a>(&'a Map<String, Value>);

impl Serialize for Colors<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for key in Key::ALL {
            if let Some(value) = self.0.get(key.id()) {
                map.serialize_entry(key.id(), value)?;
            }
        }
        for (id, value) in self.0 {
            if Key::from_id(id).is_none() {
                map.serialize_entry(id, value)?;
            }
        }
        map.end()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::color::Rgba;
    use super::keys::Key;
    use super::*;

    fn parse(file: Value, stem: &str) -> Theme {
        Theme::parse(&serde_json::to_vec(&file).unwrap(), stem).unwrap()
    }

    #[test]
    fn a_missing_key_follows_and_then_has_none() {
        let mut theme = Theme::new("Harbour", Base::Dark);
        assert_eq!(theme.resolved().get(Key::MenuBackground), None);
        theme.set(Key::WindowBackground, Rgba::parse("#0f1720"));
        assert_eq!(
            theme.resolved().get(Key::MenuBackground),
            Rgba::parse("#0f1720")
        );
        theme.set(Key::MenuBackground, Rgba::parse("#111111"));
        assert_eq!(
            theme.resolved().get(Key::MenuBackground),
            Rgba::parse("#111111")
        );
        assert_eq!(theme.resolved().get(Key::TileBackground), None);
    }

    #[test]
    fn what_is_not_known_is_kept_and_written_back() {
        let file = br##"{"format":3,"name":"Later","base":"light","fonts":{"ui":"Inter"},
        "colors":{"foreground":"#101010","sparkle.glow":"#ff00ff","border":7}}"##;
        let mut theme = Theme::parse(file, "later").unwrap();
        assert!(theme.newer());
        assert_eq!(theme.skipped(), 1); // border
        assert_eq!(theme.get(Key::Border), None);
        theme.set(Key::Accent, Rgba::parse("#3d7fd9"));
        let again: serde_json::Value = serde_json::from_str(&theme.to_json()).unwrap();
        assert_eq!(again["format"], 3);
        assert_eq!(again["fonts"]["ui"], "Inter");
        assert_eq!(again["colors"]["sparkle.glow"], "#ff00ff");
        assert_eq!(again["colors"]["border"], 7);
        assert_eq!(again["colors"]["accent"], "#3d7fd9");
    }

    #[test]
    fn every_shape_wrong_still_loads() {
        // Review Focus 1
        for file in [
            r#"{}"#,
            r#"{"colors":[1,2],"name":7,"base":7,"format":"x","author":{}}"#,
            r##"{"colors":{"foreground":{"r":1},"accent":"#12","window.background":null}}"##,
        ] {
            let theme = Theme::parse(file.as_bytes(), "odd").unwrap();
            assert_eq!(theme.name(), "odd");
            assert_eq!(theme.base(), Base::Dark);
            assert!(Key::ALL.iter().all(|key| theme.get(*key).is_none()));
        }
        assert_eq!(Theme::parse(b"[1]", "x"), Err(ThemeError::NotAnObject));
        assert_eq!(Theme::parse(b"{", "x"), Err(ThemeError::NotJson));
        assert_eq!(
            Theme::parse(&vec![b' '; MAX_FILE_BYTES + 1], "x"),
            Err(ThemeError::TooLarge)
        );
    }

    #[test]
    fn the_errors_say_what_is_wrong() {
        assert_eq!(
            ThemeError::TooLarge.to_string(),
            "That file is too large to be a theme."
        );
        assert_eq!(
            ThemeError::NotJson.to_string(),
            "That file is not a theme: it is not JSON."
        );
        assert_eq!(
            ThemeError::NotAnObject.to_string(),
            "That file is not a theme: it is not a JSON object."
        );
        assert_eq!(Theme::parse(b"", "x"), Err(ThemeError::NotJson));
        assert_eq!(Theme::parse(b"\"#fff\"", "x"), Err(ThemeError::NotAnObject));
        assert_eq!(Theme::parse(b"{} {}", "x"), Err(ThemeError::NotJson));
    }

    #[test]
    fn a_byte_order_mark_does_not_stop_a_file() {
        let file = br##"{"name":"Harbour","colors":{"accent":"#3d7fd9"}}"##;
        let marked = [b"\xEF\xBB\xBF".as_slice(), file].concat();
        let theme = Theme::parse(&marked, "x").unwrap();
        assert_eq!(theme, Theme::parse(file, "x").unwrap());
        assert_eq!(theme.get(Key::Accent), Rgba::parse("#3d7fd9"));
        assert!(!theme.to_json().starts_with('\u{FEFF}'));
        assert_eq!(Theme::parse(b"\xEF\xBB\xBF", "x"), Err(ThemeError::NotJson));
    }

    #[test]
    fn no_file_makes_it_panic() {
        let deep = "[".repeat(MAX_FILE_BYTES);
        assert_eq!(Theme::parse(deep.as_bytes(), "x"), Err(ThemeError::NotJson));
        let nested = format!(
            r#"{{"later":{}1{}}}"#,
            r#"{"a":"#.repeat(100),
            "}".repeat(100)
        );
        let theme = Theme::parse(nested.as_bytes(), "x").unwrap();
        let again: Value = serde_json::from_str(&theme.to_json()).unwrap();
        assert!(again["later"]["a"]["a"].is_object());

        for (format, newer) in [
            (json!(-3), false),
            (json!(2.5), false),
            (json!(2.0), true),
            (json!(1e300), true),
            (json!(0), false),
            (json!(4_294_967_296_u64), true),
            (json!(u64::MAX), true),
        ] {
            let theme = parse(json!({ "format": format }), "x");
            assert_eq!(theme.newer(), newer, "{format}");
        }
        // Too large for the app's number: the largest, so the file counts as newer.
        let too_big: &[u8] = br#"{"format":18446744073709551616}"#;
        assert!(Theme::parse(too_big, "x").unwrap().newer());

        let hidden = parse(json!({ "name": "\u{202E}\u{200B}\u{2066}\n" }), "plain");
        assert_eq!(hidden.name(), "plain");
        let theme = parse(json!({ "author": "\u{202E}\u{200B}" }), "x");
        assert_eq!(theme.author(), None);
    }

    #[test]
    fn a_name_is_plain_text_of_a_bounded_length() {
        let theme = parse(json!({ "name": "a".repeat(500) }), "x");
        assert_eq!(theme.name(), "a".repeat(MAX_NAME));
        let theme = parse(
            json!({ "name": "\u{202E}Harbour\n", "author": "  alex\u{200F}\n" }),
            "x",
        );
        assert_eq!(theme.name(), "Harbour");
        assert_eq!(theme.author(), Some("alex"));
        let theme = parse(json!({ "author": "b".repeat(500) }), "x");
        assert_eq!(theme.author().map(str::len), Some(MAX_NAME));

        let mut theme = parse(json!({ "name": "" }), "harbour-2");
        assert_eq!(theme.name(), "harbour-2");
        theme.set_name("\u{2066}\n ");
        assert_eq!(theme.name(), "harbour-2", "an empty result changes nothing");
        theme.set_name(" Paper\u{202E} ");
        assert_eq!(theme.name(), "Paper");
        theme.set_name(&"c".repeat(500));
        assert_eq!(theme.name(), "c".repeat(MAX_NAME));
    }

    /// The theme read from `theme`'s own file, as it would be written now.
    fn read_again(theme: &Theme, stem: &str) -> Theme {
        Theme::parse(theme.to_json().as_bytes(), stem).unwrap()
    }

    #[test]
    fn a_known_field_this_version_cannot_read_is_written_back_as_it_was() {
        let probe = br##"{"format":2.0,"name":7,"author":["a"],"base":"sepia",
            "colors":{"accent":"#3d7fd9"}}"##;
        let mut theme = Theme::parse(probe, "stem").unwrap();
        assert_eq!(
            (theme.name(), theme.author(), theme.base()),
            ("stem", None, Base::Dark)
        );
        assert!(theme.newer(), "2.0 is 2");
        theme.set(Key::Border, Rgba::parse("#101010"));
        let written: Value = serde_json::from_str(&theme.to_json()).unwrap();
        assert_eq!(written["format"], json!(2.0));
        assert!(written["format"].is_f64(), "as the file had it");
        assert_eq!(written["name"], 7);
        assert_eq!(written["author"], json!(["a"]));
        assert_eq!(written["base"], "sepia");
        assert_eq!(written["colors"]["accent"], "#3d7fd9");
        assert_eq!(written["colors"]["border"], "#101010");
        assert_eq!(read_again(&theme, "stem"), theme);
        // A rename replaces the name the file had.
        theme.set_name("Harbour");
        assert_eq!(theme.name(), "Harbour");
        let again = read_again(&theme, "stem");
        assert_eq!(again.name(), "Harbour");
        assert_eq!(again, theme);
    }

    #[test]
    fn colours_that_are_no_object_are_kept_until_a_colour_is_set() {
        let mut theme = parse(json!({ "colors": [1, 2] }), "x");
        assert!(Key::ALL.iter().all(|key| theme.get(*key).is_none()));
        let written: Value = serde_json::from_str(&theme.to_json()).unwrap();
        assert_eq!(written["colors"], json!([1, 2]));
        assert_eq!(read_again(&theme, "x"), theme);
        // Taking out a colour it does not have sets none.
        theme.set(Key::Accent, None);
        assert_eq!(read_again(&theme, "x"), theme);
        let written: Value = serde_json::from_str(&theme.to_json()).unwrap();
        assert_eq!(written["colors"], json!([1, 2]));
        theme.set(Key::Accent, Rgba::parse("#3d7fd9"));
        let written: Value = serde_json::from_str(&theme.to_json()).unwrap();
        assert_eq!(written["colors"], json!({ "accent": "#3d7fd9" }));
        assert_eq!(read_again(&theme, "x"), theme);
    }

    #[test]
    fn a_whole_format_in_any_spelling_is_read_as_its_number() {
        for (format, newer) in [
            (json!(1.0), false),
            (json!(0.0), false),
            (json!(-0.0), false),
            (json!(2.0), true),
            (json!(2), true),
            (json!(1e300), true),
            (json!(2.5), false),
            (json!(-3), false),
            (json!(null), false),
            (json!("2"), false),
            (json!({ "major": 2 }), false),
        ] {
            let theme = parse(json!({ "format": format }), "x");
            assert_eq!(theme.newer(), newer, "{format}");
            let written: Value = serde_json::from_str(&theme.to_json()).unwrap();
            assert_eq!(written["format"], format, "{format} written back as it was");
        }
    }

    #[test]
    fn a_kept_number_keeps_its_value_not_always_its_spelling() {
        for (format, written) in [
            ("2", "2"),
            ("2.0", "2.0"),
            ("2.00", "2.0"),
            ("2e0", "2.0"),
            ("1E2", "100.0"),
            ("18446744073709551616", "1.8446744073709552e+19"),
        ] {
            let file = format!(r#"{{"format":{format},"later":[{format}]}}"#);
            let theme = Theme::parse(file.as_bytes(), "x").unwrap();
            let json = theme.to_json();
            assert!(json.contains(&format!("\"format\": {written},")), "{json}");
            assert!(json.contains(&format!("[\n    {written}\n  ]")), "{json}");
            assert_eq!(read_again(&theme, "x"), theme, "{format}");
        }
    }

    #[test]
    fn every_file_reads_the_same_once_written() {
        let huge: &[u8] = br#"{"format":18446744073709551616}"#;
        let files: Vec<Vec<u8>> = [
            json!({}),
            json!({ "format": -0.0, "name": null, "author": null, "base": null, "colors": null }),
            json!({ "format": 1e300, "name": "", "author": "", "base": 7, "colors": "x" }),
            json!({ "format": 2.5, "name": { "a": [1] }, "author": 7, "base": "Dark" }),
            json!({ "format": u64::MAX, "name": "\u{202E}Har\nbour ", "author": " alex " }),
            json!({ "name": format!("{} b", "a".repeat(MAX_NAME - 1)), "base": "light" }),
            json!({ "colors": { "window.background": "#f4f1ea", "accent": 7 }, "later": [1] }),
        ]
        .iter()
        .map(|file| serde_json::to_vec(file).unwrap())
        .chain([huge.to_vec()])
        .collect();
        for file in files {
            let theme = Theme::parse(&file, "odd").unwrap();
            let again = read_again(&theme, "odd");
            assert_eq!(again, theme, "{}", String::from_utf8_lossy(&file));
            assert_eq!(again.to_json(), theme.to_json());
        }
    }

    #[test]
    fn a_name_cut_on_a_space_reads_back_the_same() {
        let long = format!("{} b", "a".repeat(MAX_NAME - 1));
        let theme = parse(json!({ "name": long }), "x");
        assert_eq!(theme.name(), "a".repeat(MAX_NAME - 1));
        let again = Theme::parse(theme.to_json().as_bytes(), "x").unwrap();
        assert_eq!(again, theme);
    }

    #[test]
    fn a_file_without_a_base_is_light_when_its_window_is_pale() {
        let base_of = |window: Option<&str>| {
            let file = match window {
                Some(colour) => json!({ "colors": { "window.background": colour } }),
                None => json!({}),
            };
            parse(file, "x").base()
        };
        assert_eq!(base_of(Some("#f4f1ea")), Base::Light);
        assert_eq!(base_of(Some("#101010")), Base::Dark);
        assert_eq!(base_of(Some("#606060")), Base::Dark);
        assert_eq!(base_of(None), Base::Dark);
        let said = json!({ "base": "dark", "colors": { "window.background": "#f4f1ea" } });
        assert_eq!(parse(said, "x").base(), Base::Dark, "a base said is kept");
    }

    #[test]
    fn a_theme_keeps_the_base_it_was_read_with() {
        let file = |base: &Option<Value>, window: &str| {
            let mut file = json!({ "colors": { "window.background": window } });
            if let Some(base) = base {
                file["base"] = base.clone();
            }
            file
        };
        let unreadable = [json!("sepia"), json!("Dark"), json!(null), json!(7)];
        for base in unreadable.into_iter().map(Some).chain([None]) {
            // A dark window made white, and a pale one taken out.
            for (window, was, now) in [
                ("#101010", Base::Dark, Rgba::parse("#ffffff")),
                ("#f4f1ea", Base::Light, None),
            ] {
                let mut theme = parse(file(&base, window), "x");
                assert_eq!(theme.base(), was, "{base:?} {window}");
                theme.set(Key::WindowBackground, now);
                assert_eq!(theme.base(), was);
                let again = read_again(&theme, "x");
                assert_eq!(again.base(), was, "{base:?} {window}");
                assert_eq!(again, theme, "{base:?} {window}");
                let written: Value = serde_json::from_str(&theme.to_json()).unwrap();
                assert_eq!(written["base"], was.id(), "{base:?} {window}");
            }
            // Any other change leaves a base it cannot read as it was.
            let Some(raw) = &base else { continue };
            let mut theme = parse(file(&base, "#101010"), "x");
            theme.set(Key::Accent, Rgba::parse("#3d7fd9"));
            theme.set(Key::Border, None);
            theme.set_name("Harbour");
            let written: Value = serde_json::from_str(&theme.to_json()).unwrap();
            assert_eq!(&written["base"], raw);
            assert_eq!(read_again(&theme, "x"), theme);
        }
        // A base that can be read is the file's whatever the window becomes.
        let mut theme = parse(json!({ "base": "dark" }), "x");
        theme.set(Key::WindowBackground, Rgba::parse("#ffffff"));
        assert_eq!(read_again(&theme, "x").base(), Base::Dark);
    }

    #[test]
    fn a_theme_is_written_in_a_steady_order() {
        assert_eq!(
            Theme::new("Harbour", Base::Dark).to_json(),
            "{\n  \"format\": 1,\n  \"name\": \"Harbour\",\n  \"base\": \"dark\",\n  \"colors\": {}\n}\n"
        );
        let mut theme = Theme::new("Paper", Base::Light);
        theme.set(Key::Accent, Rgba::parse("#3D7FD9"));
        theme.set(Key::WindowBackground, Rgba::parse("#f4f1ea80"));
        theme.set(Key::Border, Rgba::parse("#ccc"));
        theme.set(Key::Border, None);
        assert_eq!(theme.get(Key::Border), None);
        assert_eq!(
            theme.to_json(),
            "{\n  \"format\": 1,\n  \"name\": \"Paper\",\n  \"base\": \"light\",\n  \"colors\": {\n    \"window.background\": \"#f4f1ea80\",\n    \"accent\": \"#3d7fd9\"\n  }\n}\n"
        );

        let file = br##"{"zeta":1,"colors":{"z.later":"#000","accent":"#FFF","a.later":2,
            "foreground":"#000"},"author":"alex","alpha":true,"name":"Harbour","format":1}"##;
        let theme = Theme::parse(file, "x").unwrap();
        let written = theme.to_json();
        assert_eq!(
            written,
            "{\n  \"format\": 1,\n  \"name\": \"Harbour\",\n  \"author\": \"alex\",\n  \"base\": \"dark\",\n  \"colors\": {\n    \"foreground\": \"#000\",\n    \"accent\": \"#FFF\",\n    \"a.later\": 2,\n    \"z.later\": \"#000\"\n  },\n  \"alpha\": true,\n  \"zeta\": 1\n}\n"
        );
        let again = Theme::parse(written.as_bytes(), "x").unwrap();
        assert_eq!(again, theme);
        assert_eq!(again.to_json(), written);
    }

    #[test]
    fn the_kept_file_of_format_1_reads_as_it_did() {
        // crates/core/tests/fixtures/themes/format-1-harbour.json: never edited once it is in git.
        let bytes = include_bytes!("../../tests/fixtures/themes/format-1-harbour.json");
        let theme = Theme::parse(bytes, "format-1-harbour").unwrap();
        assert_eq!(
            (theme.name(), theme.base(), theme.skipped()),
            ("Harbour", Base::Dark, 0)
        );
        assert_eq!(
            theme.get(Key::StatusReadyBackground),
            Rgba::parse("#2f6fdb")
        );
        assert_eq!(theme.author(), Some("alex"));
        assert!(!theme.newer());

        let file: Value = serde_json::from_slice(bytes).unwrap();
        let colors = file["colors"].as_object().unwrap();
        assert_eq!(colors.len(), 12);
        for (id, colour) in colors {
            let key = Key::from_id(id).unwrap_or_else(|| panic!("{id} is not read"));
            let colour = Rgba::parse(colour.as_str().unwrap());
            assert!(colour.is_some(), "{id}");
            assert_eq!(theme.get(key), colour, "{id}");
        }
        let resolved = theme.resolved();
        for &key in Key::ALL {
            let set = theme.get(key);
            assert!(set.is_none() || resolved.get(key) == set, "{}", key.id());
        }
        assert_eq!(resolved.get(Key::MenuBackground), Rgba::parse("#0f1720"));
    }
}
