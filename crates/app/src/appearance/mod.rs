//! How the app looks, as the user chose: the appearance settings, kept in their own entry of
//! the settings file, the user's themes, read from the themes folder, and which look the window
//! wears now.

pub mod fonts;
pub mod shared;
pub mod store;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use mr_core::theme::color::{Hsv, Rgba};
use mr_core::theme::keys::Key;
use mr_core::theme::{
    Base, BuiltIn, MAX_NAME, Mode, Settings, Theme, ThemeError, file_stem, font_name, held_size,
};
use rune::prefs::Prefs;
use rune::{TextEdit, Tx};
use serde_json::Value;

use crate::theme::{self, Look};

/// The settings key the appearance settings are kept under.
pub const SETTINGS_KEY: &str = "appearance";

/// The most themes read from the folder.
pub const MAX_THEMES: usize = 200;

/// How long after its last change a theme is written, in seconds: a colour dragged through
/// many values is written once.
pub const WRITE_AFTER: f64 = 0.3;

/// A theme by what names it: a built-in one by which it is, a user's by its file stem.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Choice {
    BuiltIn(BuiltIn),
    User(String),
}

/// A font the user chooses: the one of text or the one of code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Font {
    Text,
    Code,
}

impl Font {
    /// Both, in the order the screen shows them.
    pub const ALL: [Font; 2] = [Font::Text, Font::Code];
}

/// A theme of the user's, with the stem of its file.
#[derive(Clone, Debug, PartialEq)]
pub struct Stored {
    pub stem: String,
    pub theme: Theme,
}

/// The Appearance screen, while it is open.
#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    /// The theme chosen in the screen's list: the window wears it.
    pub selected: Choice,
    /// The name being typed for `selected`, while it is renamed.
    pub renaming: Option<TextEdit>,
    /// The question whether to delete `selected` shows.
    pub delete_ask: bool,
    /// The element of the theme chosen whose colour picker is open.
    pub picker: Option<Key>,
    /// The colour the picker shows, as it moved it last: its hue is kept through a grey or
    /// black, which have none of their own.
    pub picked: Hsv,
    /// Where the top of the screen's content was first laid out while the picker is open, in
    /// window points: once it moves, as when the screen scrolls, the picker shuts.
    pub picker_at: Option<[f32; 2]>,
    /// The element whose colour is being typed, with what is typed.
    pub typing: Option<(Key, TextEdit)>,
    /// The theme chosen as it was when the typing of `typing` began: what a put-back restores.
    pub before_typing: Option<Before>,
    /// The side whose theme picker ("When light", "When dark") has its list open.
    pub side_list: Option<Base>,
    /// The key of an element of the screen to bring near the top of its scroll, once, as the
    /// screen is next laid out: what a scene asks for to show a part further down.
    pub reveal: Option<String>,
}

impl Screen {
    /// The screen with `selected` chosen in its list and nothing else going on.
    pub fn new(selected: Choice) -> Screen {
        Screen {
            selected,
            renaming: None,
            delete_ask: false,
            picker: None,
            picked: Hsv::default(),
            picker_at: None,
            typing: None,
            before_typing: None,
            side_list: None,
            reveal: None,
        }
    }
}

/// A user's theme as it was when the typing of one of its colours began.
#[derive(Clone, Debug, PartialEq)]
pub struct Before {
    /// The theme, values this version cannot read with it.
    theme: Theme,
    /// How it waited to be written then, if it did.
    waiting: Option<Wait>,
    /// What the field showed then.
    shown: String,
}

/// A state that holds the appearance data for the turn: the main window's, the Appearance window's.
pub trait Host {
    /// The appearance, and the settings file it is written into.
    fn parts(&mut self) -> (&mut Appearance, &mut Prefs);
    /// The appearance, to read.
    fn appearance(&self) -> &Appearance;
}

/// The appearance settings and the user's themes.
pub struct Appearance {
    pub settings: Settings,
    /// The user's themes, in the order of their names without regard to case, then of their
    /// stems.
    pub themes: Vec<Stored>,
    /// The files of the folder beyond [`MAX_THEMES`], which were not read.
    pub left_out: usize,
    pub screen: Option<Screen>,
    /// The launch asked for the built-in themes (`--default-theme`): they are worn whatever the
    /// settings say, which are left as they are, until a theme is chosen for a side
    /// ([`Appearance::use_theme`]).
    default_theme: bool,
    /// The line the screen shows: what the last write, delete, import or export that failed
    /// said. The screen's next action, and opening the screen, take away what an action said
    /// ([`Appearance::clear_problem`]); what a failed write said stays for as long as a theme
    /// whose write failed still waits ([`Appearance::unsaved`]).
    pub problem: Option<String>,
    /// The themes whose last write failed and that still wait, by stem, each with the number
    /// of its failure and what it said: the line says what the latest of them said.
    unsaved: BTreeMap<String, (u64, String)>,
    /// How many writes have failed in this run: what numbers the failures in `unsaved`.
    failures: u64,
    /// Claude Code's folder, where no theme is ever exported ([`Appearance::export`]): only its
    /// path, which is never looked into.
    pub claude_dir: Option<PathBuf>,
    /// The themes folder. None when the settings are kept in memory: then nothing is written.
    dir: Option<PathBuf>,
    /// What a key typed for a name field that is gone edits: nothing reads it.
    spare: TextEdit,
    /// The stems of the themes changed and not written yet.
    waiting: BTreeMap<String, Wait>,
    /// The stems of the themes whose file is not made yet: it is only ever made as a new file,
    /// so it never replaces one that came there meanwhile.
    unmade: BTreeSet<String>,
    /// The look the window wears, once one was asked for ([`Appearance::look`]). In a cell, as
    /// the view reads the appearance and does not change it.
    wearing: RefCell<Option<Wearing>>,
    /// This is what a window's state holds while the data is elsewhere ([`Appearance::stand_in`]).
    stand_in: bool,
}

/// The look the window wears, and what decided it: it is made again only when one of them
/// changes.
struct Wearing {
    base: Base,
    /// The built-in theme worn; None for a user's.
    built_in: Option<BuiltIn>,
    /// The user's theme laid over the base; None for a built-in one.
    theme: Option<Theme>,
    text_size: f32,
    look: Arc<Look>,
}

/// How a theme waits to be written.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Wait {
    /// The time of the first [`Appearance::write_due`] after its last change.
    since: Option<f64>,
    /// Its last write failed: it is tried again at its next change, or by
    /// [`Appearance::write_all`], not by every poll.
    failed: bool,
}

impl Appearance {
    /// The settings kept in `prefs`, and the themes of the folder beside them. Settings that
    /// cannot be read are the defaults; with `default_theme` the built-in themes are worn.
    pub fn open(prefs: &Prefs, default_theme: bool) -> Appearance {
        let settings = settings(prefs);
        let dir = store::folder(prefs);
        let (mut themes, left_out) = dir.as_deref().map(store::read_folder).unwrap_or_default();
        in_order(&mut themes);
        Appearance {
            settings,
            themes,
            left_out,
            default_theme,
            claude_dir: claude_folder(),
            dir,
            stand_in: false,
            ..Appearance::stand_in()
        }
    }

    /// What a window's state holds while the data is in another window's state or in the slot
    /// between turns (`shared`): no themes, the default settings, no folder, so nothing done to
    /// it by mistake writes a file. It reads nothing and costs next to nothing.
    pub fn stand_in() -> Appearance {
        Appearance {
            settings: Settings::default(),
            themes: Vec::new(),
            left_out: 0,
            screen: None,
            default_theme: false,
            problem: None,
            unsaved: BTreeMap::new(),
            failures: 0,
            claude_dir: None,
            dir: None,
            spare: TextEdit::new(""),
            waiting: BTreeMap::new(),
            unmade: BTreeSet::new(),
            wearing: RefCell::new(None),
            stand_in: true,
        }
    }

    /// Whether this is a stand-in ([`Appearance::stand_in`]), not the data.
    pub fn is_stand_in(&self) -> bool {
        self.stand_in
    }

    /// Opens the Appearance screen, with the theme the window wears on the side the mode shows
    /// now chosen in its list. What waits is written first and the folder read again, so a file
    /// put there by hand shows up ([`Appearance::read_again`]). What the last action said is
    /// gone; a failed write that is still so is still said.
    pub fn open_screen(host: &mut impl Host, system_dark: bool) {
        Appearance::write_all(host);
        let appearance = host.parts().0;
        appearance.clear_problem();
        appearance.read_again();
        let selected = appearance.worn(appearance.settings.dark_now(system_dark));
        appearance.screen = Some(Screen::new(selected));
    }

    /// Shuts the Appearance screen, keeping a name and a colour being typed, and writes what
    /// waits. The window wears the themes in use again.
    pub fn close_screen(host: &mut impl Host) {
        Appearance::end_rename(host, true);
        Appearance::end_typing(host, true);
        host.parts().0.screen = None;
        Appearance::write_all(host);
    }

    /// Ends the rename going on in the screen, if any: with `keep`, the theme chosen takes the
    /// name typed ([`Appearance::rename`]).
    pub fn end_rename(host: &mut impl Host, keep: bool) {
        let Some(screen) = &mut host.parts().0.screen else {
            return;
        };
        let Some(edit) = screen.renaming.take() else {
            return;
        };
        if let (true, Choice::User(stem)) = (keep, screen.selected.clone()) {
            Appearance::rename(host, &stem, &edit.text);
        }
    }

    /// The name being typed in the screen, for its field to edit; a spare one when none is, so
    /// a key that comes after the field is gone changes nothing.
    pub fn name_edit(&mut self) -> &mut TextEdit {
        match &mut self.screen {
            Some(Screen {
                renaming: Some(edit),
                ..
            }) => edit,
            _ => &mut self.spare,
        }
    }

    /// Starts the typing of the colour of `key` in the theme chosen in the screen, a user's, in
    /// a field that shows `shown`, all of it selected. A colour being typed for another
    /// element ends first, kept. The theme as it is now is kept, for a put-back.
    pub fn begin_typing(host: &mut impl Host, key: Key, shown: &str) {
        Appearance::end_typing(host, true);
        let appearance = host.parts().0;
        let Some(screen) = &appearance.screen else {
            return;
        };
        let Choice::User(stem) = &screen.selected else {
            return;
        };
        let Some(stored) = appearance.stored(stem) else {
            return;
        };
        let before = Before {
            theme: stored.theme.clone(),
            waiting: appearance.waiting.get(stem).copied(),
            shown: shown.to_owned(),
        };
        let mut edit = TextEdit::new(shown);
        edit.anchor = 0;
        edit.focused = true;
        if let Some(screen) = &mut appearance.screen {
            screen.typing = Some((key, edit));
            screen.before_typing = Some(before);
        }
    }

    /// The colour being typed in the screen, for its field to edit; a spare one when none is,
    /// so a key that comes after the field is gone changes nothing.
    pub fn color_edit(&mut self) -> &mut TextEdit {
        match &mut self.screen {
            Some(Screen {
                typing: Some((_, edit)),
                ..
            }) => edit,
            _ => &mut self.spare,
        }
    }

    /// After each edit of the colour being typed: once its text is a colour in a long shape,
    /// `#rrggbb` or `#rrggbbaa`, the theme chosen takes it. A short shape waits for the typing
    /// to end, so nothing shows a colour typed by halves.
    pub fn typed(host: &mut impl Host) {
        let Some(screen) = &host.appearance().screen else {
            return;
        };
        let (Some((key, edit)), Choice::User(stem)) = (&screen.typing, &screen.selected) else {
            return;
        };
        let long = matches!(edit.text.len(), 7 | 9);
        if let Some(colour) = Rgba::parse(&edit.text).filter(|_| long) {
            let (key, stem) = (*key, stem.clone());
            Appearance::set_color(host, &stem, key, Some(colour));
        }
    }

