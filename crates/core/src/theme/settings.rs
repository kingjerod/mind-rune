//! How the app looks, as its settings file holds it: the mode, the theme of each side, the
//! fonts and the size of text. And the rule that names a theme's file in the themes folder.
//!
//! The settings file can be edited by hand, so reading it never fails: a field that cannot be
//! read takes its default.

use mr_agent::plain_text;
use serde_json::{Value, json};

/// The size of text, in points, when none is chosen.
pub const TEXT_SIZE: f32 = 13.0;
/// The smallest and the largest size of text the window is tested at.
pub const TEXT_SIZES: (f32, f32) = (12.0, 16.0);
/// The most characters kept of a font's name.
pub const MAX_FONT: usize = 60;
/// The most characters of a theme's file stem.
const MAX_STEM: usize = 40;
/// The stems of the built-in themes, which no theme's file may have.
pub const RESERVED_STEMS: [&str; 3] = ["dark", "light", "slate"];
/// The last number tried after a taken stem. A folder of themes holds far fewer files, so a
/// free stem is found long before; the search ends here whatever `taken` says.
const LAST_TRY: u32 = 9999;

/// Which side the window wears: the system's, or one always.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    System,
    Light,
    Dark,
}

impl Mode {
    fn id(self) -> &'static str {
        match self {
            Mode::System => "system",
            Mode::Light => "light",
            Mode::Dark => "dark",
        }
    }
}

/// How the app looks, as the user chose.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub mode: Mode,
    /// The file stem of the theme worn when light. None is the built-in Light.
    pub light: Option<String>,
    /// The file stem of the theme worn when dark. None is the built-in Slate, and `"dark"` is
    /// the plain built-in Dark.
    pub dark: Option<String>,
    /// The family of the text. None is the app's own.
    pub text_font: Option<String>,
    /// The family of code. None is the app's own.
    pub code_font: Option<String>,
    /// A whole number within [`TEXT_SIZES`].
    pub text_size: f32,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            mode: Mode::System,
            light: None,
            dark: None,
            text_font: None,
            code_font: None,
            text_size: TEXT_SIZE,
        }
    }
}

impl Settings {
    /// Reads the settings from their entry in the settings file. Whatever it holds, this
    /// gives settings: a field that cannot be read is its default.
    pub fn from_value(value: &Value) -> Settings {
        let text = |field: &str| value.get(field).and_then(Value::as_str);
        let stem = |field: &str, built_in: Option<&str>| {
            text(field)
                .filter(|&stem| is_file_stem(stem) || Some(stem) == built_in)
                .map(str::to_owned)
        };
        let mode = match text("mode") {
            Some("light") => Mode::Light,
            Some("dark") => Mode::Dark,
            _ => Mode::System,
        };
        Settings {
            mode,
            light: stem("light", None),
            dark: stem("dark", Some("dark")),
            text_font: text("text_font").and_then(font_name),
            code_font: text("code_font").and_then(font_name),
            text_size: value
                .get("text_size")
                .and_then(Value::as_f64)
                .map_or(TEXT_SIZE, held_size),
        }
    }

    /// The settings as their entry in the settings file, with `null` for none and the size
    /// as a whole number.
    pub fn to_value(&self) -> Value {
        json!({
            "mode": self.mode.id(),
            "light": self.light,
            "dark": self.dark,
            "text_font": self.text_font,
            "code_font": self.code_font,
            // A whole number from 12 to 16, so the cast is exact.
            "text_size": held_size(f64::from(self.text_size)) as u32,
        })
    }

    /// Whether the window is dark now: as the mode says, or as the system is.
    pub fn dark_now(&self, system_dark: bool) -> bool {
        match self.mode {
            Mode::System => system_dark,
            Mode::Light => false,
            Mode::Dark => true,
        }
    }
}

/// A size of text rounded to a whole number and held within [`TEXT_SIZES`]. A size that is no
/// number at all is [`TEXT_SIZE`].
pub fn held_size(size: f64) -> f32 {
    if size.is_nan() {
        return TEXT_SIZE;
    }
    let (small, large) = TEXT_SIZES;
    size.round().clamp(f64::from(small), f64::from(large)) as f32
}

