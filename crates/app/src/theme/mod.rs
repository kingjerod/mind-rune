//! Colours and sizes. The plain look of each base is the kit's neutral one, following the
//! system's light or dark setting; the only colours named here are the black of the two scrims,
//! the grey of a neutral button in either setting and the icon's green and orange, with what is
//! written on them. The window reads them from a [`Look`]: the kit, with the colours the app
//! draws itself beside it. A theme's colours, a built-in one's such as Slate's or a user's, are
//! laid over the plain look of its base ([`look`]).

mod apply;

pub use apply::{bundled_font, color, drawn, grown, scale, scaled_font};

use std::collections::HashMap;
use std::ops::Deref;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, OnceLock, PoisonError, Weak};

use mr_core::theme::{Base, BuiltIn, Resolved, held_size};
use mr_core::{Level, Mark};
use rune::{Color, oklch};
use rune_kit::{Kit, MarkdownStyle};

/// The height of a usage line's bar.
pub const USAGE_BAR_HEIGHT: f32 = 4.0;

/// The widest the sign-in screens' text runs.
pub const SCREEN_WIDTH: f32 = 420.0;

/// The size of the window's text, in points, while the user has chosen none.
const TEXT_SIZE: f32 = 13.0;

/// How strong the scrim under a dialog is in the dark setting: black at this share.
const DARK_SCRIM: f32 = 0.6;

/// How light a neutral button is in the dark setting, as `oklch` takes it. The kit's own is a
/// card's fill (0.232), so a button on a card showed by its faint edge alone.
const DARK_BUTTON: f32 = 0.34;

/// How light a neutral button is in the light setting: the kit's own is a card's white.
const LIGHT_BUTTON: f32 = 0.92;

/// What the window is drawn in: the kit, which a look reads as, and the colours the app draws
/// itself, which the kit does not hold.
pub struct Look {
    pub kit: Kit,
    /// One number for each look made, never reused in a run, not by a look made again for the
    /// same theme either: a row built in one look is built again in another.
    pub id: u64,
    pub ready: Pair,
    pub needs_input: Pair,
    /// The fill and the writing of the user's messages.
    pub user_message: Pair,
    /// The fill and the writing of the field one types in.
    pub input: Pair,
    /// The fill and the writing of tool output.
    pub code: Pair,
    /// For every Markdown the app builds.
    pub markdown: MarkdownStyle,
    /// The keyboard focus ring when a theme sets it; else the toolkit's own.
    pub focus: Option<Color>,
    /// The token colours of code, which `markdown` was given: kept to be read back.
    syntax: rune_kit::syntax::SyntaxTheme,
    /// The kits whose muted icon colour is the ink of the ready pair and of the needs input
    /// one, made on first use ([`Look::inked`]).
    inked: [OnceLock<Kit>; 2],
    /// Counts the look among those alive that its thread made ([`live_looks`]).
    #[cfg(test)]
    _counted: counted::Counted,
}

impl Deref for Look {
    type Target = Kit;

    fn deref(&self) -> &Kit {
        &self.kit
    }
}

impl Look {
    /// This look's kit with its muted icon colour set to the ink of `mark`'s pair, built once
    /// for each pair; none for a mark that has no pair. The kit's icon buttons take their
    /// icon's colour from the kit, so one on a bar the pair fills, a tile's close button, is
    /// built from this. It is keyed by the mark, so no other pair can be asked for.
    pub fn inked(&self, mark: Mark) -> Option<&Kit> {
        let pair = pair_of(self, mark)?;
        let slot = usize::from(mark == Mark::NeedsYou);
        Some(self.inked[slot].get_or_init(|| {
            let mut inked = self.kit.clone();
            inked.c.icon_muted = pair.ink;
            inked
        }))
    }

    /// The colours of the tray icon's dot, in sRGB: the fills of the two pairs.
    pub fn dots(&self) -> Dots {
        Dots {
            ready: bytes(self.ready.fill),
            needs_input: bytes(self.needs_input.fill),
        }
    }
}

/// The colours of the tray icon's dot, in sRGB: while a session is ready, and while one needs
/// input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dots {
    pub ready: [u8; 3],
    pub needs_input: [u8; 3],
}

/// The built-in look for this setting: the look of the setting's default built-in theme,
/// Slate when dark and Light when light, at the text size the window has while none is chosen.
/// It is kept for the rest of the run.
pub fn kit(dark: bool) -> &'static Look {
    static DARK: OnceLock<Arc<Look>> = OnceLock::new();
    static LIGHT: OnceLock<Arc<Look>> = OnceLock::new();
    let cell = if dark { &DARK } else { &LIGHT };
    cell.get_or_init(|| {
        let built_in = default_for(dark);
        look(built_in.base(), built_in.resolved(), TEXT_SIZE)
    })
}

