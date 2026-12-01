//! The themes that come with the app: Slate, Dark and Light. Slate's colours are its bundled
//! file's, read into the app as it is built; Dark and Light set no colour, so each is its side's
//! own look.

use std::sync::LazyLock;

use super::{Base, Resolved, Theme};

/// Slate's file, as it is bundled.
const SLATE: &[u8] = include_bytes!("../../themes/slate.json");

/// Slate's colours, read once.
static SLATE_RESOLVED: LazyLock<Resolved> = LazyLock::new(|| BuiltIn::Slate.theme().resolved());
/// The colours of a theme that sets none.
static PLAIN: LazyLock<Resolved> = LazyLock::new(Resolved::default);

/// A theme that comes with the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BuiltIn {
    Slate,
    Dark,
    Light,
}

impl BuiltIn {
    /// Every built-in theme, in the order they are shown.
    pub const ALL: [BuiltIn; 3] = [BuiltIn::Slate, BuiltIn::Dark, BuiltIn::Light];

    /// The side the theme is for.
    pub fn base(self) -> Base {
        match self {
            BuiltIn::Slate | BuiltIn::Dark => Base::Dark,
            BuiltIn::Light => Base::Light,
        }
    }

    /// The theme's name, as it is shown.
    pub fn name(self) -> &'static str {
        match self {
            BuiltIn::Slate => "Slate",
            BuiltIn::Dark => "Dark",
            BuiltIn::Light => "Light",
        }
    }

    /// The theme's name in the settings file, and a stem no theme's file may have.
    pub fn id(self) -> &'static str {
        match self {
            BuiltIn::Slate => "slate",
            BuiltIn::Dark => "dark",
            BuiltIn::Light => "light",
        }
    }

    /// The theme a side wears when no other is chosen: Slate when dark, Light when light.
    pub fn default_for(base: Base) -> BuiltIn {
        match base {
            Base::Dark => BuiltIn::Slate,
            Base::Light => BuiltIn::Light,
        }
    }

    /// The theme as a file would hold it: Slate's bundled file, or for Dark and Light a theme
    /// that sets no colour.
    pub fn theme(self) -> Theme {
        match self {
            // The bundled file is part of the build, and a test reads it whole, so it parses.
            BuiltIn::Slate => {
                Theme::parse(SLATE, self.id()).expect("Slate's bundled file is a theme")
            }
            BuiltIn::Dark | BuiltIn::Light => Theme::new(self.name(), self.base()),
        }
    }

    /// Every key's colour in the theme, worked out once and kept.
    pub fn resolved(self) -> &'static Resolved {
        match self {
            BuiltIn::Slate => &SLATE_RESOLVED,
            BuiltIn::Dark | BuiltIn::Light => &PLAIN,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::color::Rgba;
    use super::super::keys::Key;
    use super::*;

    #[test]
    fn slate_is_read_whole_from_its_bundled_file() {
        let slate = BuiltIn::Slate.theme();
        assert_eq!(slate.name(), "Slate");
        assert_eq!(slate.base(), Base::Dark);
        assert!(!slate.newer());
        assert_eq!(slate.skipped(), 0);
        // Every colour but the typed text, which follows Text, so a copy follows a changed Text.
        for &key in Key::ALL {
            if key != Key::InputForeground {
                assert!(slate.get(key).is_some(), "{key:?}");
            }
        }
        assert_eq!(slate.get(Key::InputForeground), None);
        assert_eq!(
            BuiltIn::Slate.resolved().get(Key::InputForeground),
            slate.get(Key::Foreground)
        );
        assert_eq!(BuiltIn::Slate.resolved(), &slate.resolved());
        assert_eq!(
            slate.get(Key::WindowBackground),
            Some(Rgba::parse("#1a212c").unwrap())
        );
    }

    #[test]
    fn the_built_in_themes_in_order_with_their_bases_and_names() {
        let seen: Vec<_> = BuiltIn::ALL
            .iter()
            .map(|b| (b.id(), b.name(), b.base()))
            .collect();
        assert_eq!(
            seen,
            [
                ("slate", "Slate", Base::Dark),
                ("dark", "Dark", Base::Dark),
                ("light", "Light", Base::Light),
            ]
        );
        assert_eq!(BuiltIn::default_for(Base::Dark), BuiltIn::Slate);
        assert_eq!(BuiltIn::default_for(Base::Light), BuiltIn::Light);
        assert_eq!(BuiltIn::Dark.resolved(), &Resolved::default());
        assert_eq!(BuiltIn::Dark.theme(), Theme::new("Dark", Base::Dark));
    }
}