/// A font's name as typed, made one plain name: plain text cut to [`MAX_FONT`], with no quote
/// and no comma that could make it a list of fonts. None when nothing is left.
pub fn font_name(typed: &str) -> Option<String> {
    let bare: String = typed
        .chars()
        .filter(|&c| c != '"' && c != '\'')
        .map(|c| if c == ',' { ' ' } else { c })
        .collect();
    let name = plain_text(&bare, MAX_FONT);
    let name = name.trim_end();
    (!name.is_empty()).then(|| name.to_owned())
}

/// Whether `stem` is one the app could have named a theme's file: 1 to 40 of `a` to `z`, `0`
/// to `9` and `-`, and none of [`RESERVED_STEMS`], the built-in themes' own.
pub fn is_file_stem(stem: &str) -> bool {
    (1..=MAX_STEM).contains(&stem.len())
        && stem
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !RESERVED_STEMS.contains(&stem)
}

/// The file stem for a theme named `name`, made of safe characters only and not `taken`: the
/// name lower-cased, each run of other characters than `a` to `z` and `0` to `9` made one `-`,
/// cut to 40. While a stem is taken, `-2`, `-3` and so on are tried after it. If every one up to
/// `-9999` is taken, that last one is given all the same, so the caller must not overwrite.
pub fn file_stem(name: &str, taken: impl Fn(&str) -> bool) -> String {
    let mut stem = String::new();
    for c in name.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            stem.push(c);
        } else if !stem.is_empty() && !stem.ends_with('-') {
            stem.push('-');
        }
        if stem.len() > MAX_STEM {
            break;
        }
    }
    let mut stem = cut(&stem, MAX_STEM).to_owned();
    if stem.is_empty() {
        stem = "theme".to_owned();
    } else if RESERVED_STEMS.contains(&stem.as_str()) {
        stem.push_str("-theme");
    }
    if !taken(&stem) {
        return stem;
    }
    let numbered = |n: u32| {
        let after = format!("-{n}");
        format!("{}{after}", cut(&stem, MAX_STEM - after.len()))
    };
    (2..LAST_TRY)
        .map(numbered)
        .find(|stem| !taken(stem))
        .unwrap_or_else(|| numbered(LAST_TRY))
}