    /// Ends the typing of a colour going on in the screen, if any. With `keep` the text as it
    /// stands decides: a colour in any shape is set, and is written a moment later; a text that
    /// is no colour, or the one the field showed when the typing began, puts the theme back as
    /// it was. Without `keep` the theme is put back. A theme put back is whole again, values
    /// this version cannot read with it, and waits to be written as it did before, if it did.
    pub fn end_typing(host: &mut impl Host, keep: bool) {
        let appearance = host.parts().0;
        let Some(screen) = &mut appearance.screen else {
            return;
        };
        let Some((key, edit)) = screen.typing.take() else {
            return;
        };
        let before = screen.before_typing.take();
        let Choice::User(stem) = screen.selected.clone() else {
            return;
        };
        let changed = before
            .as_ref()
            .is_none_or(|before| edit.text != before.shown);
        match Rgba::parse(&edit.text).filter(|_| keep && changed) {
            Some(colour) => Appearance::set_color(host, &stem, key, Some(colour)),
            None => {
                let Some(before) = before else {
                    return;
                };
                if let Some(stored) = appearance.stored_mut(&stem) {
                    stored.theme = before.theme;
                }
                match before.waiting {
                    Some(wait) => appearance.waiting.insert(stem, wait),
                    None => appearance.waiting.remove(&stem),
                };
            }
        }
    }

    /// Opens the colour picker of `key` in the theme chosen in the screen, a user's, on the
    /// colour the window draws for it, set or not; a colour being typed ends first, kept. On a
    /// grey the picker keeps the hue it had last. A built-in theme's opens none.
    pub fn open_picker(host: &mut impl Host, key: Key) {
        Appearance::end_typing(host, true);
        let appearance = host.parts().0;
        let Some(screen) = &appearance.screen else {
            return;
        };
        if !matches!(screen.selected, Choice::User(_)) {
            return;
        }
        let mut picked = appearance.drawn(key).to_hsv();
        if let Some(screen) = &mut appearance.screen {
            if picked.s <= 0.0 {
                picked.h = screen.picked.h;
            }
            screen.picker = Some(key);
            screen.picked = picked;
            screen.picker_at = None;
        }
    }

    /// Shuts the colour picker, if it is open; what it set stays.
    pub fn close_picker(&mut self) {
        if let Some(screen) = &mut self.screen {
            screen.picker = None;
            screen.picker_at = None;
        }
    }

    /// Moves the open picker to `picked`, each part held within its range, and gives its
    /// element that colour in the theme chosen, always solid, whatever the theme held for it:
    /// what is picked is what is drawn. A see-through colour is set only by typing it in the
    /// row's field. The theme is written a moment after the last move, as after any change.
    pub fn pick(host: &mut impl Host, picked: Hsv) {
        let appearance = host.parts().0;
        let Some(screen) = &appearance.screen else {
            return;
        };
        let (Some(key), Choice::User(stem)) = (screen.picker, screen.selected.clone()) else {
            return;
        };
        let share = |x: f32| if x.is_nan() { 0.0 } else { x.clamp(0.0, 1.0) };
        let picked = Hsv {
            h: if picked.h.is_nan() {
                0.0
            } else {
                picked.h.clamp(0.0, 360.0)
            },
            s: share(picked.s),
            v: share(picked.v),
        };
        if let Some(screen) = &mut appearance.screen {
            screen.picked = picked;
        }
        Appearance::set_color(host, &stem, key, Some(Rgba::from_hsv(picked, 255)));
    }

    /// The colour the window draws for `key` in the look it wears now: while the screen is
    /// open, the theme chosen in it.
    fn drawn(&self, key: Key) -> Rgba {
        theme::drawn(&self.look(true), key)
    }

    /// The stem of the theme whose colour is being typed in the screen: it is not written
    /// until the typing ends.
    fn typed_stem(&self) -> Option<&str> {
        let screen = self
            .screen
            .as_ref()
            .filter(|screen| screen.typing.is_some())?;
        match &screen.selected {
            Choice::User(stem) => Some(stem),
            Choice::BuiltIn(_) => None,
        }
    }

    /// Reads the themes folder again. A theme that waits to be written, whose last write
    /// failed or whose file is not made yet, is kept as it is in memory, so no change is lost;
    /// the rest are what the folder holds now. Without a folder nothing changes.
    fn read_again(&mut self) {
        let Some(dir) = &self.dir else {
            return;
        };
        let (mut themes, left_out) = store::read_folder(dir);
        let (waiting, unmade) = (&self.waiting, &self.unmade);
        let kept = |stem: &str| waiting.contains_key(stem) || unmade.contains(stem);
        themes.retain(|stored| !kept(&stored.stem));
        let old = std::mem::take(&mut self.themes);
        themes.extend(old.into_iter().filter(|stored| kept(&stored.stem)));
        in_order(&mut themes);
        self.themes = themes;
        self.left_out = left_out;
    }

    /// The theme the window wears on the dark side, or the light one, while the screen is shut:
    /// the one in use, or with `--default-theme` the side's default built-in one, Slate when
    /// dark and Light when light.
    pub fn worn(&self, dark: bool) -> Choice {
        if self.default_theme {
            Choice::BuiltIn(BuiltIn::default_for(side_base(dark)))
        } else {
            self.in_use(dark)
        }
    }

    /// The theme in use on the dark side, or the light one: the built-in theme of that side
    /// the settings name by its id (`dark` for plain Dark), or the user's theme they name by
    /// its stem; else the side's default built-in theme, Slate when dark and Light when light,
    /// as when the settings name none, or a theme that is not loaded or is of the other side's
    /// base. The setting itself is left as it is, so a file that comes back is worn again.
    pub fn in_use(&self, dark: bool) -> Choice {
        let named = if dark {
            self.settings.dark.as_deref()
        } else {
            self.settings.light.as_deref()
        };
        let base = side_base(dark);
        let built_in = BuiltIn::ALL
            .into_iter()
            .find(|b| b.base() == base && named == Some(b.id()));
        if let Some(built_in) = built_in {
            return Choice::BuiltIn(built_in);
        }
        named
            .and_then(|stem| self.stored(stem))
            .filter(|stored| stored.theme.base() == base)
            .map_or(Choice::BuiltIn(BuiltIn::default_for(base)), |stored| {
                Choice::User(stored.stem.clone())
            })
    }

    /// The user's theme `choice` names; none for a built-in one, and for a stem no theme has.
    pub fn theme(&self, choice: &Choice) -> Option<&Theme> {
        match choice {
            Choice::BuiltIn(_) => None,
            Choice::User(stem) => self.stored(stem).map(|stored| &stored.theme),
        }
    }

    /// The base of the theme `choice` names: Dark for a stem no theme has.
    pub fn base_of(&self, choice: &Choice) -> Base {
        match choice {
            Choice::BuiltIn(built_in) => built_in.base(),
            Choice::User(_) => self.theme(choice).map_or(Base::Dark, Theme::base),
        }
    }

    /// The look the window wears now, while the system is dark or not. While the screen is
    /// open, the theme chosen in it; else the theme in use on the side the mode shows, or with
    /// `--default-theme` the side's default built-in one. A built-in theme's colours, or a
    /// user's, are laid over the plain look of its base; a stem no theme has is worn as Slate,
    /// the default of Dark. Its text is of the size the settings hold. The look worn
    /// last is kept, and given again while its base, its theme and its size are the same; the
    /// theme is resolved only when one of them changed.
    pub fn look(&self, system_dark: bool) -> Arc<Look> {
        let choice = match &self.screen {
            Some(screen) => screen.selected.clone(),
            None => self.worn(self.settings.dark_now(system_dark)),
        };
        let size = self.text_size();
        let chosen = self.theme(&choice);
        let base = chosen.map_or_else(|| self.base_of(&choice), Theme::base);
        let built_in = match &choice {
            Choice::BuiltIn(built_in) => Some(*built_in),
            Choice::User(_) => chosen.is_none().then(|| BuiltIn::default_for(base)),
        };
        let mut wearing = self.wearing.borrow_mut();
        if let Some(worn) = wearing.as_ref()
            && worn.base == base
            && worn.built_in == built_in
            && worn.theme.as_ref() == chosen
            && worn.text_size == size
        {
            return Arc::clone(&worn.look);
        }
        let look = match built_in {
            Some(built_in) => theme::look(base, built_in.resolved(), size),
            None => {
                let resolved = chosen.map(Theme::resolved).unwrap_or_default();
                theme::look(base, &resolved, size)
            }
        };
        *wearing = Some(Wearing {
            base,
            built_in,
            theme: chosen.cloned(),
            text_size: size,
            look: Arc::clone(&look),
        });
        look
    }

    /// The size of the window's text the settings hold, held by the settings file's one rule: a
    /// whole number within `TEXT_SIZES`, whatever is in memory, so that a size between two never
    /// makes a look of its own.
    pub fn text_size(&self) -> f32 {
        held_size(f64::from(self.settings.text_size))
    }

    /// Sets the size of the window's text, held as the settings file holds it, and writes the
    /// settings: the whole window is in that size from the next frame. The size set already
    /// writes nothing.
    pub fn set_text_size(host: &mut impl Host, size: f32) {
        let size = held_size(f64::from(size));
        let settings = &mut host.parts().0.settings;
        if settings.text_size == size {
            return;
        }
        settings.text_size = size;
        save(host);
    }

    /// The font families the settings choose, sans and mono, as CSS lists: the font chosen, in
    /// double quotes, so a font named like a generic family (`Serif`, `FangSong`) is that font,
    /// followed by the bundled one, which stands in when the computer does not have it; the
    /// bundled one alone when none is chosen. A chosen name holds no quote ([`font_name`]).
    pub fn families(settings: &Settings) -> (String, String) {
        let (sans, mono) = rune_theme_opencode::FAMILIES;
        let list = |chosen: &Option<String>, bundled: &str| match chosen {
            Some(name) => format!("\"{name}\", {bundled}"),
            None => bundled.to_owned(),
        };
        (
            list(&settings.text_font, sans),
            list(&settings.code_font, mono),
        )
    }

    /// Sets the font of text and the font of code, None for the app's own, each made one plain
    /// name ([`font_name`]); writes the settings and puts the families behind every window from
    /// the next frame. The fonts set already write nothing and switch nothing.
    pub fn set_fonts(
        host: &mut impl Host,
        text: Option<String>,
        code: Option<String>,
        tx: &mut Tx,
    ) {
        let text = text.as_deref().and_then(font_name);
        let code = code.as_deref().and_then(font_name);
        let settings = &mut host.parts().0.settings;
        if settings.text_font == text && settings.code_font == code {
            return;
        }
        settings.text_font = text;
        settings.code_font = code;
        let (sans, mono) = Appearance::families(settings);
        tx.set_font_families(sans, mono);
        save(host);
    }

    /// The setting of `font`: None for the app's own.
    pub fn font(&self, font: Font) -> Option<&str> {
        match font {
            Font::Text => self.settings.text_font.as_deref(),
            Font::Code => self.settings.code_font.as_deref(),
        }
    }

    /// Sets the mode, and writes the settings.
    pub fn set_mode(host: &mut impl Host, mode: Mode) {
        host.parts().0.settings.mode = mode;
        save(host);
    }

    /// Makes `choice` the theme of its base's side, and writes the settings: a user's theme by
    /// its stem, a built-in one by its id, and the side's default built-in one as nothing, so a
    /// side left alone and one set back to its default read the same. A choice made so ends
    /// `--default-theme` for the rest of the run, so the window wears it. A stem no theme has
    /// changes nothing.
    pub fn use_theme(host: &mut impl Host, choice: &Choice) {
        let appearance = host.parts().0;
        if let Choice::User(stem) = choice
            && appearance.stored(stem).is_none()
        {
            return;
        }
        appearance.default_theme = false;
        let base = appearance.base_of(choice);
        let named = match choice {
            Choice::BuiltIn(built_in) if *built_in == BuiltIn::default_for(base) => None,
            Choice::BuiltIn(built_in) => Some(built_in.id().to_owned()),
            Choice::User(stem) => Some(stem.clone()),
        };
        match base {
            Base::Dark => appearance.settings.dark = named,
            Base::Light => appearance.settings.light = named,
        }
        save(host);
    }

    /// The list's choice in the screen becomes `choice`, and nothing tied to the theme chosen
    /// before outlives it: a name being typed is dropped; the colour picker, the question about
    /// deleting and an open list of "When light" or "When dark" shut; a colour being typed ends
    /// as leaving its field ends it, or on a way back (`back`) it is put back as it was. Then the
    /// choice changes. Every change of the choice goes through here. Nothing happens while the
    /// screen is shut.
    pub fn choose(host: &mut impl Host, choice: Choice, back: bool) {
        if host.appearance().screen.is_none() {
            return;
        }
        Appearance::end_rename(host, false);
        Appearance::end_typing(host, !back);
        let appearance = host.parts().0;
        appearance.close_picker();
        if let Some(screen) = &mut appearance.screen {
            screen.delete_ask = false;
            screen.side_list = None;
            screen.selected = choice;
        }
    }