/// The built-in look for this setting at 13 points, every text style of it naming the bundled
/// fonts ([`bundled_font`]): the colours and the sizes of [`kit`], in fonts the settings do not
/// reach. A new one each call, with a number of its own.
pub fn bundled(dark: bool) -> Look {
    let built_in = default_for(dark);
    apply::bundled(built_in.base(), built_in.resolved())
}

/// The default built-in theme of the dark setting, or the light one.
fn default_for(dark: bool) -> BuiltIn {
    BuiltIn::default_for(if dark { Base::Dark } else { Base::Light })
}

/// A look in the map of those made: a built-in theme's, kept for the rest of the run, or a
/// user's theme's, kept while something wears it.
enum Made {
    BuiltIn(Arc<Look>),
    Themed(Weak<Look>),
}

impl Made {
    /// The look, while it is alive.
    fn alive(&self) -> Option<Arc<Look>> {
        match self {
            Made::BuiltIn(look) => Some(Arc::clone(look)),
            Made::Themed(look) => look.upgrade(),
        }
    }
}

/// The looks made, by their base, their resolved theme and their text size's bits.
type Looks = HashMap<(Base, Resolved, u32), Made>;

/// The built-in looks, and the themed ones that may still be worn ([`look`]).
static LOOKS: LazyLock<Mutex<Looks>> = LazyLock::new(Mutex::default);

/// The look of `resolved` over the plain look of `base`, with text of `text_size` points.
/// Equal arguments give the same look for as long as something wears it; one nothing wears is
/// freed, and the next call for it makes another. The looks of the built-in themes (Slate, Dark
/// and Light over their bases) at each size the settings hold are kept for the rest of the run.
pub fn look(base: Base, resolved: &Resolved, text_size: f32) -> Arc<Look> {
    #[cfg(test)]
    counted::asked();
    // A panic while the map was held leaves it whole: an entry is in it or not.
    let mut looks = LOOKS.lock().unwrap_or_else(PoisonError::into_inner);
    let key = (base, resolved.clone(), text_size.to_bits());
    if let Some(alive) = looks.get(&key).and_then(Made::alive) {
        return alive;
    }
    // The looks nothing wears any more are forgotten as new ones are made.
    looks.retain(|_, made| match made {
        Made::BuiltIn(_) => true,
        Made::Themed(look) => look.strong_count() > 0,
    });
    let made = Arc::new(apply::themed(base, resolved, text_size));
    let built_in = BuiltIn::ALL
        .into_iter()
        .any(|built_in| built_in.base() == base && built_in.resolved() == resolved)
        && held_size(f64::from(text_size)) == text_size;
    let entry = if built_in {
        Made::BuiltIn(Arc::clone(&made))
    } else {
        Made::Themed(Arc::downgrade(&made))
    };
    looks.insert(key, entry);
    made
}

/// How many looks this thread made are alive now, wherever they are held.
#[cfg(test)]
pub fn live_looks() -> usize {
    counted::live()
}

/// How many looks this thread has made.
#[cfg(test)]
pub fn made_looks() -> u64 {
    counted::made()
}

/// How many times this thread asked for a look ([`look`]).
#[cfg(test)]
pub fn looks_asked() -> u64 {
    counted::asked_so_far()
}

/// How many looks the map holds, alive or not yet forgotten.
#[cfg(test)]
fn looks_in_map() -> usize {
    LOOKS.lock().unwrap_or_else(PoisonError::into_inner).len()
}

/// The looks made and asked for on each thread, for tests. A test's window is made and drawn
/// on the test's own thread, so the tests running beside it do not move its counts.
#[cfg(test)]
mod counted {
    use std::cell::Cell;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    thread_local! {
        static LIVE: Arc<AtomicUsize> = Arc::default();
        static MADE: Cell<u64> = const { Cell::new(0) };
        static ASKED: Cell<u64> = const { Cell::new(0) };
    }

    /// A look's place among those alive that its thread made: given back when the look is
    /// dropped, on whichever thread that is.
    pub struct Counted(Arc<AtomicUsize>);

    impl Counted {
        pub fn new() -> Counted {
            MADE.with(|made| made.set(made.get() + 1));
            LIVE.with(|live| {
                live.fetch_add(1, Ordering::SeqCst);
                Counted(Arc::clone(live))
            })
        }
    }