/// A stem of ASCII cut to `max` characters, with no `-` left at its end.
fn cut(stem: &str, max: usize) -> &str {
    stem[..stem.len().min(max)].trim_end_matches('-')
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn settings_survive_any_value() {
        for value in [
            json!(null),
            json!([1]),
            json!({"mode": 7, "light": "../x", "dark": {"a": 1}, "text_size": "big", "text_font": 3}),
        ] {
            assert_eq!(Settings::from_value(&value), Settings::default());
        }
        let kept = Settings {
            mode: Mode::Dark,
            dark: Some("harbour".into()),
            text_font: Some("Atkinson Hyperlegible".into()),
            text_size: 15.0,
            ..Settings::default()
        };
        assert_eq!(Settings::from_value(&kept.to_value()), kept);
        assert_eq!(
            Settings::from_value(&json!({"text_size": 40})).text_size,
            16.0
        );
        assert_eq!(
            Settings::from_value(&json!({"text_size": 13.4})).text_size,
            13.0
        );
    }

    #[test]
    fn settings_are_written_as_the_file_holds_them() {
        assert_eq!(
            Settings::default().to_value(),
            json!({"mode": "system", "light": null, "dark": null, "text_font": null,
                "code_font": null, "text_size": 13})
        );
        assert_eq!(
            serde_json::to_string(&Settings::default().to_value()["text_size"]).unwrap(),
            "13"
        );
        let every = Settings {
            mode: Mode::Light,
            light: Some("paper".into()),
            dark: Some("harbour-2".into()),
            text_font: Some("Fira Sans".into()),
            code_font: Some("Fira Code".into()),
            text_size: 12.0,
        };
        assert_eq!(
            every.to_value(),
            json!({"mode": "light", "light": "paper", "dark": "harbour-2",
                "text_font": "Fira Sans", "code_font": "Fira Code", "text_size": 12})
        );
        assert_eq!(Settings::from_value(&every.to_value()), every);
        let odd = Settings {
            text_size: f32::NAN,
            ..Settings::default()
        };
        assert_eq!(odd.to_value()["text_size"], 13);
    }

    #[test]
    fn no_value_makes_settings_panic() {
        for (size, held) in [
            (json!(1e300), 16.0),
            (json!(-1e300), 12.0),
            (json!(-5), 12.0),
            (json!(0), 12.0),
            (json!(u64::MAX), 16.0),
            (json!(i64::MIN), 12.0),
            (json!(12.5), 13.0),
            (json!(15.49), 15.0),
            (json!(null), 13.0),
            (json!("14"), 13.0),
        ] {
            let value = json!({ "text_size": size });
            assert_eq!(Settings::from_value(&value).text_size, held, "{size}");
        }
        let megabyte = "a".repeat(1 << 20);
        let value = json!({ "light": megabyte, "text_font": megabyte, "mode": megabyte });
        let settings = Settings::from_value(&value);
        assert_eq!(settings.light, None);
        assert_eq!(settings.text_font, Some("a".repeat(MAX_FONT)));
        assert_eq!(settings.mode, Mode::System);
        for mode in ["Dark", "LIGHT", " dark", ""] {
            assert_eq!(
                Settings::from_value(&json!({ "mode": mode })).mode,
                Mode::System
            );
        }
        let value = json!({"light": "dark", "dark": "light", "code_font": "\u{202E}\n "});
        let settings = Settings::from_value(&value);
        assert_eq!(
            (settings.light, settings.dark, settings.code_font),
            (None, None, None)
        );
    }

    #[test]
    fn the_mode_decides_before_the_system() {
        let with = |mode| Settings {
            mode,
            ..Settings::default()
        };
        assert!(with(Mode::System).dark_now(true));
        assert!(!with(Mode::System).dark_now(false));
        for system_dark in [false, true] {
            assert!(!with(Mode::Light).dark_now(system_dark));
            assert!(with(Mode::Dark).dark_now(system_dark));
        }
        assert_eq!(Settings::default().mode, Mode::System);
    }

    #[test]
    fn a_file_stem_is_safe_and_free() {
        // Review Focus 3
        let none = |_: &str| false;
        assert_eq!(file_stem("Harbour Lights!", none), "harbour-lights");
        assert_eq!(file_stem("../../etc/passwd", none), "etc-passwd");
        assert_eq!(file_stem("Ünïcode ☃", none), "n-code");
        assert_eq!(file_stem("", none), "theme");
        assert_eq!(file_stem("Dark", none), "dark-theme");
        assert_eq!(file_stem(&"a".repeat(500), none).len(), 40);
        assert_eq!(
            file_stem("Harbour", |s| s == "harbour" || s == "harbour-2"),
            "harbour-3"
        );
        for name in [
            "Harbour Lights!",
            "../../etc/passwd",
            "Ünïcode ☃",
            "",
            "Dark",
        ] {
            assert!(is_file_stem(&file_stem(name, none)), "{name}");
        }
        let long = file_stem(&"a".repeat(500), none);
        assert!(is_file_stem(&long));
        let two = file_stem("Harbour", |s| s == "harbour" || s == "harbour-2");
        assert!(is_file_stem(&two));

        let taken = |s: &str| s == long;
        let next = file_stem(&"a".repeat(500), taken);
        assert_eq!(next, format!("{}-2", "a".repeat(38)));
        assert!(is_file_stem(&next));
        for name in ["light", "...", "☃☃", "a--b", "-a-", "LIGHT"] {
            let stem = file_stem(name, none);
            assert!(is_file_stem(&stem), "{name} gave {stem}");
        }
        assert_eq!(file_stem("light", none), "light-theme");
        assert_eq!(file_stem("☃☃", none), "theme");
        assert_eq!(file_stem("a--b", none), "a-b");

        // A cut that lands on a `-` leaves none at the end.
        let cut = file_stem(&format!("{} b", "a".repeat(39)), none);
        assert_eq!(cut, "a".repeat(39));
        assert!(is_file_stem(&cut));

        // Every candidate taken: the search still ends, with a stem of at most 40.
        for name in ["Harbour", &"a".repeat(500), ""] {
            let stem = file_stem(name, |_| true);
            assert!(is_file_stem(&stem), "{stem}");
            assert!(stem.ends_with(&format!("-{LAST_TRY}")), "{stem}");
        }
        let megabyte = "Harbour ".repeat(1 << 17);
        let stem = file_stem(&megabyte, none);
        assert!(is_file_stem(&stem) && stem.starts_with("harbour-harbour"));
    }

    #[test]
    fn a_file_stem_is_checked_as_the_app_makes_them() {
        for refused in [
            "dark".to_owned(),
            "light".to_owned(),
            String::new(),
            "a".repeat(41),
            "Harbour".to_owned(),
            "../x".to_owned(),
            "harbour.json".to_owned(),
            "ünïcode".to_owned(),
            "a b".to_owned(),
            "a".repeat(1 << 20),
        ] {
            assert!(!is_file_stem(&refused), "{refused}");
        }
        for kept in ["harbour-2", "dark-theme", "theme", "a", &"a".repeat(40)] {
            assert!(is_file_stem(kept), "{kept}");
        }
    }

    #[test]
    fn slate_is_a_stem_no_theme_file_can_have() {
        assert!(!is_file_stem("slate"));
        assert!(is_file_stem("slate-2"));
        assert_eq!(file_stem("Slate", |_| false), "slate-theme");
        assert_eq!(file_stem("Dark", |_| false), "dark-theme");
    }

    #[test]
    fn the_dark_side_may_name_plain_dark_and_nothing_else_built_in() {
        let read = |v: serde_json::Value| Settings::from_value(&v);
        assert_eq!(read(json!({"dark": "dark"})).dark.as_deref(), Some("dark"));
        for dropped in ["slate", "light"] {
            assert_eq!(read(json!({"dark": dropped})).dark, None, "{dropped}");
        }
        for dropped in ["dark", "light", "slate"] {
            assert_eq!(read(json!({"light": dropped})).light, None, "{dropped}");
        }
        let plain_dark = read(json!({"dark": "dark"}));
        assert_eq!(Settings::from_value(&plain_dark.to_value()), plain_dark);
    }

    #[test]
    fn a_font_name_is_one_plain_name() {
        assert_eq!(font_name("  Fira Sans "), Some("Fira Sans".to_owned()));
        assert_eq!(font_name("A, B"), Some("A B".to_owned()));
        assert_eq!(font_name("A,B"), Some("A B".to_owned()));
        assert_eq!(font_name("\"X\""), Some("X".to_owned()));
        assert_eq!(font_name("'X'"), Some("X".to_owned()));
        assert_eq!(font_name(""), None);
        assert_eq!(font_name("  "), None);
        assert_eq!(font_name(", \"' "), None);
        assert_eq!(
            font_name("\u{202E}Fira\nSans\u{200B}"),
            Some("Fira Sans".to_owned())
        );
        let cut = font_name(&"b".repeat(200)).unwrap();
        assert_eq!(cut.chars().count(), MAX_FONT);
        assert_eq!(cut, "b".repeat(MAX_FONT));
        // A cut that lands after a space leaves none at the end.
        let spaced = format!("{} b", "a".repeat(MAX_FONT - 1));
        assert_eq!(font_name(&spaced), Some("a".repeat(MAX_FONT - 1)));
        assert_eq!(
            font_name(&"é".repeat(200)).map(|f| f.chars().count()),
            Some(MAX_FONT)
        );
    }
}