    /// The way back from a theme that cannot be read (Ctrl+Shift+0). With the screen shut, the
    /// side shown now, as the mode and `system_dark` make it, goes back to its default built-in
    /// theme, Slate when dark and Light when light. With the screen open, the theme chosen in it
    /// is the one gone back from: the list chooses the default built-in theme of its base, as a
    /// way back chooses ([`Appearance::choose`]), so the window wears it at once, and the
    /// setting of that base's side is cleared only when it names the theme chosen, by its stem
    /// or, for plain Dark, by its id. No other setting is touched; one cleared is written. The
    /// theme's file is left alone.
    pub fn back_to_built_in(host: &mut impl Host, system_dark: bool) {
        let Some(screen) = &host.appearance().screen else {
            let settings = &mut host.parts().0.settings;
            if settings.dark_now(system_dark) {
                settings.dark = None;
            } else {
                settings.light = None;
            }
            save(host);
            return;
        };
        let chosen = screen.selected.clone();
        let base = host.appearance().base_of(&chosen);
        Appearance::choose(host, Choice::BuiltIn(BuiltIn::default_for(base)), true);
        let named = match &chosen {
            Choice::BuiltIn(built_in) => built_in.id(),
            Choice::User(stem) => stem,
        };
        let settings = &mut host.parts().0.settings;
        let side = match base {
            Base::Dark => &mut settings.dark,
            Base::Light => &mut settings.light,
        };
        if side.as_deref() == Some(named) {
            *side = None;
            save(host);
        }
    }

    /// Wears the default built-in themes for the rest of the run, as a launch with
    /// `--default-theme` does. The settings and the themes stay as they are.
    pub fn wear_built_in(&mut self) {
        self.default_theme = true;
    }

    /// What a later launch with `--default-theme` asks of this one: the default built-in themes
    /// are worn for the rest of the run ([`Appearance::wear_built_in`]), and an open screen is
    /// brought back as the shortcut's way back brings it: its list chooses the default built-in
    /// theme of the base the window shows, a colour being typed is put back, a name being typed
    /// is dropped. The settings and the files stay as they are.
    pub fn wear_built_in_now(host: &mut impl Host) {
        host.parts().0.wear_built_in();
        let Some(screen) = &host.appearance().screen else {
            return;
        };
        let base = host.appearance().base_of(&screen.selected);
        Appearance::choose(host, Choice::BuiltIn(BuiltIn::default_for(base)), true);
    }

    /// Makes a theme of the user's from `of`, and writes its file at once: its colours, its base,
    /// and its name with " copy" after it, or " copy 2" and so on when a theme has that name.
    /// The new theme, or `of` when none was made: a stem that names nothing, or a file of the
    /// new theme's name there after all ([`Appearance::problem`] says so). When the folder cannot
    /// be written, the theme is kept for the run and waits to be written.
    pub fn clone_theme(host: &mut impl Host, of: &Choice) -> Choice {
        let appearance = host.parts().0;
        let mut theme = match of {
            Choice::BuiltIn(built_in) => built_in.theme(),
            Choice::User(stem) => match appearance.stored(stem) {
                Some(stored) => stored.theme.clone(),
                None => return of.clone(),
            },
        };
        theme.set_name(&appearance.copy_name(theme.name()));
        appearance.add(theme).unwrap_or_else(|_| of.clone())
    }

    /// Renames the theme of the file stem `stem` to `name` as plain text, to be written; its file
    /// keeps its name. A name with nothing plain in it changes nothing.
    pub fn rename(host: &mut impl Host, stem: &str, name: &str) {
        let appearance = host.parts().0;
        let Some(stored) = appearance.stored_mut(stem) else {
            return;
        };
        let before = stored.theme.name().to_owned();
        stored.theme.set_name(name);
        if stored.theme.name() != before {
            in_order(&mut appearance.themes);
            appearance.changed(stem);
        }
    }

    /// Deletes the theme of the file stem `stem`: its file, then the theme. A setting that named
    /// it is cleared and written. When the file cannot be removed, the theme stays.
    pub fn delete(host: &mut impl Host, stem: &str) {
        let appearance = host.parts().0;
        let Some(at) = appearance.themes.iter().position(|s| s.stem == stem) else {
            return;
        };
        // A theme whose file was never made has none to remove: a file of its name is another's.
        let mut removed = false;
        if let Some(dir) = &appearance.dir
            && !appearance.unmade.contains(stem)
        {
            match store::remove(dir, stem) {
                // A file gone already, as by hand, is as good as removed.
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                    appearance.problem = Some(format!("The theme could not be deleted: {error}"));
                    return;
                }
                _ => removed = true,
            }
        }
        let said = appearance.unsaved_line();
        appearance.themes.remove(at);
        appearance.waiting.remove(stem);
        appearance.unmade.remove(stem);
        appearance.unsaved.remove(stem);
        if removed || appearance.problem == said {
            appearance.clear_problem();
        }
        let settings = &mut appearance.settings;
        let mut cleared = false;
        for side in [&mut settings.dark, &mut settings.light] {
            if side.as_deref() == Some(stem) {
                *side = None;
                cleared = true;
            }
        }
        if cleared {
            save(host);
        }
    }

    /// Sets the colour of `key` in the theme of the file stem `stem`, or with None takes it out,
    /// to be written once [`WRITE_AFTER`] has passed with no other change.
    pub fn set_color(host: &mut impl Host, stem: &str, key: Key, colour: Option<Rgba>) {
        let appearance = host.parts().0;
        let Some(stored) = appearance.stored_mut(stem) else {
            return;
        };
        stored.theme.set(key, colour);
        appearance.changed(stem);
    }

    /// Reads the theme file at `file` and adds a copy of it to the themes, with a file of its
    /// own named for its name: nothing in the folder is written over, and `file` is not touched.
    /// A name the file lacks, or cannot have read, is its own file's, and the copy holds the
    /// name shown, so it reads back the same. The sentence that says why not, when it cannot.
    pub fn import(host: &mut impl Host, file: &Path) -> Result<Choice, String> {
        let bytes = store::read_at_most(file)
            .map_err(|error| format!("That file could not be read: {error}"))?
            .ok_or_else(|| ThemeError::TooLarge.to_string())?;
        let own = file.file_stem().unwrap_or_default().to_string_lossy();
        let mut theme = Theme::parse(&bytes, &own).map_err(|error| error.to_string())?;
        let shown = theme.name().to_owned();
        theme.set_name(&shown);
        host.parts().0.add(theme)
    }

    /// Writes the theme `choice` names to `file`, through a temporary file beside it: a user's as
    /// its file is, a built-in one as its file would be (Slate with all its colours, Dark and
    /// Light as a theme that sets no colour). The themes folder is not
    /// touched. A stem that names nothing writes nothing, and is refused; so is a place inside
    /// Claude Code's folder.
    pub fn export(host: &impl Host, of: &Choice, file: &Path) -> Result<(), String> {
        if let Some(claude) = &host.appearance().claude_dir
            && inside(file, claude)
        {
            return Err("A theme cannot be saved inside Claude Code's folder.".to_owned());
        }
        let json = match of {
            Choice::BuiltIn(built_in) => built_in.theme().to_json(),
            Choice::User(stem) => match host.appearance().stored(stem) {
                Some(stored) => stored.theme.to_json(),
                None => return Err("That theme is no longer there.".to_owned()),
            },
        };
        store::write_whole(file, &json)
            .map_err(|error| format!("The theme could not be saved there: {error}"))
    }

    /// Writes the themes changed at least [`WRITE_AFTER`] before `now`. A theme changed since
    /// the last call is given `now` as the time of its change. One whose last write failed is
    /// left for its next change, and one whose colour is being typed for the typing's end.
    /// `glue::poll` calls it with its own clock.
    pub fn write_due(host: &mut impl Host, now: f64) {
        let appearance = host.parts().0;
        let typed = appearance.typed_stem().map(str::to_owned);
        let mut due = Vec::new();
        for (stem, wait) in &mut appearance.waiting {
            if typed.as_deref() == Some(stem) {
                continue;
            }
            if !wait.failed && now - *wait.since.get_or_insert(now) >= WRITE_AFTER {
                due.push(stem.clone());
            }
        }
        appearance.write(&due);
    }

    /// Writes every theme changed and not written yet, also one whose last write failed: on
    /// closing the screen, on closing the window and on quitting. A colour being typed ends
    /// first, as leaving its field ends it.
    pub fn write_all(host: &mut impl Host) {
        Appearance::end_typing(host, true);
        let appearance = host.parts().0;
        let all: Vec<String> = appearance.waiting.keys().cloned().collect();
        appearance.write(&all);
    }

    /// Whether a theme waits for [`Appearance::write_due`] to write it.
    pub fn waits(&self) -> bool {
        self.waiting.values().any(|wait| !wait.failed)
    }

    /// The user's theme of the file stem `stem`, if one is loaded.
    fn stored(&self, stem: &str) -> Option<&Stored> {
        self.themes.iter().find(|stored| stored.stem == stem)
    }

    /// The user's theme of the file stem `stem`, to change, if one is loaded.
    fn stored_mut(&mut self, stem: &str) -> Option<&mut Stored> {
        self.themes.iter_mut().find(|stored| stored.stem == stem)
    }

    /// Marks the theme of the file stem `stem` as changed: to be written, a while after now.
    /// Without a folder nothing is written.
    fn changed(&mut self, stem: &str) {
        if self.dir.is_some() {
            self.waiting.insert(stem.to_owned(), Wait::default());
        }
    }

    /// The name of a copy of the theme named `name`: `name` with " copy" after it, or " copy 2"
    /// and so on while a theme has that name in any case. `name` is cut to leave room for it.
    fn copy_name(&self, name: &str) -> String {
        let taken = |candidate: &str| {
            let candidate = candidate.to_lowercase();
            self.themes
                .iter()
                .any(|stored| stored.theme.name().to_lowercase() == candidate)
        };
        let numbered = |n: usize| {
            let after = match n {
                1 => " copy".to_owned(),
                n => format!(" copy {n}"),
            };
            let room = MAX_NAME.saturating_sub(after.chars().count());
            let front: String = name.chars().take(room).collect();
            format!("{}{after}", front.trim_end())
        };
        // Of one more name than there are themes, one is free.
        let last = self.themes.len() + 1;
        (1..last)
            .map(numbered)
            .find(|candidate| !taken(candidate))
            .unwrap_or_else(|| numbered(last))
    }

    /// Adds `theme` with a stem of its own, made from its name and not taken by a theme or by
    /// any file of the folder, and writes its file as a new one. When the folder cannot be
    /// written, the theme is added all the same and waits to be written. When a file of its
    /// name is there after all, it is not added: the sentence that says so, which
    /// [`Appearance::problem`] also holds. A theme with nothing plain in its name is named as
    /// its stem: no theme is without a name.
    fn add(&mut self, mut theme: Theme) -> Result<Choice, String> {
        let stem = file_stem(theme.name(), |stem| {
            self.stored(stem).is_some()
                || self
                    .dir
                    .as_deref()
                    .is_some_and(|dir| store::holds(dir, stem))
        });
        if theme.name().is_empty() {
            theme.set_name(&stem);
        }
        let mut unwritten = false;
        if let Some(dir) = &self.dir {
            match store::write_new(dir, &stem, &theme.to_json()) {
                Ok(()) => self.clear_problem(),
                Err(store::Unwritten::Taken(error)) => {
                    let problem = format!("The theme could not be saved: {error}");
                    self.problem = Some(problem.clone());
                    return Err(problem);
                }
                Err(store::Unwritten::Failed(error)) => {
                    let problem = format!("The theme could not be saved: {error}");
                    self.problem = Some(problem.clone());
                    self.failed(&stem, problem);
                    unwritten = true;
                }
            }
        }
        if unwritten {
            self.unmade.insert(stem.clone());
            let wait = Wait {
                since: None,
                failed: true,
            };
            self.waiting.insert(stem.clone(), wait);
        }
        self.themes.push(Stored {
            stem: stem.clone(),
            theme,
        });
        in_order(&mut self.themes);
        Ok(Choice::User(stem))
    }

    /// Writes the files of the themes of `stems` that are loaded; those written wait no more.
    /// The file of a theme that has none yet is made as a new one. A write that fails leaves the
    /// theme as it is in memory, still waiting, to be tried again at its next change or by
    /// [`Appearance::write_all`].
    fn write(&mut self, stems: &[String]) {
        if stems.is_empty() {
            return;
        }
        let Some(dir) = self.dir.clone() else {
            return;
        };
        let said = self.unsaved_line();
        let mut failed = false;
        for stem in stems {
            let Some(stored) = self.stored(stem) else {
                self.waiting.remove(stem);
                self.unsaved.remove(stem);
                continue;
            };
            let json = stored.theme.to_json();
            let written = if self.unmade.contains(stem) {
                store::write_new(&dir, stem, &json).map_err(|error| error.to_string())
            } else {
                store::write(&dir, stem, &json).map_err(|error| error.to_string())
            };
            match written {
                Ok(()) => {
                    self.waiting.remove(stem);
                    self.unmade.remove(stem);
                    self.unsaved.remove(stem);
                }
                Err(error) => {
                    failed = true;
                    self.failed(stem, format!("The theme could not be saved: {error}"));
                    if let Some(wait) = self.waiting.get_mut(stem) {
                        wait.failed = true;
                    }
                }
            }
        }
        // A write that fails says so at once; one that succeeds changes only what a write said.
        if failed || self.problem == said {
            self.problem = self.unsaved_line();
        }
    }

    /// Notes that the write of the theme of the file stem `stem` failed, saying `said`: the
    /// latest failure.
    fn failed(&mut self, stem: &str, said: String) {
        self.failures += 1;
        self.unsaved.insert(stem.to_owned(), (self.failures, said));
    }

    /// What the latest failed write of a theme that still waits said; none while no theme whose
    /// write failed waits.
    fn unsaved_line(&self) -> Option<String> {
        let latest = self.unsaved.values().max_by_key(|(n, _)| *n);
        latest.map(|(_, said)| said.clone())
    }

    /// Takes away what the last action said: the line says what a failed write said while a
    /// theme whose write failed still waits, else nothing.
    pub fn clear_problem(&mut self) {
        self.problem = self.unsaved_line();
    }
}