    impl Drop for Counted {
        fn drop(&mut self) {
            self.0.fetch_sub(1, Ordering::SeqCst);
        }
    }

    pub fn asked() {
        ASKED.with(|asked| asked.set(asked.get() + 1));
    }

    pub fn live() -> usize {
        LIVE.with(|live| live.load(Ordering::SeqCst))
    }

    pub fn made() -> u64 {
        MADE.with(Cell::get)
    }

    pub fn asked_so_far() -> u64 {
        ASKED.with(Cell::get)
    }
}

/// A number no look had before in this run.
fn next_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// The kit of the plain look of `base`: the kit's neutral theme. In the dark setting the
/// scrim under a dialog is stronger than the kit's own: black at 30% hardly shows on a dark
/// window, and the dialog's edge was hard to find. A neutral button is a grey that stands apart
/// from a card in either setting ([`DARK_BUTTON`], [`LIGHT_BUTTON`]), in the kit's hue.
fn built_in(base: Base) -> Kit {
    let dark = base == Base::Dark;
    let mut kit = Kit::neutral(dark);
    if dark {
        kit.c.scrim = Color::BLACK.alpha(DARK_SCRIM);
    }
    let button = if dark { DARK_BUTTON } else { LIGHT_BUTTON };
    kit.c.bg_button_neutral = oklch(button, 0.005, 265.0);
    kit
}

/// What lies between the window and a picture open large over it: black at 70%, the same in
/// both settings, so the window behind reads as behind.
pub fn viewer_scrim() -> Color {
    Color::BLACK.alpha(0.7)
}

/// A usage line's colour: muted while normal, then the kit's warning and danger colours.
pub fn level_color(kit: &Kit, level: Level) -> Color {
    match level {
        Level::Normal => kit.c.text_muted,
        Level::Warning => kit.c.warning.fg,
        Level::Alarm => kit.c.danger.fg,
    }
}

/// The green of the icon's hexagon, in sRGB: a session that is ready.
const READY_RGB: [u8; 3] = [0x24, 0x6b, 0x43];

/// The orange of the icon's rays, in sRGB: a session that needs input.
const NEEDS_INPUT_RGB: [u8; 3] = [0xf3, 0x92, 0x2e];

/// The near white written on the green.
const LIGHT_INK_RGB: [u8; 3] = [0xf7, 0xf7, 0xf7];

/// The near black written on the orange.
const DARK_INK_RGB: [u8; 3] = [0x1f, 0x1f, 0x1f];

/// A fill and the colour of what is written on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pair {
    pub fill: Color,
    pub ink: Color,
}

/// A session that is ready: the green of the icon's hexagon, with light writing.
fn ready() -> Pair {
    Pair {
        fill: srgb(READY_RGB),
        ink: srgb(LIGHT_INK_RGB),
    }
}

/// A session that needs input: the orange of the icon's rays, with dark writing.
fn needs_input() -> Pair {
    Pair {
        fill: srgb(NEEDS_INPUT_RGB),
        ink: srgb(DARK_INK_RGB),
    }
}

/// The pair of a mark in `look`, when it has one. Working and no mark have none.
pub fn pair_of(look: &Look, mark: Mark) -> Option<Pair> {
    match mark {
        Mark::Finished => Some(look.ready),
        Mark::NeedsYou => Some(look.needs_input),
        Mark::Working | Mark::None => None,
    }
}

/// The contrast between two colours, as WCAG counts it: from 1 for the same colour to 21 for
/// black on white. A `Color` holds linear light, so its luminance is WCAG's relative one.
pub fn contrast(a: Color, b: Color) -> f32 {
    let (a, b) = (a.luminance() + 0.05, b.luminance() + 0.05);
    a.max(b) / a.min(b)
}

/// The opaque colour of sRGB bytes.
fn srgb([r, g, b]: [u8; 3]) -> Color {
    apply::color(mr_core::theme::color::Rgba([r, g, b, 0xff]))
}