/// The base of the dark side, or the light one.
fn side_base(dark: bool) -> Base {
    if dark { Base::Dark } else { Base::Light }
}

/// Claude Code's folder, found as the agent finds it (`CLAUDE_CONFIG_DIR`, else `.claude` in the
/// home folder). Nothing on the disk is looked at.
fn claude_folder() -> Option<PathBuf> {
    mr_claude::root_from(
        std::env::var_os("CLAUDE_CONFIG_DIR").as_deref(),
        std::env::home_dir().as_deref(),
    )
}

/// Whether the file at `file` would be `root` or inside it: by the path as written, with `.`
/// and `..` taken away, and by the folder it is in with its links followed. Nothing inside
/// `root` is looked at, nor `root` itself.
fn inside(file: &Path, root: &Path) -> bool {
    let root = plain(root);
    if plain(file).starts_with(&root) {
        return true;
    }
    let (Some(dir), Some(name)) = (file.parent(), file.file_name()) else {
        return false;
    };
    dir.canonicalize()
        .is_ok_and(|dir| plain(&dir.join(name)).starts_with(&root))
}

/// `path` with every `.` taken away and every `..` taking away the part before it, as written.
fn plain(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut plain = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                plain.pop();
            }
            other => plain.push(other),
        }
    }
    plain
}

/// Puts `themes` in the order of their names without regard to case, then of their stems.
fn in_order(themes: &mut [Stored]) {
    themes.sort_by_cached_key(|stored| (stored.theme.name().to_lowercase(), stored.stem.clone()));
}

/// The appearance settings kept in `prefs`; the defaults when they cannot be read.
pub fn settings(prefs: &Prefs) -> Settings {
    prefs
        .get::<Value>(SETTINGS_KEY)
        .map_or_else(Settings::default, |value| Settings::from_value(&value))
}

/// Writes the appearance settings into the settings file, beside the state kept between runs.
fn save(host: &mut impl Host) {
    let (appearance, prefs) = host.parts();
    let value = appearance.settings.to_value();
    if let Err(error) = prefs.set(SETTINGS_KEY, &value) {
        eprintln!("mindrune: could not save the appearance settings: {error}");
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    use mr_core::theme::color::Rgba;
    use mr_core::theme::keys::Key as ThemeKey;
    use mr_core::theme::{
        Base, BuiltIn, MAX_FILE_BYTES, MAX_NAME, Mode, Resolved, Settings, Theme, ThemeError,
        is_file_stem,
    };
    use rune::prefs::Prefs;
    use rune::{Key, Runtime};

    use super::*;
    use crate::demo;
    use crate::glue::Ui;
    use crate::testkit::{self, prefs_in, put};
    use crate::theme;

    /// The window colour of [`HARBOUR`].
    const HARBOUR_WINDOW: &str = "#0b2a3c";

    /// A dark theme with a window colour of its own.
    const HARBOUR: &str =
        r##"{"name": "Harbour", "base": "dark", "colors": {"window.background": "#0b2a3c"}}"##;

    /// A light theme.
    const PAPER: &str =
        r##"{"name": "Paper", "base": "light", "colors": {"window.background": "#f6f1e7"}}"##;

    #[test]
    fn with_nothing_saved_the_window_follows_the_system_in_the_built_in_themes() {
        let appearance = Appearance::open(&Prefs::memory(), false);
        assert!(std::ptr::eq(&*appearance.look(true), theme::kit(true)));
        assert!(std::ptr::eq(&*appearance.look(false), theme::kit(false)));
    }

    #[test]
    fn the_worn_look_is_kept_until_what_decides_it_changes() {
        let mut ui = demo::ui_with(None, Prefs::memory());
        // A theme no other test makes: its looks are this test's alone.
        let mut harbour = Theme::new("Harbour", Base::Dark);
        let own = Rgba([0x0a, 0x0b, 0x0c, 0xff]);
        harbour.set(ThemeKey::SyntaxPunctuation, Some(own));
        ui.appearance.themes.push(Stored {
            stem: "harbour".into(),
            theme: harbour,
        });
        ui.appearance.settings.dark = Some("harbour".into());
        let first = ui.appearance.look(true);
        assert_eq!(
            theme::drawn(&first, ThemeKey::SyntaxPunctuation),
            own,
            "worn"
        );
        let counts = || {
            (
                theme::live_looks(),
                theme::made_looks(),
                theme::looks_asked(),
            )
        };
        let before = counts();
        let second = ui.appearance.look(true);
        assert!(Arc::ptr_eq(&first, &second), "the one it wears");
        assert_eq!(counts(), before, "nothing made, and the map not asked");
        let worn = Arc::downgrade(&first);
        drop((first, second));
        assert!(worn.upgrade().is_some(), "kept while it is worn");
        // A colour changes: a new look, and the old one goes once the window is drawn in it.
        let teal = Rgba([0x20, 0x80, 0x80, 0xff]);
        Appearance::set_color(&mut ui, "harbour", ThemeKey::Accent, Some(teal));
        let changed = ui.appearance.look(true);
        assert_eq!(theme::drawn(&changed, ThemeKey::Accent), teal);
        assert!(worn.upgrade().is_none(), "the old look is freed");
        // So does the size.
        let worn = Arc::downgrade(&changed);
        drop(changed);
        Appearance::set_text_size(&mut ui, 15.0);
        assert_eq!(ui.appearance.look(true).ty.ui.size, 15.0);
        assert!(worn.upgrade().is_none(), "the look at 13 is freed");
        assert_eq!(theme::live_looks(), before.0, "one look lives, as before");
    }

    #[test]
    fn a_size_in_memory_is_held_as_the_settings_file_holds_it() {
        let mut appearance = Appearance::open(&Prefs::memory(), false);
        let size = |appearance: &mut Appearance, size: f32| {
            appearance.settings.text_size = size;
            appearance.look(true)
        };
        assert!(std::ptr::eq(
            &*size(&mut appearance, 13.4),
            theme::kit(true)
        ));
        let largest = theme::look(Base::Dark, BuiltIn::Slate.resolved(), 16.0);
        assert!(Arc::ptr_eq(&size(&mut appearance, 40.0), &largest));
        assert!(std::ptr::eq(
            &*size(&mut appearance, f32::NAN),
            theme::kit(true)
        ));
    }

    #[test]
    fn the_mode_and_the_themes_in_use_are_kept_between_runs() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "harbour.json", HARBOUR);
        put(dir.path(), "paper.json", PAPER);
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        let stems: Vec<&str> = ui.appearance.themes.iter().map(|s| &*s.stem).collect();
        assert_eq!(stems, ["harbour", "paper"]);
        Appearance::use_theme(&mut ui, &Choice::User("harbour".into()));
        Appearance::set_mode(&mut ui, Mode::Dark);
        let again = Appearance::open(&prefs_in(dir.path()), false);
        assert_eq!(again.settings.mode, Mode::Dark);
        assert_eq!(again.in_use(true), Choice::User("harbour".into()));
        assert_eq!(again.in_use(false), Choice::BuiltIn(BuiltIn::Light));
        let look = again.look(false);
        assert!(look.dark, "dark though the system is light");
        assert_eq!(look.c.page, rune::color::hex(HARBOUR_WINDOW).unwrap());
    }

    #[test]
    fn the_text_size_is_held_and_kept_between_runs() {
        let dir = tempfile::tempdir().unwrap();
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        // The size it has already writes nothing.
        Appearance::set_text_size(&mut ui, 13.0);
        assert_eq!(ui.prefs.get::<Value>(SETTINGS_KEY), None);
        Appearance::set_text_size(&mut ui, 15.0);
        assert_eq!(ui.appearance.settings.text_size, 15.0);
        let again = Appearance::open(&prefs_in(dir.path()), false);
        assert_eq!(again.settings.text_size, 15.0);
        let at_15 = theme::look(Base::Dark, BuiltIn::Slate.resolved(), 15.0);
        assert!(Arc::ptr_eq(&again.look(true), &at_15), "worn at 15");
        // A size is held to a whole one within the range.
        for (asked, held) in [(40.0, 16.0), (13.4, 13.0), (f32::NAN, 13.0), (11.0, 12.0)] {
            Appearance::set_text_size(&mut ui, asked);
            assert_eq!(ui.appearance.settings.text_size, held, "{asked}");
            let kept = Appearance::open(&prefs_in(dir.path()), false);
            assert_eq!(kept.settings.text_size, held, "{asked} kept");
        }
    }

    #[test]
    fn a_folder_with_the_unexpected_in_it_still_loads_the_good_themes() {
        // Review Focus 2
        let dir = tempfile::tempdir().unwrap();
        let good = r#"{"name": "Good", "base": "dark"}"#;
        put(dir.path(), "good.json", good);
        let themes = dir.path().join("mindrune").join("themes");
        std::fs::create_dir(themes.join("x.json")).unwrap();
        put(dir.path(), "broken.json", "{");
        let big = format!("{{{}}}", " ".repeat(MAX_FILE_BYTES - 1));
        assert_eq!(big.len(), MAX_FILE_BYTES + 1);
        put(dir.path(), "big.json", &big);
        put(dir.path(), "Bad Name.json", good);
        put(dir.path(), "notes.txt", good);
        put(dir.path(), "dark.json", good);
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            symlink(themes.join("x.json"), themes.join("folder.json")).unwrap();
            symlink(themes.join("gone.json"), themes.join("dangling.json")).unwrap();
        }
        let appearance = Appearance::open(&prefs_in(dir.path()), false);
        let want = Stored {
            stem: "good".into(),
            theme: Theme::parse(good.as_bytes(), "good").unwrap(),
        };
        assert_eq!(appearance.themes, [want]);
        assert_eq!(appearance.left_out, 0);
        assert_eq!(store::read_folder(&themes).0.len(), 1);
    }

    #[test]
    fn more_than_200_files_are_left_out_and_counted() {
        let dir = tempfile::tempdir().unwrap();
        for n in 0..203 {
            put(
                dir.path(),
                &format!("t{n:03}.json"),
                &format!(r#"{{"name": "T{n:03}"}}"#),
            );
        }
        let appearance = Appearance::open(&prefs_in(dir.path()), false);
        assert_eq!(appearance.themes.len(), MAX_THEMES);
        assert_eq!(appearance.left_out, 3);
        // The first by file name are the ones read.
        assert_eq!(appearance.themes[0].stem, "t000");
        assert_eq!(appearance.themes[MAX_THEMES - 1].stem, "t199");
    }

    #[test]
    fn the_themes_are_in_the_order_of_their_names() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "a.json", r#"{"name": "paper"}"#);
        put(dir.path(), "b.json", r#"{"name": "Harbour"}"#);
        put(dir.path(), "c.json", r#"{"name": "Paper"}"#);
        let appearance = Appearance::open(&prefs_in(dir.path()), false);
        let stems: Vec<&str> = appearance.themes.iter().map(|s| &*s.stem).collect();
        assert_eq!(stems, ["b", "a", "c"], "by name in any case, then by stem");
    }

    #[test]
    fn a_folder_that_is_not_there_gives_nothing_and_is_not_made() {
        let dir = tempfile::tempdir().unwrap();
        let appearance = Appearance::open(&prefs_in(dir.path()), false);
        assert!(appearance.themes.is_empty());
        assert!(!dir.path().join("mindrune").exists());
        assert_eq!(
            store::folder(&prefs_in(dir.path())),
            Some(dir.path().join("mindrune").join("themes"))
        );
        assert_eq!(store::folder(&Prefs::memory()), None);
    }

    /// Settings kept in `dir` that name `stem` for the dark side.
    fn dark_named(dir: &Path, stem: &str) {
        let settings = Settings {
            dark: Some(stem.into()),
            ..Settings::default()
        };
        prefs_in(dir)
            .set(SETTINGS_KEY, &settings.to_value())
            .unwrap();
    }

    #[test]
    fn a_theme_in_use_whose_file_is_gone_gives_the_built_in_one() {
        let dir = tempfile::tempdir().unwrap();
        dark_named(dir.path(), "harbour");
        let appearance = Appearance::open(&prefs_in(dir.path()), false);
        assert!(std::ptr::eq(&*appearance.look(true), theme::kit(true)));
        assert_eq!(appearance.in_use(true), Choice::BuiltIn(BuiltIn::Slate));
        assert_eq!(appearance.settings.dark.as_deref(), Some("harbour"));
        // The file comes back: it is used again.
        put(dir.path(), "harbour.json", HARBOUR);
        let appearance = Appearance::open(&prefs_in(dir.path()), false);
        assert_eq!(appearance.in_use(true), Choice::User("harbour".into()));
    }

    #[test]
    fn a_dark_theme_named_for_the_light_side_is_not_worn() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "harbour.json", HARBOUR);
        let settings = Settings {
            light: Some("harbour".into()),
            ..Settings::default()
        };
        prefs_in(dir.path())
            .set(SETTINGS_KEY, &settings.to_value())
            .unwrap();
        let appearance = Appearance::open(&prefs_in(dir.path()), false);
        assert_eq!(appearance.in_use(false), Choice::BuiltIn(BuiltIn::Light));
        assert!(std::ptr::eq(&*appearance.look(false), theme::kit(false)));
        assert_eq!(appearance.settings.light.as_deref(), Some("harbour"));
    }

    #[test]
    fn the_launch_option_and_the_shortcut_give_the_built_in_themes() {
        // Review Focus 4
        let dir = tempfile::tempdir().unwrap();
        let unreadable = r##"{"name": "Unreadable", "base": "dark",
            "colors": {"foreground": "#202020", "tile.background": "#202020"}}"##;
        put(dir.path(), "unreadable.json", unreadable);
        dark_named(dir.path(), "unreadable");
        let file = dir.path().join("mindrune/themes/unreadable.json");
        let before = std::fs::read(&file).unwrap();
        let worn = Appearance::open(&prefs_in(dir.path()), false);
        assert!(!std::ptr::eq(&*worn.look(true), theme::kit(true)), "in use");
        let launched = Appearance::open(&prefs_in(dir.path()), true);
        assert!(std::ptr::eq(&*launched.look(true), theme::kit(true)));
        assert_eq!(launched.settings.dark.as_deref(), Some("unreadable"));
        // In a window without the option, also while a question lies over it.
        let ui = demo::ui_with(None, prefs_in(dir.path()));
        let mut rt: Runtime<Ui> = testkit::runtime(ui, (1200.0, 800.0));
        testkit::step(&mut rt);
        assert!(!std::ptr::eq(
            &*rt.state.appearance.look(true),
            theme::kit(true)
        ));
        rt.state.quit_ask = true;
        rt.invalidate();
        testkit::step(&mut rt);
        testkit::press_with(&mut rt, Key::Command('0'), testkit::ctrl_shift());
        testkit::step(&mut rt);
        assert!(std::ptr::eq(
            &*rt.state.appearance.look(true),
            theme::kit(true)
        ));
        assert_eq!(rt.state.appearance.settings.dark, None);
        assert_eq!(
            Appearance::open(&prefs_in(dir.path()), false).settings.dark,
            None,
            "written"
        );
        assert_eq!(
            std::fs::read(&file).unwrap(),
            before,
            "the file is untouched"
        );
    }

    #[test]
    fn the_way_back_leaves_the_other_side_alone() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "harbour.json", HARBOUR);
        put(dir.path(), "paper.json", PAPER);
        let ui = demo::ui_with(None, prefs_in(dir.path()));
        let mut rt: Runtime<Ui> = testkit::runtime(ui, (1200.0, 800.0));
        let ui = &mut rt.state;
        Appearance::use_theme(ui, &Choice::User("harbour".into()));
        Appearance::use_theme(ui, &Choice::User("paper".into()));
        assert_eq!(ui.appearance.settings.dark.as_deref(), Some("harbour"));
        assert_eq!(ui.appearance.settings.light.as_deref(), Some("paper"));
        // The system is light: the light side is the one shown.
        rt.update(|ui, _| Appearance::back_to_built_in(ui, false));
        let ui = &mut rt.state;
        assert_eq!(ui.appearance.settings.light, None);
        assert_eq!(ui.appearance.settings.dark.as_deref(), Some("harbour"));
        // The side's default built-in theme chosen is that side's setting cleared.
        Appearance::use_theme(ui, &Choice::BuiltIn(BuiltIn::Slate));
        assert_eq!(ui.appearance.settings.dark, None);
        // A stem that names nothing changes nothing.
        Appearance::use_theme(ui, &Choice::User("quay".into()));
        assert_eq!(ui.appearance.settings, Settings::default());
    }

    #[test]
    fn the_screen_wears_the_theme_chosen_in_it() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "paper.json", PAPER);
        let mut appearance = Appearance::open(&prefs_in(dir.path()), false);
        let paper = Choice::User("paper".into());
        assert_eq!(appearance.base_of(&paper), Base::Light);
        assert_eq!(
            appearance.base_of(&Choice::BuiltIn(BuiltIn::Dark)),
            Base::Dark
        );
        assert!(appearance.theme(&Choice::BuiltIn(BuiltIn::Light)).is_none());
        assert_eq!(appearance.theme(&paper).unwrap().name(), "Paper");
        appearance.screen = Some(Screen::new(paper.clone()));
        // A light theme chosen while the window is dark shows the window light.
        let look = appearance.look(true);
        assert!(!look.dark);
        assert_eq!(look.c.page, rune::color::hex("#f6f1e7").unwrap());
        appearance.screen = Some(Screen::new(Choice::BuiltIn(BuiltIn::Light)));
        assert!(std::ptr::eq(&*appearance.look(true), theme::kit(false)));
        appearance.screen = None;
        assert!(std::ptr::eq(&*appearance.look(true), theme::kit(true)));
    }

    #[test]
    fn no_settings_make_in_use_panic() {
        // Each with the built-in theme the dark side wears: `dark` names plain Dark.
        for (value, when_dark) in [
            (serde_json::json!(null), BuiltIn::Slate),
            (
                serde_json::json!({"dark": "dark", "light": "../x", "mode": "light"}),
                BuiltIn::Dark,
            ),
            (
                serde_json::json!({"dark": "a".repeat(1 << 16), "light": 7}),
                BuiltIn::Slate,
            ),
        ] {
            let mut prefs = Prefs::memory();
            prefs.set(SETTINGS_KEY, &value).unwrap();
            let appearance = Appearance::open(&prefs, false);
            for (dark, built_in) in [(true, when_dark), (false, BuiltIn::Light)] {
                assert_eq!(appearance.in_use(dark), Choice::BuiltIn(built_in));
                let _ = appearance.look(dark);
            }
        }
    }

    /// The themes folder of [`prefs_in`]`(dir)`.
    fn themes_of(dir: &Path) -> PathBuf {
        dir.join("mindrune").join("themes")
    }

    /// The theme the file `{stem}.json` of the themes folder of `dir` holds.
    fn on_disk(dir: &Path, stem: &str) -> Theme {
        let bytes = std::fs::read(themes_of(dir).join(format!("{stem}.json"))).unwrap();
        Theme::parse(&bytes, stem).unwrap()
    }

    /// The names of the files in `dir`, in order.
    fn files_in(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    /// The stems of the themes loaded, in order.
    fn stems(ui: &Ui) -> Vec<&str> {
        ui.appearance.themes.iter().map(|s| &*s.stem).collect()
    }

    fn colour(hex: &str) -> Rgba {
        Rgba::parse(hex).unwrap()
    }

    #[test]
    fn a_clone_of_dark_is_a_file_with_no_colours() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "harbour.json", HARBOUR);
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        let clone = Appearance::clone_theme(&mut ui, &Choice::BuiltIn(BuiltIn::Dark));
        assert_eq!(clone, Choice::User("dark-copy".into()));
        let written = on_disk(dir.path(), "dark-copy");
        assert_eq!(written.name(), "Dark copy");
        assert_eq!(written.base(), Base::Dark);
        assert!(ThemeKey::ALL.iter().all(|&key| written.get(key).is_none()));
        assert_eq!(ui.appearance.theme(&clone), Some(&written));
        let again = Appearance::clone_theme(&mut ui, &Choice::BuiltIn(BuiltIn::Dark));
        assert_eq!(again, Choice::User("dark-copy-2".into()));
        assert_eq!(on_disk(dir.path(), "dark-copy-2").name(), "Dark copy 2");
        let of_harbour = Appearance::clone_theme(&mut ui, &Choice::User("harbour".into()));
        assert_eq!(of_harbour, Choice::User("harbour-copy".into()));
        let written = on_disk(dir.path(), "harbour-copy");
        assert_eq!(written.name(), "Harbour copy");
        assert_eq!(written.base(), Base::Dark);
        assert_eq!(
            written.get(ThemeKey::WindowBackground),
            Some(colour(HARBOUR_WINDOW))
        );
        let light = Appearance::clone_theme(&mut ui, &Choice::BuiltIn(BuiltIn::Light));
        assert_eq!(light, Choice::User("light-copy".into()));
        assert_eq!(on_disk(dir.path(), "light-copy").base(), Base::Light);
        assert_eq!(
            stems(&ui),
            [
                "dark-copy",
                "dark-copy-2",
                "harbour",
                "harbour-copy",
                "light-copy"
            ]
        );
        assert_eq!(ui.appearance.problem, None);
    }

    #[test]
    fn a_long_name_still_gets_a_copy_of_its_own() {
        let dir = tempfile::tempdir().unwrap();
        let long = "H".repeat(MAX_NAME);
        put(dir.path(), "h.json", &format!(r#"{{"name": "{long}"}}"#));
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        let first = Appearance::clone_theme(&mut ui, &Choice::User("h".into()));
        let second = Appearance::clone_theme(&mut ui, &Choice::User("h".into()));
        let first = ui.appearance.theme(&first).unwrap().name().to_owned();
        let second = ui.appearance.theme(&second).unwrap().name();
        assert!(first.ends_with(" copy"), "{first}");
        assert!(second.ends_with(" copy 2"), "{second}");
        assert!(second.chars().count() <= MAX_NAME);
    }

    #[test]
    fn a_changed_colour_is_written_a_moment_later_and_not_before() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "harbour.json", HARBOUR);
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        let window = || on_disk(dir.path(), "harbour").get(ThemeKey::WindowBackground);
        let red = colour("#ff0000");
        Appearance::set_color(&mut ui, "harbour", ThemeKey::WindowBackground, Some(red));
        let harbour = Choice::User("harbour".into());
        let in_memory = |ui: &Ui| {
            let theme = ui.appearance.theme(&harbour).unwrap();
            theme.get(ThemeKey::WindowBackground)
        };
        assert_eq!(in_memory(&ui), Some(red), "changed at once in memory");
        for now in [10.0, 10.1] {
            Appearance::write_due(&mut ui, now);
            assert_eq!(window(), Some(colour(HARBOUR_WINDOW)), "not yet at {now}");
        }
        Appearance::write_due(&mut ui, 10.31);
        assert_eq!(window(), Some(red));
        // Ten changes, each followed by a poll 0.1 later, write nothing until 0.3 after the
        // last.
        let mut now = 20.0;
        for n in 0..10u8 {
            Appearance::set_color(
                &mut ui,
                "harbour",
                ThemeKey::WindowBackground,
                Some(Rgba([n, 0, 0, 0xff])),
            );
            now = 20.0 + f64::from(n + 1) / 10.0;
            Appearance::write_due(&mut ui, now);
            assert_eq!(window(), Some(red), "change {n}");
        }
        Appearance::write_due(&mut ui, now + 0.2);
        assert_eq!(window(), Some(red));
        Appearance::write_due(&mut ui, now + 0.31);
        assert_eq!(window(), Some(Rgba([9, 0, 0, 0xff])));
        // Taking a colour out writes the file without it.
        Appearance::set_color(&mut ui, "harbour", ThemeKey::WindowBackground, None);
        Appearance::write_all(&mut ui);
        assert_eq!(window(), None);
        // A stem that names nothing changes and writes nothing.
        Appearance::set_color(&mut ui, "quay", ThemeKey::WindowBackground, Some(red));
        Appearance::write_all(&mut ui);
        assert_eq!(files_in(&themes_of(dir.path())), ["harbour.json"]);
    }

    #[test]
    fn a_rename_keeps_the_file_and_the_choice() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "harbour.json", HARBOUR);
        put(dir.path(), "paper.json", PAPER);
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        let harbour = Choice::User("harbour".into());
        Appearance::use_theme(&mut ui, &harbour);
        Appearance::rename(&mut ui, "harbour", "Quay");
        assert_eq!(ui.appearance.theme(&harbour).unwrap().name(), "Quay");
        assert_eq!(
            stems(&ui),
            ["paper", "harbour"],
            "in the order of the names"
        );
        Appearance::write_all(&mut ui);
        assert_eq!(on_disk(dir.path(), "harbour").name(), "Quay");
        assert_eq!(
            files_in(&themes_of(dir.path())),
            ["harbour.json", "paper.json"]
        );
        assert_eq!(ui.appearance.in_use(true), harbour);
        // A name with nothing plain in it changes nothing.
        Appearance::rename(&mut ui, "harbour", "\u{202e} \n");
        assert_eq!(ui.appearance.theme(&harbour).unwrap().name(), "Quay");
    }

    #[test]
    fn deleting_the_theme_in_use_gives_the_built_in_one() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "harbour.json", HARBOUR);
        put(dir.path(), "paper.json", PAPER);
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        Appearance::use_theme(&mut ui, &Choice::User("harbour".into()));
        Appearance::use_theme(&mut ui, &Choice::User("paper".into()));
        Appearance::delete(&mut ui, "harbour");
        assert_eq!(files_in(&themes_of(dir.path())), ["paper.json"]);
        assert_eq!(stems(&ui), ["paper"]);
        assert_eq!(ui.appearance.settings.dark, None);
        assert_eq!(ui.appearance.in_use(true), Choice::BuiltIn(BuiltIn::Slate));
        let again = Appearance::open(&prefs_in(dir.path()), false);
        assert_eq!(again.settings.dark, None, "written");
        assert_eq!(again.settings.light.as_deref(), Some("paper"), "left alone");
        assert_eq!(ui.appearance.problem, None);
    }

    #[test]
    fn a_file_the_app_did_not_load_is_never_overwritten_or_removed() {
        let dir = tempfile::tempdir().unwrap();
        let themes = themes_of(dir.path());
        std::fs::create_dir_all(themes.join("dark-copy.json")).unwrap();
        let big = format!("{{{}}}", " ".repeat(MAX_FILE_BYTES));
        put(dir.path(), "big.json", &big);
        // A temporary file a crash left behind is no theme.
        put(dir.path(), ".harbour.json.7.0.tmp", HARBOUR);
        #[cfg(unix)]
        std::os::unix::fs::symlink(themes.join("gone.json"), themes.join("quay.json")).unwrap();
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        assert!(ui.appearance.themes.is_empty());
        let clone = Appearance::clone_theme(&mut ui, &Choice::BuiltIn(BuiltIn::Dark));
        assert_eq!(clone, Choice::User("dark-copy-2".into()));
        assert!(themes.join("dark-copy.json").is_dir());
        #[cfg(unix)]
        {
            let chosen = dir.path().join("quay.json");
            std::fs::write(&chosen, r#"{"name": "Quay"}"#).unwrap();
            let imported = Appearance::import(&mut ui, &chosen).unwrap();
            assert_eq!(imported, Choice::User("quay-2".into()), "the link is taken");
            assert!(themes.join("quay.json").symlink_metadata().is_ok());
        }
        for stem in ["big", "dark-copy", "../big", "big.json", ""] {
            Appearance::delete(&mut ui, stem);
        }
        assert_eq!(
            std::fs::read(themes.join("big.json")).unwrap().len(),
            big.len()
        );
        assert!(themes.join("dark-copy.json").is_dir());
        assert!(themes.join(".harbour.json.7.0.tmp").is_file());
        assert_eq!(ui.appearance.problem, None);
    }

    #[test]
    fn an_import_never_overwrites_and_reads_names_plainly() {
        // Review Focus 3
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "harbour.json", HARBOUR);
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        let downloads = dir.path().join("downloads");
        std::fs::create_dir(&downloads).unwrap();
        let chosen = downloads.join("harbour.json");
        let other = r##"{"name": "Harbour", "colors": {"window.background": "#123456"}}"##;
        std::fs::write(&chosen, other).unwrap();
        let imported = Appearance::import(&mut ui, &chosen).unwrap();
        assert_eq!(imported, Choice::User("harbour-2".into()));
        assert_eq!(
            on_disk(dir.path(), "harbour").get(ThemeKey::WindowBackground),
            Some(colour(HARBOUR_WINDOW))
        );
        let copy = on_disk(dir.path(), "harbour-2");
        assert_eq!(
            copy.get(ThemeKey::WindowBackground),
            Some(colour("#123456"))
        );
        assert_eq!(ui.appearance.theme(&imported), Some(&copy));
        assert_eq!(std::fs::read(&chosen).unwrap(), other.as_bytes());
        // A name made to look like a path, with a direction mark in it.
        let odd = downloads.join("odd.json");
        let hostile = "{\"name\": \"../../x\\u202eevil\"}";
        std::fs::write(&odd, hostile).unwrap();
        let imported = Appearance::import(&mut ui, &odd).unwrap();
        let Choice::User(stem) = &imported else {
            panic!("{imported:?}");
        };
        assert!(is_file_stem(stem), "{stem}");
        assert_eq!(stem, "xevil");
        assert_eq!(
            ui.appearance.theme(&imported).unwrap().name(),
            "../../xevil"
        );
        assert_eq!(std::fs::read(&odd).unwrap(), hostile.as_bytes());
        // A file without a name is named for its own file, plainly.
        let unnamed = downloads.join("Sea\u{200b} Glass.json");
        std::fs::write(&unnamed, r#"{"base": "light"}"#).unwrap();
        let imported = Appearance::import(&mut ui, &unnamed).unwrap();
        assert_eq!(imported, Choice::User("sea-glass".into()));
        assert_eq!(ui.appearance.theme(&imported).unwrap().name(), "Sea Glass");
        assert_eq!(
            files_in(&themes_of(dir.path())),
            [
                "harbour-2.json",
                "harbour.json",
                "sea-glass.json",
                "xevil.json"
            ]
        );
        assert_eq!(files_in(&downloads).len(), 3, "nothing written beside them");
        assert!(!dir.path().join("x").exists());
    }

    #[test]
    fn an_imported_theme_keeps_the_name_it_shows() {
        let dir = tempfile::tempdir().unwrap();
        let ui = demo::ui_with(None, prefs_in(dir.path()));
        let mut rt: Runtime<Ui> = testkit::runtime(ui, (1200.0, 800.0));
        let downloads = dir.path().join("downloads");
        std::fs::create_dir(&downloads).unwrap();
        let name =
            |ui: &Ui, choice: &Choice| ui.appearance.theme(choice).unwrap().name().to_owned();
        let chosen = downloads.join("My Cool Theme.json");
        std::fs::write(&chosen, r#"{"name": "", "author": 7}"#).unwrap();
        let imported = Appearance::import(&mut rt.state, &chosen).unwrap();
        assert_eq!(imported, Choice::User("my-cool-theme".into()));
        assert_eq!(name(&rt.state, &imported), "My Cool Theme");
        let file = themes_of(dir.path()).join("my-cool-theme.json");
        let written: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        assert_eq!(written["name"], "My Cool Theme");
        assert_eq!(written["author"], 7, "the rest as it was");
        // The screen shut and opened again reads the folder again.
        Appearance::open_screen(&mut rt.state, true);
        rt.update(|host, _| Appearance::close_screen(host));
        Appearance::open_screen(&mut rt.state, true);
        assert_eq!(name(&rt.state, &imported), "My Cool Theme");
        let again = Appearance::open(&prefs_in(dir.path()), false);
        assert_eq!(again.theme(&imported).unwrap().name(), "My Cool Theme");
        // A source whose name has nothing plain in it gives the stem in the folder, never "".
        for (body, stem) in [(r#"{"name": 7}"#, "theme"), ("{}", "theme-2")] {
            let hidden = downloads.join("\u{202e}\u{200b}.json");
            std::fs::write(&hidden, body).unwrap();
            let imported = Appearance::import(&mut rt.state, &hidden).unwrap();
            assert_eq!(imported, Choice::User(stem.into()));
            assert_eq!(name(&rt.state, &imported), stem, "{body}");
            let written = std::fs::read(themes_of(dir.path()).join(format!("{stem}.json")));
            let written: Value = serde_json::from_slice(&written.unwrap()).unwrap();
            assert_eq!(written["name"], stem, "{body}");
            assert_eq!(
                on_disk(dir.path(), stem),
                *rt.state.appearance.theme(&imported).unwrap()
            );
        }
    }

    #[test]
    fn what_is_not_a_theme_is_refused_with_a_sentence() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "harbour.json", HARBOUR);
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        let downloads = dir.path().join("downloads");
        std::fs::create_dir(&downloads).unwrap();
        let large = " ".repeat(300 * 1024);
        for (file, bytes, sentence) in [
            ("list.json", "[1]", ThemeError::NotAnObject),
            ("broken.json", "{", ThemeError::NotJson),
            ("large.json", &*large, ThemeError::TooLarge),
        ] {
            let path = downloads.join(file);
            std::fs::write(&path, bytes).unwrap();
            assert_eq!(
                Appearance::import(&mut ui, &path),
                Err(sentence.to_string()),
                "{file}"
            );
        }
        for path in [downloads.join("gone.json"), downloads.clone()] {
            let refused = Appearance::import(&mut ui, &path).unwrap_err();
            assert!(
                refused.starts_with("That file could not be read: "),
                "{refused}"
            );
        }
        assert_eq!(stems(&ui), ["harbour"]);
        assert_eq!(files_in(&themes_of(dir.path())), ["harbour.json"]);
        assert_eq!(ui.appearance.problem, None);
    }

    #[test]
    fn an_export_can_be_imported_again() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "harbour.json", HARBOUR);
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        let harbour = Choice::User("harbour".into());
        let out = dir.path().join("shared.json");
        Appearance::export(&ui, &harbour, &out).unwrap();
        let again = Appearance::import(&mut ui, &out).unwrap();
        assert_eq!(again, Choice::User("harbour-2".into()));
        let resolved = |choice: &Choice| ui.appearance.theme(choice).unwrap().resolved();
        assert_eq!(resolved(&again), resolved(&harbour));
        for (built_in, name, id) in [
            (BuiltIn::Dark, "Dark", "dark"),
            (BuiltIn::Light, "Light", "light"),
        ] {
            let out = dir.path().join(format!("{id}.json"));
            Appearance::export(&ui, &Choice::BuiltIn(built_in), &out).unwrap();
            let value: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
            assert_eq!(value["colors"], serde_json::json!({}));
            assert_eq!(value["name"], name);
            assert_eq!(value["base"], id);
        }
        // A stem that names nothing is refused, and no file is made.
        let missing = dir.path().join("missing.json");
        assert_eq!(
            Appearance::export(&ui, &Choice::User("quay".into()), &missing),
            Err("That theme is no longer there.".to_owned())
        );
        assert!(!missing.exists());
        // An export writes over the file chosen, through a file beside it that is gone after.
        Appearance::export(&ui, &Choice::BuiltIn(BuiltIn::Dark), &out).unwrap();
        let written: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
        assert_eq!(written["name"], "Dark");
        assert_eq!(
            files_in(dir.path()),
            ["dark.json", "light.json", "mindrune", "shared.json"]
        );
        assert_eq!(
            files_in(&themes_of(dir.path())),
            ["harbour-2.json", "harbour.json"]
        );
    }

    #[test]
    fn an_export_never_writes_inside_claude_codes_folder() {
        let dir = tempfile::tempdir().unwrap();
        let claude = dir.path().join("claude");
        std::fs::create_dir(&claude).unwrap();
        let mut ui = demo::ui_with(None, Prefs::memory());
        ui.appearance.claude_dir = Some(claude.clone());
        let dark = Choice::BuiltIn(BuiltIn::Dark);
        let refused = Err("A theme cannot be saved inside Claude Code's folder.".to_owned());
        let other = dir.path().join("other");
        std::fs::create_dir(&other).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&claude, dir.path().join("link")).unwrap();
        for place in [
            claude.join("x.json"),
            claude.join("projects").join("x.json"),
            other.join("..").join("claude").join("x.json"),
            claude.clone(),
            #[cfg(unix)]
            dir.path().join("link").join("x.json"),
        ] {
            assert_eq!(Appearance::export(&ui, &dark, &place), refused, "{place:?}");
        }
        assert!(files_in(&claude).is_empty(), "nothing written there");
        Appearance::export(&ui, &dark, &other.join("x.json")).unwrap();
        assert_eq!(files_in(&other), ["x.json"]);
    }

    #[test]
    fn without_a_folder_everything_still_works_in_memory() {
        // Review Focus 5
        let mut ui = demo::ui_with(None, Prefs::memory());
        let clone = Appearance::clone_theme(&mut ui, &Choice::BuiltIn(BuiltIn::Dark));
        assert_eq!(clone, Choice::User("dark-copy".into()));
        let red = colour("#ff0000");
        Appearance::set_color(&mut ui, "dark-copy", ThemeKey::WindowBackground, Some(red));
        Appearance::rename(&mut ui, "dark-copy", "Quay");
        let theme = ui.appearance.theme(&clone).unwrap();
        assert_eq!(theme.get(ThemeKey::WindowBackground), Some(red));
        assert_eq!(theme.name(), "Quay");
        Appearance::write_due(&mut ui, 1.0);
        Appearance::write_due(&mut ui, 2.0);
        Appearance::write_all(&mut ui);
        assert_eq!(ui.appearance.problem, None);
        // An import and an export work too: they read and write where the user chose.
        let dir = tempfile::tempdir().unwrap();
        let chosen = dir.path().join("paper.json");
        std::fs::write(&chosen, PAPER).unwrap();
        let paper = Appearance::import(&mut ui, &chosen).unwrap();
        assert_eq!(paper, Choice::User("paper".into()));
        let out = dir.path().join("quay.json");
        Appearance::export(&ui, &clone, &out).unwrap();
        assert_eq!(files_in(dir.path()), ["paper.json", "quay.json"]);
        Appearance::delete(&mut ui, "dark-copy");
        assert_eq!(stems(&ui), ["paper"]);
        assert_eq!(ui.appearance.problem, None);
    }

    /// Makes the themes path of `dir` a file, so that no theme can be written.
    fn unwritable(dir: &Path) {
        let themes = themes_of(dir);
        if themes.exists() {
            std::fs::remove_dir_all(&themes).unwrap();
        }
        std::fs::write(&themes, "not a folder").unwrap();
    }

    /// Makes the themes path of `dir` an empty folder again.
    fn writable(dir: &Path) {
        std::fs::remove_file(themes_of(dir)).unwrap();
        std::fs::create_dir(themes_of(dir)).unwrap();
    }

    fn assert_unsaved(ui: &Ui) {
        let problem = ui.appearance.problem.clone().unwrap();
        assert!(
            problem.starts_with("The theme could not be saved: "),
            "{problem}"
        );
    }

    #[test]
    fn a_write_that_fails_says_so_and_keeps_the_change() {
        // Review Focus 5
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "harbour.json", HARBOUR);
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        unwritable(dir.path());
        let red = colour("#ff0000");
        Appearance::set_color(&mut ui, "harbour", ThemeKey::WindowBackground, Some(red));
        Appearance::write_all(&mut ui);
        assert_unsaved(&ui);
        let harbour = Choice::User("harbour".into());
        let theme = ui.appearance.theme(&harbour).unwrap();
        assert_eq!(theme.get(ThemeKey::WindowBackground), Some(red));
        // A clone and an import that cannot be written are kept for the run.
        ui.appearance.problem = None;
        let clone = Appearance::clone_theme(&mut ui, &Choice::BuiltIn(BuiltIn::Dark));
        assert_eq!(clone, Choice::User("dark-copy".into()));
        assert_eq!(ui.appearance.theme(&clone).unwrap().name(), "Dark copy");
        assert_unsaved(&ui);
        let chosen = dir.path().join("paper.json");
        std::fs::write(&chosen, PAPER).unwrap();
        let paper = Appearance::import(&mut ui, &chosen).unwrap();
        assert_eq!(paper, Choice::User("paper".into()));
        assert_eq!(stems(&ui), ["dark-copy", "harbour", "paper"]);
        // An export to a folder that is not there.
        let gone = dir.path().join("gone").join("harbour.json");
        let refused = Appearance::export(&ui, &harbour, &gone).unwrap_err();
        assert!(
            refused.starts_with("The theme could not be saved there: "),
            "{refused}"
        );
        assert!(!dir.path().join("gone").exists());
        // A delete that cannot remove the file keeps the theme.
        Appearance::delete(&mut ui, "harbour");
        let problem = ui.appearance.problem.clone().unwrap();
        assert!(
            problem.starts_with("The theme could not be deleted: "),
            "{problem}"
        );
        assert_eq!(stems(&ui), ["dark-copy", "harbour", "paper"]);
        // Once the folder can be written again, the polls alone do not try again; writing all
        // that waits does. The delete's line is no write's: it stays for the next action.
        writable(dir.path());
        for now in [1.0, 2.0, 3.0] {
            Appearance::write_due(&mut ui, now);
        }
        assert!(files_in(&themes_of(dir.path())).is_empty(), "no retry");
        Appearance::write_all(&mut ui);
        assert_eq!(ui.appearance.problem.as_deref(), Some(problem.as_str()));
        assert_eq!(
            files_in(&themes_of(dir.path())),
            ["dark-copy.json", "harbour.json", "paper.json"]
        );
        let written = on_disk(dir.path(), "harbour");
        assert_eq!(written.get(ThemeKey::WindowBackground), Some(red));
        assert_eq!(on_disk(dir.path(), "dark-copy").name(), "Dark copy");
        assert_eq!(on_disk(dir.path(), "paper").name(), "Paper");
    }

    #[test]
    fn a_failed_write_is_tried_again_at_the_next_change() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "harbour.json", HARBOUR);
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        unwritable(dir.path());
        let red = colour("#ff0000");
        Appearance::set_color(&mut ui, "harbour", ThemeKey::WindowBackground, Some(red));
        Appearance::write_due(&mut ui, 1.0);
        Appearance::write_due(&mut ui, 2.0);
        assert_unsaved(&ui);
        writable(dir.path());
        Appearance::write_due(&mut ui, 3.0);
        assert!(files_in(&themes_of(dir.path())).is_empty(), "no retry");
        let blue = colour("#0000ff");
        Appearance::set_color(&mut ui, "harbour", ThemeKey::WindowBackground, Some(blue));
        Appearance::write_due(&mut ui, 4.0);
        Appearance::write_due(&mut ui, 5.0);
        assert_eq!(ui.appearance.problem, None);
        let written = on_disk(dir.path(), "harbour");
        assert_eq!(written.get(ThemeKey::WindowBackground), Some(blue));
    }

    #[test]
    fn a_failed_write_s_line_stays_while_its_theme_waits() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "harbour.json", HARBOUR);
        put(dir.path(), "paper.json", PAPER);
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        // Harbour's file becomes a folder: its write fails, Paper's does not.
        let file = themes_of(dir.path()).join("harbour.json");
        std::fs::remove_file(&file).unwrap();
        std::fs::create_dir_all(file.join("in-the-way")).unwrap();
        let red = colour("#ff0000");
        Appearance::set_color(&mut ui, "harbour", ThemeKey::WindowBackground, Some(red));
        Appearance::write_all(&mut ui);
        assert_unsaved(&ui);
        let said = ui.appearance.problem.clone();
        Appearance::set_color(&mut ui, "paper", ThemeKey::Accent, Some(red));
        Appearance::write_due(&mut ui, 1.0);
        Appearance::write_due(&mut ui, 2.0);
        assert_eq!(
            on_disk(dir.path(), "paper").get(ThemeKey::Accent),
            Some(red)
        );
        assert_eq!(ui.appearance.problem, said, "Harbour still waits");
        // So after an action's own line is taken away, and after a delete.
        let clone = Appearance::clone_theme(&mut ui, &Choice::BuiltIn(BuiltIn::Light));
        assert_eq!(ui.appearance.problem, said, "after a clone");
        Appearance::delete(
            &mut ui,
            match &clone {
                Choice::User(stem) => stem,
                Choice::BuiltIn(_) => unreachable!(),
            },
        );
        assert_eq!(ui.appearance.problem, said, "after a delete");
        // Once Harbour is written, it goes.
        std::fs::remove_dir_all(&file).unwrap();
        Appearance::write_all(&mut ui);
        assert_eq!(ui.appearance.problem, None);
        assert_eq!(
            on_disk(dir.path(), "harbour").get(ThemeKey::WindowBackground),
            Some(red)
        );
    }

    #[test]
    fn a_theme_without_its_file_never_writes_over_one_that_came_meanwhile() {
        let dir = tempfile::tempdir().unwrap();
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        std::fs::create_dir_all(dir.path().join("mindrune")).unwrap();
        unwritable(dir.path());
        let clone = Appearance::clone_theme(&mut ui, &Choice::BuiltIn(BuiltIn::Dark));
        assert_eq!(clone, Choice::User("dark-copy".into()));
        // The folder comes back, with a file of the clone's name in it, put there by hand.
        writable(dir.path());
        let by_hand = r#"{"name": "By hand"}"#;
        put(dir.path(), "dark-copy.json", by_hand);
        let file = themes_of(dir.path()).join("dark-copy.json");
        Appearance::write_all(&mut ui);
        assert_unsaved(&ui);
        let red = colour("#ff0000");
        Appearance::set_color(&mut ui, "dark-copy", ThemeKey::WindowBackground, Some(red));
        Appearance::write_all(&mut ui);
        assert_unsaved(&ui);
        assert_eq!(std::fs::read(&file).unwrap(), by_hand.as_bytes());
        // Deleting the clone leaves that file alone too.
        Appearance::delete(&mut ui, "dark-copy");
        assert!(ui.appearance.themes.is_empty());
        assert_eq!(std::fs::read(&file).unwrap(), by_hand.as_bytes());
        // Once a new theme's file is made, later changes are written over it.
        let other = Appearance::clone_theme(&mut ui, &Choice::BuiltIn(BuiltIn::Light));
        assert_eq!(other, Choice::User("light-copy".into()));
        Appearance::set_color(&mut ui, "light-copy", ThemeKey::WindowBackground, Some(red));
        Appearance::write_all(&mut ui);
        assert_eq!(ui.appearance.problem, None);
        let written = on_disk(dir.path(), "light-copy");
        assert_eq!(written.get(ThemeKey::WindowBackground), Some(red));
    }

    #[test]
    fn a_new_theme_s_file_is_made_only_where_nothing_is() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "harbour.json", HARBOUR);
        let themes = themes_of(dir.path());
        let refused = store::write_new(&themes, "harbour", PAPER).unwrap_err();
        assert!(matches!(refused, store::Unwritten::Taken(_)), "{refused}");
        assert_eq!(
            std::fs::read(themes.join("harbour.json")).unwrap(),
            HARBOUR.as_bytes()
        );
        assert_eq!(files_in(&themes), ["harbour.json"], "no file left behind");
        store::write_new(&themes, "paper", PAPER).unwrap();
        assert_eq!(on_disk(dir.path(), "paper").name(), "Paper");
    }

    #[test]
    fn the_bundled_font_always_comes_after_the_chosen_one() {
        assert_eq!(
            Appearance::families(&Settings::default()),
            ("Inter".to_owned(), "IBM Plex Mono".to_owned())
        );
        let chosen = Settings {
            text_font: Some("Atkinson Hyperlegible".into()),
            ..Settings::default()
        };
        assert_eq!(
            Appearance::families(&chosen).0,
            "\"Atkinson Hyperlegible\", Inter"
        );
    }

    #[test]
    fn a_font_named_like_a_generic_family_is_that_font() {
        // Unquoted, `Serif` would be read as the generic family, and `FangSong` too.
        for name in ["Serif", "FangSong", "monospace"] {
            let chosen = Settings {
                text_font: Some(name.into()),
                code_font: Some(name.into()),
                ..Settings::default()
            };
            let (sans, mono) = Appearance::families(&chosen);
            assert_eq!(sans, format!("\"{name}\", Inter"));
            assert_eq!(mono, format!("\"{name}\", IBM Plex Mono"));
        }
    }

    #[test]
    fn a_font_is_kept_between_runs() {
        // The window's switch of families stays out of every other test's measuring.
        let _families = rune::text::with_families("Inter", "Inter");
        let dir = tempfile::tempdir().unwrap();
        let ui = demo::ui_with(None, prefs_in(dir.path()));
        let mut rt: Runtime<Ui> = testkit::runtime(ui, (1200.0, 800.0));
        testkit::step(&mut rt);
        rt.update(|ui, tx| {
            let (text, code) = (Some("Fira Sans".into()), Some("Fira Code".into()));
            Appearance::set_fonts(ui, text, code, tx);
        });
        testkit::step(&mut rt);
        let chosen = ("\"Fira Sans\", Inter", "\"Fira Code\", IBM Plex Mono");
        assert_eq!(rt.font_families(), chosen);
        let again = Appearance::open(&prefs_in(dir.path()), false);
        assert_eq!(again.settings.text_font.as_deref(), Some("Fira Sans"));
        assert_eq!(again.settings.code_font.as_deref(), Some("Fira Code"));
        let (sans, mono) = Appearance::families(&again.settings);
        assert_eq!((sans.as_str(), mono.as_str()), chosen);
        // The same fonts again write nothing and switch nothing.
        let file = dir.path().join("mindrune").join("prefs.json");
        std::fs::remove_file(&file).unwrap();
        rt.set_font_families("Inter", "Inter");
        rt.update(|ui, tx| {
            let (text, code) = (Some("Fira Sans".into()), Some("Fira Code".into()));
            Appearance::set_fonts(ui, text, code, tx);
        });
        testkit::step(&mut rt);
        assert!(!file.exists(), "nothing written");
        assert_eq!(rt.font_families(), ("Inter", "Inter"), "nothing switched");
    }

    /// A host that holds the appearance and its settings and nothing of a window.
    struct Bare {
        appearance: Appearance,
        prefs: Prefs,
    }

    impl Host for Bare {
        fn parts(&mut self) -> (&mut Appearance, &mut Prefs) {
            (&mut self.appearance, &mut self.prefs)
        }

        fn appearance(&self) -> &Appearance {
            &self.appearance
        }
    }

    #[test]
    fn the_appearance_works_for_any_host() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), "harbour.json", HARBOUR);
        let prefs = prefs_in(dir.path());
        let appearance = Appearance::open(&prefs, false);
        let mut host = Bare { appearance, prefs };
        let clone = Appearance::clone_theme(&mut host, &Choice::BuiltIn(BuiltIn::Dark));
        assert_eq!(clone, Choice::User("dark-copy".into()));
        let stems: Vec<&str> = host.appearance.themes.iter().map(|s| &*s.stem).collect();
        assert_eq!(stems, ["dark-copy", "harbour"]);
        let red = colour("#ff0000");
        Appearance::set_color(
            &mut host,
            "dark-copy",
            ThemeKey::WindowBackground,
            Some(red),
        );
        Appearance::rename(&mut host, "dark-copy", "Quay");
        Appearance::set_mode(&mut host, Mode::Dark);
        Appearance::use_theme(&mut host, &clone);
        Appearance::write_all(&mut host);
        let written = on_disk(dir.path(), "dark-copy");
        assert_eq!(written.name(), "Quay");
        assert_eq!(written.get(ThemeKey::WindowBackground), Some(red));
        assert!(host.prefs.get::<Value>(SETTINGS_KEY).is_some());
        let again = Appearance::open(&prefs_in(dir.path()), false);
        assert_eq!(again.settings.mode, Mode::Dark);
        assert_eq!(again.in_use(true), clone);
    }

    #[test]
    fn a_fresh_start_wears_slate_when_dark_and_light_when_light() {
        let dir = tempfile::tempdir().unwrap();
        let appearance = Appearance::open(&prefs_in(dir.path()), false);
        assert_eq!(appearance.in_use(true), Choice::BuiltIn(BuiltIn::Slate));
        assert_eq!(appearance.in_use(false), Choice::BuiltIn(BuiltIn::Light));
        let worn = appearance.look(true);
        assert_eq!(
            theme::drawn(&worn, ThemeKey::WindowBackground),
            colour("#1a212c")
        );
    }

    #[test]
    fn plain_dark_chosen_is_kept_as_dark_and_slate_as_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        Appearance::use_theme(&mut ui, &Choice::BuiltIn(BuiltIn::Dark));
        assert_eq!(ui.appearance.settings.dark.as_deref(), Some("dark"));
        assert_eq!(ui.appearance.in_use(true), Choice::BuiltIn(BuiltIn::Dark));
        let plain = theme::look(Base::Dark, &Resolved::default(), ui.appearance.text_size());
        assert!(Arc::ptr_eq(&ui.appearance.look(true), &plain), "plain Dark");
        let again = Appearance::open(&prefs_in(dir.path()), false);
        assert_eq!(again.settings.dark.as_deref(), Some("dark"));
        assert_eq!(again.in_use(true), Choice::BuiltIn(BuiltIn::Dark));
        Appearance::use_theme(&mut ui, &Choice::BuiltIn(BuiltIn::Slate));
        assert_eq!(ui.appearance.settings.dark, None);
        assert_eq!(ui.appearance.in_use(true), Choice::BuiltIn(BuiltIn::Slate));
        let again = Appearance::open(&prefs_in(dir.path()), false);
        assert_eq!(again.settings.dark, None);
        // Light is its side's default: kept as nothing too.
        Appearance::use_theme(&mut ui, &Choice::BuiltIn(BuiltIn::Light));
        assert_eq!(ui.appearance.settings.light, None);
    }

    #[test]
    fn a_slate_file_and_setting_from_before_give_the_built_in_slate() {
        // Review Focus 1
        let dir = tempfile::tempdir().unwrap();
        let old = r##"{"name": "Slate", "base": "dark",
            "colors": {"window.background": "#223344"}}"##;
        put(dir.path(), "slate.json", old);
        dark_named(dir.path(), "slate");
        let appearance = Appearance::open(&prefs_in(dir.path()), false);
        assert!(appearance.themes.iter().all(|s| s.stem != "slate"));
        assert_eq!(appearance.in_use(true), Choice::BuiltIn(BuiltIn::Slate));
        assert!(std::ptr::eq(&*appearance.look(true), theme::kit(true)));
    }

    #[test]
    fn a_users_dark_theme_still_starts_from_plain_dark() {
        let dir = tempfile::tempdir().unwrap();
        put(
            dir.path(),
            "bare.json",
            r#"{"name": "Bare", "base": "dark"}"#,
        );
        dark_named(dir.path(), "bare");
        let appearance = Appearance::open(&prefs_in(dir.path()), false);
        assert_eq!(appearance.in_use(true), Choice::User("bare".into()));
        let worn = appearance.look(true);
        let plain = theme::look(Base::Dark, &Resolved::default(), appearance.text_size());
        assert_eq!(worn.kit.c.page, plain.kit.c.page);
        assert_ne!(worn.kit.c.page, theme::kit(true).kit.c.page);
    }

    #[test]
    fn the_way_back_from_plain_dark_chooses_slate_and_clears_the_setting() {
        // Review Focus 4
        let dir = tempfile::tempdir().unwrap();
        dark_named(dir.path(), "dark");
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        assert_eq!(ui.appearance.in_use(true), Choice::BuiltIn(BuiltIn::Dark));
        Appearance::open_screen(&mut ui, true);
        let screen = ui.appearance.screen.as_ref().unwrap();
        assert_eq!(screen.selected, Choice::BuiltIn(BuiltIn::Dark));
        Appearance::back_to_built_in(&mut ui, true);
        let screen = ui.appearance.screen.as_ref().unwrap();
        assert_eq!(screen.selected, Choice::BuiltIn(BuiltIn::Slate));
        assert_eq!(ui.appearance.settings.dark, None);
        let again = Appearance::open(&prefs_in(dir.path()), false);
        assert_eq!(again.settings.dark, None, "written");
        // Slate chosen and in use: the way back chooses it again and writes nothing.
        let kept = prefs_in(dir.path()).get::<Value>(SETTINGS_KEY);
        Appearance::back_to_built_in(&mut ui, true);
        let screen = ui.appearance.screen.as_ref().unwrap();
        assert_eq!(screen.selected, Choice::BuiltIn(BuiltIn::Slate));
        assert_eq!(ui.appearance.settings.dark, None);
        assert_eq!(
            prefs_in(dir.path()).get::<Value>(SETTINGS_KEY),
            kept,
            "nothing written"
        );
    }

    #[test]
    fn default_theme_wears_slate_when_dark() {
        let dir = tempfile::tempdir().unwrap();
        dark_named(dir.path(), "dark");
        let mut appearance = Appearance::open(&prefs_in(dir.path()), false);
        assert_eq!(appearance.worn(true), Choice::BuiltIn(BuiltIn::Dark));
        appearance.wear_built_in();
        assert_eq!(appearance.worn(true), Choice::BuiltIn(BuiltIn::Slate));
        assert_eq!(appearance.worn(false), Choice::BuiltIn(BuiltIn::Light));
        assert!(std::ptr::eq(&*appearance.look(true), theme::kit(true)));
        assert_eq!(appearance.settings.dark.as_deref(), Some("dark"), "kept");
        // Asked for by a later launch with the screen open on plain Dark: Slate is chosen.
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        Appearance::open_screen(&mut ui, true);
        Appearance::wear_built_in_now(&mut ui);
        let screen = ui.appearance.screen.as_ref().unwrap();
        assert_eq!(screen.selected, Choice::BuiltIn(BuiltIn::Slate));
    }

    #[test]
    fn slate_cloned_is_a_whole_copy_and_exported_the_same() {
        let dir = tempfile::tempdir().unwrap();
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        let copy = Appearance::clone_theme(&mut ui, &Choice::BuiltIn(BuiltIn::Slate));
        assert_eq!(copy, Choice::User("slate-copy".into()));
        let theme = ui.appearance.theme(&copy).unwrap();
        assert_eq!(theme.name(), "Slate copy");
        assert_eq!(theme.base(), Base::Dark);
        assert_eq!(theme.resolved(), *BuiltIn::Slate.resolved());
        assert_eq!(
            on_disk(dir.path(), "slate-copy").resolved(),
            theme.resolved()
        );
        let out = dir.path().join("slate.json");
        Appearance::export(&ui, &Choice::BuiltIn(BuiltIn::Slate), &out).unwrap();
        let exported = Theme::parse(&std::fs::read(&out).unwrap(), "slate").unwrap();
        assert_eq!(exported.name(), "Slate");
        assert_eq!(exported.base(), Base::Dark);
        assert_eq!(exported.resolved(), *BuiltIn::Slate.resolved());
    }

    #[test]
    fn a_theme_named_slate_comes_in_beside_the_built_in_one() {
        // Review Focus 3
        let dir = tempfile::tempdir().unwrap();
        let mut ui = demo::ui_with(None, prefs_in(dir.path()));
        let downloads = dir.path().join("downloads");
        std::fs::create_dir(&downloads).unwrap();
        let chosen = downloads.join("mine.json");
        std::fs::write(&chosen, r#"{"name": "Slate", "base": "dark"}"#).unwrap();
        let imported = Appearance::import(&mut ui, &chosen).unwrap();
        assert_eq!(imported, Choice::User("slate-theme".into()));
        assert_eq!(ui.appearance.theme(&imported).unwrap().name(), "Slate");
        assert_eq!(files_in(&themes_of(dir.path())), ["slate-theme.json"]);
    }
}