/// The sRGB bytes of a colour, its alpha left out: [`srgb`] the other way.
fn bytes(color: Color) -> [u8; 3] {
    let [r, g, b, _] = apply::rgba(color).0;
    [r, g, b]
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use mr_core::theme::color::Rgba;
    use mr_core::theme::keys::Key;
    use mr_core::theme::{BuiltIn, Theme};

    use super::*;

    #[test]
    fn the_scrims_are_dark_enough_to_set_what_lies_over_the_window_apart() {
        let black = |color: Color| (color.r, color.g, color.b) == (0.0, 0.0, 0.0);
        let (dark, light) = (kit(true).c.scrim, kit(false).c.scrim);
        assert!(black(dark) && black(light));
        assert!(dark.a >= 0.5, "the dialog's edge shows on a dark window");
        assert_eq!(light, Kit::neutral(false).c.scrim, "the kit's own");
        // Under a picture, the same in both settings and stronger than under a dialog.
        let viewer = viewer_scrim();
        assert!(black(viewer));
        assert!((viewer.a - 0.7).abs() < 1e-6);
        assert!(viewer.a > dark.a && viewer.a > light.a);
    }

    #[test]
    fn a_neutral_button_stands_apart_in_either_setting() {
        let dark = kit(true);
        let button = dark.c.bg_button_neutral;
        for under in [dark.c.bg_base, dark.c.page] {
            assert!(
                button.luminance() > under.luminance(),
                "lighter than {under:?}"
            );
            let ratio = contrast(button, under);
            assert!(ratio >= 1.3, "a contrast of {ratio} with {under:?}");
        }
        assert!(contrast(button, dark.c.text_base) >= 4.5, "its label reads");
        // In the light setting it is darker than a card, and than the page beside one.
        let light = kit(false);
        let button = light.c.bg_button_neutral;
        assert!(contrast(button, light.c.bg_base) >= 1.2);
        assert!(button.luminance() < light.c.page.luminance());
        assert!(
            contrast(button, light.c.text_base) >= 4.5,
            "its label reads"
        );
    }

    #[test]
    fn the_pairs_can_be_read() {
        for pair in [ready(), needs_input()] {
            let ratio = contrast(pair.fill, pair.ink);
            assert!(ratio >= 4.5, "{pair:?} has a contrast of {ratio}");
            assert_eq!(contrast(pair.ink, pair.fill), ratio, "either way round");
        }
        assert!((contrast(Color::BLACK, Color::WHITE) - 21.0).abs() < 1e-3);
        assert!(ready().ink.luminance() > 0.8, "light writing on the green");
        assert!(
            needs_input().ink.luminance() < 0.05,
            "dark writing on the orange"
        );
    }

    #[test]
    fn the_fills_are_the_icons_colours() {
        let bytes = |color: Color| {
            assert_eq!(color.a, 1.0);
            [color.r, color.g, color.b].map(|c| rune::color::srgb_encode(c) * 255.0)
        };
        let icon: [(Color, [u8; 3]); 2] = [
            (ready().fill, [0x24, 0x6b, 0x43]),
            (needs_input().fill, [0xf3, 0x92, 0x2e]),
        ];
        for (fill, icon) in icon {
            for (found, want) in bytes(fill).into_iter().zip(icon) {
                assert!(
                    (found - f32::from(want)).abs() < 0.5,
                    "{fill:?} is {icon:02x?}"
                );
            }
        }
    }

    #[test]
    fn the_inked_kits_are_made_once() {
        let of = |dark, mark| kit(dark).inked(mark).expect("a mark with a pair");
        for dark in [true, false] {
            for mark in [Mark::Finished, Mark::NeedsYou] {
                let pair = pair_of(kit(dark), mark).unwrap();
                let inked = of(dark, mark);
                assert!(std::ptr::eq(inked, of(dark, mark)), "made once");
                assert_eq!(inked.c.icon_muted, pair.ink);
                assert_eq!(inked.dark, dark);
                assert_eq!(inked.c.hover, kit(dark).c.hover, "the rest is the theme's");
            }
            assert!(!std::ptr::eq(
                of(dark, Mark::Finished),
                of(dark, Mark::NeedsYou)
            ));
            // A mark with no pair has no kit of its own: nothing can land in another's slot.
            assert!(kit(dark).inked(Mark::Working).is_none());
            assert!(kit(dark).inked(Mark::None).is_none());
        }
        assert!(!std::ptr::eq(
            of(true, Mark::Finished),
            of(false, Mark::Finished)
        ));
    }

    #[test]
    fn the_built_in_looks_are_made_once_and_differ() {
        assert!(std::ptr::eq(kit(true), kit(true)), "made once");
        assert!(std::ptr::eq(kit(false), kit(false)), "made once");
        assert_ne!(kit(true).id, kit(false).id);
        for dark in [true, false] {
            assert_eq!(kit(dark).dark, dark);
        }
    }

    #[test]
    fn a_look_carries_the_pairs_and_the_dots() {
        // Plain Dark, which keeps the icon's own green and orange.
        let plain = look(Base::Dark, &Resolved::default(), TEXT_SIZE);
        let look = &*plain;
        assert_eq!(pair_of(look, Mark::Finished), Some(look.ready));
        assert_eq!(pair_of(look, Mark::NeedsYou), Some(look.needs_input));
        assert_eq!(pair_of(look, Mark::Working), None);
        assert_eq!(look.dots().ready, [0x24, 0x6b, 0x43]);
        assert_eq!(look.dots().needs_input, [0xf3, 0x92, 0x2e]);
        assert_eq!(
            look.inked(Mark::Finished).unwrap().c.icon_muted,
            look.ready.ink
        );
    }

    /// A dark theme no other test makes: code's punctuation in `own`, a colour only the test
    /// that passes it uses, and the accent the `n`th of many. Looks are counted on the thread
    /// that made them, and no other test's thread can be handed one of these and hold it.
    fn only_here(own: [u8; 3], n: u16) -> Resolved {
        let [r, g, b] = own;
        let [hi, lo] = n.to_be_bytes();
        let mut theme = Theme::new("Harbour", Base::Dark);
        theme.set(Key::SyntaxPunctuation, Some(Rgba([r, g, b, 0xff])));
        theme.set(Key::Accent, Some(Rgba([0x40, hi, lo, 0xff])));
        theme.resolved()
    }

    #[test]
    fn a_look_nothing_wears_is_freed() {
        let before = live_looks();
        for n in 0..500 {
            let made = look(Base::Dark, &only_here([0x01, 0x02, 0x03], n), 13.0);
            assert!(live_looks() <= before + 1, "{n}: {}", live_looks());
            drop(made);
        }
        assert_eq!(live_looks(), before, "every one is gone");
        // The map forgets them as it goes: it is not 500 entries long.
        assert!(looks_in_map() < 200, "{}", looks_in_map());
    }

    #[test]
    fn equal_arguments_give_the_same_look_while_it_lives() {
        let theme = only_here([0x04, 0x05, 0x06], 0);
        let one = look(Base::Dark, &theme, 13.0);
        let two = look(Base::Dark, &theme, 13.0);
        assert!(Arc::ptr_eq(&one, &two));
        assert_eq!(one.id, two.id);
        let id = one.id;
        drop((one, two));
        let again = look(Base::Dark, &theme, 13.0);
        assert_ne!(again.id, id, "made again, with a number of its own");
    }

    #[test]
    fn the_built_in_looks_stay() {
        let (dark, light) = (kit(true), kit(false));
        let ids = (dark.id, light.id);
        let at_16 = look(Base::Dark, &Resolved::default(), 16.0).id;
        for n in 0..500 {
            drop(look(Base::Dark, &only_here([0x07, 0x08, 0x09], n), 13.0));
        }
        assert!(std::ptr::eq(kit(true), dark) && std::ptr::eq(kit(false), light));
        assert_eq!((kit(true).id, kit(false).id), ids);
        assert!(std::ptr::eq(
            &*look(Base::Dark, BuiltIn::Slate.resolved(), 13.0),
            dark
        ));
        // At another size too, though nothing held it.
        assert_eq!(look(Base::Dark, &Resolved::default(), 16.0).id, at_16);
    }

    #[test]
    fn the_dark_built_in_look_is_slates() {
        let slate = Rgba::parse("#1a212c").unwrap();
        assert_eq!(drawn(kit(true), Key::WindowBackground), slate);
        assert_eq!(drawn(&bundled(true), Key::WindowBackground), slate);
        let slates = look(Base::Dark, BuiltIn::Slate.resolved(), TEXT_SIZE);
        assert!(std::ptr::eq(kit(true), &*slates));
        let light = look(Base::Light, &Resolved::default(), TEXT_SIZE);
        assert!(std::ptr::eq(kit(false), &*light), "Light as it was");
        assert_eq!(
            drawn(&bundled(false), Key::WindowBackground),
            drawn(kit(false), Key::WindowBackground)
        );
    }

    #[test]
    fn only_ready_and_needs_input_have_a_pair() {
        // Plain Dark and Light, which keep the icon's own green and orange.
        let plain = look(Base::Dark, &Resolved::default(), TEXT_SIZE);
        for look in [&*plain, kit(false)] {
            assert_eq!(pair_of(look, Mark::Finished), Some(ready()));
            assert_eq!(pair_of(look, Mark::NeedsYou), Some(needs_input()));
            assert_eq!(pair_of(look, Mark::Working), None);
            assert_eq!(pair_of(look, Mark::None), None);
        }
    }
}
