//! A resolved theme laid over the plain look of its base: where each key's colour lands.
//!
//! A key the theme leaves out leaves what it colours as the plain look has it. The look's own
//! colours, the pairs, the code's colours and the token colours start from the plain kit, never
//! from the themed one, so a key changes only what follows it.

use std::sync::OnceLock;

use mr_core::theme::color::Rgba;
use mr_core::theme::keys::Key;
use mr_core::theme::{Base, Resolved};
use rune::color::{srgb_decode, srgb_encode};
use rune::{Color, Family, TextStyle};
use rune_kit::syntax::{Syntax, SyntaxTheme};
use rune_kit::{Kit, MarkdownStyle, Type};

use super::{Look, Pair, built_in, needs_input, next_id, ready};

/// The size of text the kit's type is made for, in points: its `ui` style's.
const KIT_SIZE: f32 = 13.0;

/// Each key of code's tokens, and the kind of token it colours.
const TOKENS: [(Key, Syntax); 8] = [
    (Key::SyntaxKeyword, Syntax::Keyword),
    (Key::SyntaxString, Syntax::String),
    (Key::SyntaxNumber, Syntax::Number),
    (Key::SyntaxComment, Syntax::Comment),
    (Key::SyntaxType, Syntax::Type),
    (Key::SyntaxFunction, Syntax::Function),
    (Key::SyntaxProperty, Syntax::Property),
    (Key::SyntaxPunctuation, Syntax::Punctuation),
];

/// The colour of sRGB bytes with a straight alpha. A `Color` holds linear light, so each byte
/// is decoded; [`rgba`] gives the same bytes back.
pub fn color(rgba: Rgba) -> Color {
    let [r, g, b, a] = rgba.0.map(|byte| f32::from(byte) / 255.0);
    Color {
        r: srgb_decode(r),
        g: srgb_decode(g),
        b: srgb_decode(b),
        a,
    }
}

/// The sRGB bytes of a colour, with its alpha: [`color`] the other way.
pub fn rgba(color: Color) -> Rgba {
    let byte = |share: f32| (share * 255.0).round().clamp(0.0, 255.0) as u8;
    Rgba([
        byte(srgb_encode(color.r)),
        byte(srgb_encode(color.g)),
        byte(srgb_encode(color.b)),
        byte(color.a),
    ])
}

/// The colour the window draws for `key` in `look`, whether a theme set it or not: the first
/// thing the key colours.
pub fn drawn(look: &Look, key: Key) -> Rgba {
    let c = &look.c;
    let colour = match key {
        Key::WindowBackground => c.page,
        Key::Foreground => c.text_base,
        Key::DescriptionForeground => c.text_muted,
        Key::Border => c.border_base,
        Key::Accent => c.bg_accent,
        Key::FocusBorder => c.border_focus,
        Key::ErrorForeground => c.danger.fg,
        Key::WarningForeground => c.warning.fg,
        Key::SuccessForeground => c.success.fg,
        Key::TileBackground => c.bg_base,
        Key::MenuBackground => c.layer_01,
        Key::UserMessageBackground => look.user_message.fill,
        Key::UserMessageForeground => look.user_message.ink,
        Key::InputBackground => look.input.fill,
        Key::InputForeground => look.input.ink,
        Key::ButtonBackground => c.bg_contrast,
        Key::ButtonForeground => c.text_contrast,
        Key::ButtonSecondaryBackground => c.bg_button_neutral,
        Key::StatusReadyBackground => look.ready.fill,
        Key::StatusReadyForeground => look.ready.ink,
        Key::StatusNeedsInputBackground => look.needs_input.fill,
        Key::StatusNeedsInputForeground => look.needs_input.ink,
        Key::CodeBackground => look.code.fill,
        Key::CodeForeground => look.code.ink,
        Key::SyntaxKeyword
        | Key::SyntaxString
        | Key::SyntaxNumber
        | Key::SyntaxComment
        | Key::SyntaxType
        | Key::SyntaxFunction
        | Key::SyntaxProperty
        | Key::SyntaxPunctuation => {
            let (_, kind) = TOKENS
                .iter()
                .find(|(token, _)| *token == key)
                .expect("every key of a token is in TOKENS");
            look.syntax.color(*kind)
        }
    };
    rgba(colour)
}

/// `style` for text of `text_size` points: its size times `text_size / 13`, and its line height
/// times it rounded to half a point. At 13 it is `style` as it is.
pub fn scaled_font(style: TextStyle, text_size: f32) -> TextStyle {
    if text_size == KIT_SIZE {
        return style;
    }
    // Multiplied before it is divided, so that 13 points at 16 is 16 exactly.
    let grown = |points: f32| points * text_size / KIT_SIZE;
    TextStyle {
        size: grown(style.size),
        line_height: (grown(style.line_height) * 2.0).round() / 2.0,
        ..style
    }
}

/// The kit's type `ty` for text of `text_size` points: each of its styles [`scaled_font`].
pub fn scaled(ty: Type, text_size: f32) -> Type {
    each(ty, |style| scaled_font(style, text_size))
}

/// `style` naming the bundled font of its slot, `Inter` or `IBM Plex Mono`, rather than the
/// slot itself, which the fonts chosen in the settings are put behind: a style of the mono slot
/// or of the system's monospaced font names IBM Plex Mono, one of the sans slot Inter, and one
/// that names a font keeps it.
pub fn bundled_font(style: TextStyle) -> TextStyle {
    let (sans, mono) = rune_theme_opencode::FAMILIES;
    let family = match style.family {
        Family::Sans => Family::Named(sans),
        Family::Mono | Family::SystemMono => Family::Named(mono),
        named @ Family::Named(_) => named,
    };
    TextStyle { family, ..style }
}

/// The kit's type `ty` with each of its styles [`bundled_font`].
fn bundled_type(ty: Type) -> Type {
    each(ty, bundled_font)
}

/// The kit's type `ty` with `f` made of each of its styles.
fn each(ty: Type, f: impl Fn(TextStyle) -> TextStyle) -> Type {
    Type {
        ui: f(ty.ui),
        ui_medium: f(ty.ui_medium),
        ui_compact: f(ty.ui_compact),
        small: f(ty.small),
        small_medium: f(ty.small_medium),
        body: f(ty.body),
        body_medium: f(ty.body_medium),
        text_small: f(ty.text_small),
        text_small_medium: f(ty.text_small_medium),
        text_xsmall: f(ty.text_xsmall),
        text_xsmall_medium: f(ty.text_xsmall_medium),
        mono: f(ty.mono),
    }
}

/// How much larger than the kit's own `kit`'s text is: 1 at 13 points.
pub fn scale(kit: &Kit) -> f32 {
    kit.ty.ui.size / KIT_SIZE
}

/// A height of `points` with 13-point text, grown with `kit`'s text and rounded to a whole
/// point: a row with room round its text, which does not land on a fraction that blurs.
pub fn grown(kit: &Kit, points: f32) -> f32 {
    (points * scale(kit)).round()
}

/// The fonts Markdown is drawn in, its diagrams' included.
struct MarkdownFonts {
    body: TextStyle,
    headings: [TextStyle; 4],
    code_block: TextStyle,
    diagram: TextStyle,
}

/// The fonts of Markdown for text of `text_size` points, from the kit's type `ty` for 13: the
/// kit's own for 13 (copied from `MarkdownStyle::from_kit` in
/// `crates/rune-kit/src/markdown/style.rs` in the Rune checkout, which sets them as numbers),
/// each [`scaled_font`]. At any other size a heading is never smaller than the body; at 13 the
/// kit's third and fourth (13 points) stay under its body (14), as they are today.
fn markdown_fonts(ty: &Type, text_size: f32) -> MarkdownFonts {
    let body = TextStyle {
        line_height: 22.4,
        ..ty.body
    };
    let heading = |size, line_height| TextStyle {
        size,
        weight: 600.0,
        line_height,
        ..body
    };
    let headings = [
        heading(17.0, 24.0),
        heading(15.0, 24.0),
        heading(13.0, 20.0),
        heading(13.0, 20.0),
    ];
    let code_block = TextStyle {
        size: 13.0,
        line_height: 20.0,
        ..ty.mono
    };
    let diagram = TextStyle {
        size: 13.0,
        line_height: 18.0,
        ..ty.body
    };
    let body = scaled_font(body, text_size);
    let lifted = |heading: TextStyle| {
        let heading = scaled_font(heading, text_size);
        if text_size == KIT_SIZE {
            return heading;
        }
        TextStyle {
            size: heading.size.max(body.size),
            ..heading
        }
    };
    MarkdownFonts {
        body,
        headings: headings.map(lifted),
        code_block: scaled_font(code_block, text_size),
        diagram: scaled_font(diagram, text_size),
    }
}

/// The look of `resolved` over the plain look of `base`, with a number of its own, for text of
/// `text_size` points.
pub(super) fn themed(base: Base, resolved: &Resolved, text_size: f32) -> Look {
    over(built_in(base), resolved, text_size)
}

/// The look of `resolved` over the plain look of `base` at 13 points with every text style, its
/// kit's, its Markdown's, naming the bundled fonts ([`bundled_font`]), with a number of its own:
/// the fonts chosen in the settings do not reach what is drawn in it.
pub(super) fn bundled(base: Base, resolved: &Resolved) -> Look {
    let mut kit = built_in(base);
    kit.ty = bundled_type(kit.ty);
    over(kit, resolved, KIT_SIZE)
}

/// The look of `resolved` over `built_in`, the kit of a built-in look, for text of `text_size`
/// points.
fn over(built_in: Kit, resolved: &Resolved, text_size: f32) -> Look {
    let set = |key: Key| resolved.get(key).map(color);
    // A background is drawn opaque: nothing shows through it.
    let opaque = |key: Key| set(key).map(|colour| colour.alpha(1.0));
    let mut kit = built_in.clone();
    kit.ty = scaled(built_in.ty, text_size);
    let c = &mut kit.c;
    if let Some(window) = opaque(Key::WindowBackground) {
        (c.page, c.bg_deep) = (window, window);
    }
    if let Some(tile) = opaque(Key::TileBackground) {
        c.bg_base = tile;
        c.surface_raised = tile;
        c.surface_raised_base = tile;
    }
    if let Some(menu) = opaque(Key::MenuBackground) {
        c.layer_01 = menu;
    }
    if let Some(text) = set(Key::Foreground) {
        for to in [
            &mut c.text_base,
            &mut c.icon_base,
            &mut c.text_strong,
            &mut c.std_text,
            &mut c.std_icon_strong,
        ] {
            *to = text;
        }
    }
    if let Some(quieter) = set(Key::DescriptionForeground) {
        for to in [
            &mut c.text_muted,
            &mut c.icon_muted,
            &mut c.text_weak,
            &mut c.icon_weaker,
            &mut c.std_icon,
        ] {
            *to = quieter;
        }
        c.text_faint = quieter.alpha(quieter.a * 0.8);
        c.icon_faint = quieter.alpha(quieter.a * 0.7);
    }
    if let Some(line) = set(Key::Border) {
        for to in [
            &mut c.border_base,
            &mut c.border_muted,
            &mut c.border_weak,
            &mut c.border_strong,
            &mut c.border_hover,
            &mut c.border_disabled,
            &mut c.std_border,
        ] {
            *to = line;
        }
    }
    if let Some(accent) = set(Key::Accent) {
        for to in [
            &mut c.bg_accent,
            &mut c.text_accent,
            &mut c.icon_accent,
            &mut c.border_active,
        ] {
            *to = accent;
        }
    }
    let focus = set(Key::FocusBorder);
    if let Some(focus) = focus {
        c.border_focus = focus;
    }
    for (key, state) in [
        (Key::ErrorForeground, &mut c.danger),
        (Key::WarningForeground, &mut c.warning),
        (Key::SuccessForeground, &mut c.success),
    ] {
        if let Some(colour) = set(key) {
            (state.fg, state.icon) = (colour, colour);
        }
    }
    if let Some(button) = set(Key::ButtonBackground) {
        (c.bg_contrast, c.bg_icon_button_contrast) = (button, button);
    }
    if let Some(ink) = set(Key::ButtonForeground) {
        for to in [
            &mut c.text_contrast,
            &mut c.icon_contrast,
            &mut c.submit_fg,
            &mut c.submit_icon,
        ] {
            *to = ink;
        }
    }
    if let Some(button) = set(Key::ButtonSecondaryBackground) {
        c.bg_button_neutral = button;
    }
    // The edges of raised parts were drawn in the kit's border when it was made: they follow
    // the border a theme sets.
    if set(Key::Border).is_some() {
        kit.ring = Some(|palette| palette.border_base);
    }
    let pair = |fill: Key, ink: Key, by_default: Pair| Pair {
        fill: set(fill).unwrap_or(by_default.fill),
        ink: set(ink).unwrap_or(by_default.ink),
    };
    let b = &built_in.c;
    let user_message = pair(
        Key::UserMessageBackground,
        Key::UserMessageForeground,
        Pair {
            fill: b.layer_02,
            ink: b.text_base,
        },
    );
    let input = pair(
        Key::InputBackground,
        Key::InputForeground,
        Pair {
            fill: b.bg_base,
            ink: b.text_base,
        },
    );
    let code = pair(
        Key::CodeBackground,
        Key::CodeForeground,
        Pair {
            fill: b.layer_01,
            ink: b.text_base,
        },
    );
    let syntax =
        TOKENS.iter().fold(
            SyntaxTheme::from_kit(&built_in),
            |syntax, &(key, kind)| match set(key) {
                Some(colour) => syntax.with(kind, colour),
                None => syntax,
            },
        );
    let fonts = markdown_fonts(&built_in.ty, text_size);
    let [h1, h2, h3, h4] = fonts.headings;
    let markdown = MarkdownStyle::from_kit(&kit)
        .body_font(fonts.body)
        .heading_font(1, h1)
        .heading_font(2, h2)
        .heading_font(3, h3)
        .heading_font(4, h4)
        .code_block_font(fonts.code_block)
        .diagram_font(fonts.diagram)
        .syntax_theme(syntax)
        .code_block(code.fill, kit.c.border_muted)
        .code_block_text(code.ink);
    Look {
        id: next_id(),
        ready: pair(
            Key::StatusReadyBackground,
            Key::StatusReadyForeground,
            ready(),
        ),
        needs_input: pair(
            Key::StatusNeedsInputBackground,
            Key::StatusNeedsInputForeground,
            needs_input(),
        ),
        user_message,
        input,
        code,
        markdown,
        focus,
        syntax,
        inked: [const { OnceLock::new() }; 2],
        #[cfg(test)]
        _counted: super::counted::Counted::new(),
        kit,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use mr_agent::{
        RequestId, SessionEvent, ToolCallId, ToolDetail, ToolOutcome, UserRequest, UserRequestKind,
    };
    use mr_core::theme::{BuiltIn, Theme};
    use mr_core::{ItemBody, ItemId, SessionKey};
    use rune::{Family, Runtime};

    use super::*;
    use crate::appearance::Stored;
    use crate::glue::{self, Ui};
    use crate::testkit::{self, tile};
    use crate::theme;
    use crate::theme::{kit, look};

    #[test]
    fn an_empty_theme_is_the_built_in_look() {
        // An empty theme is plain Dark or Light, the built-in themes that set no colour; the
        // kit of each setting is the look of its default built-in theme.
        for built_in in BuiltIn::ALL {
            let base = built_in.base();
            let own = look(base, built_in.resolved(), 13.0);
            if built_in != BuiltIn::Slate {
                assert!(Arc::ptr_eq(&look(base, &Resolved::default(), 13.0), &own));
            }
            if built_in == BuiltIn::default_for(base) {
                assert!(std::ptr::eq(&*own, kit(base == Base::Dark)), "{built_in:?}");
            }
        }
    }

    #[test]
    fn every_key_changes_what_is_drawn_for_it_and_nothing_it_does_not_feed() {
        let magenta = Rgba([0xff, 0x00, 0xff, 0xff]);
        // Plain Dark, which a dark theme's keys left out take their colours from.
        let plain = look(Base::Dark, &Resolved::default(), 13.0);
        for &key in Key::ALL {
            let mut theme = Theme::new("One", Base::Dark);
            theme.set(key, Some(magenta));
            let look = look(Base::Dark, &theme.resolved(), 13.0);
            assert_eq!(drawn(&look, key), magenta, "{}", key.id());
            for &other in Key::ALL {
                let follows = std::iter::successors(Some(other), |k| k.follows()).any(|k| k == key);
                if !follows {
                    assert_eq!(
                        drawn(&look, other),
                        drawn(&plain, other),
                        "{} moved {}",
                        key.id(),
                        other.id()
                    );
                }
            }
        }
    }

    #[test]
    fn the_same_theme_is_the_same_look_and_another_is_not() {
        let harbour = |colour: [u8; 4], base: Base| {
            let mut theme = Theme::new("Harbour", base);
            theme.set(Key::Accent, Some(Rgba(colour)));
            theme.resolved()
        };
        let teal = [0x20, 0x80, 0x80, 0xff];
        let one = look(Base::Dark, &harbour(teal, Base::Dark), 13.0);
        assert!(Arc::ptr_eq(
            &one,
            &look(Base::Dark, &harbour(teal, Base::Dark), 13.0)
        ));
        let others = [
            look(
                Base::Dark,
                &harbour([0x20, 0x80, 0x81, 0xff], Base::Dark),
                13.0,
            ),
            look(Base::Light, &harbour(teal, Base::Light), 13.0),
            look(Base::Dark, &harbour(teal, Base::Dark), 14.0),
        ];
        let ids: std::collections::HashSet<u64> = [one.id, kit(true).id]
            .into_iter()
            .chain(others.iter().map(|look| look.id))
            .collect();
        assert_eq!(
            ids.len(),
            5,
            "a colour, a base and a size each make another look"
        );
    }

    /// The twelve styles of `ty`, in the order `Type` declares them.
    fn styles(ty: &Type) -> [TextStyle; 12] {
        [
            ty.ui,
            ty.ui_medium,
            ty.ui_compact,
            ty.small,
            ty.small_medium,
            ty.body,
            ty.body_medium,
            ty.text_small,
            ty.text_small_medium,
            ty.text_xsmall,
            ty.text_xsmall_medium,
            ty.mono,
        ]
    }

    #[test]
    fn at_13_the_type_is_todays() {
        for dark in [true, false] {
            let ty = Kit::neutral(dark).ty;
            assert_eq!(styles(&scaled(ty, 13.0)), styles(&ty));
            assert_eq!(styles(&kit(dark).ty), styles(&ty), "the built-in look's");
        }
        assert_eq!(scale(theme::kit(true)), 1.0);
    }

    #[test]
    fn at_16_every_style_grows_in_proportion() {
        let ty = scaled(Kit::neutral(true).ty, 16.0);
        assert_eq!((ty.ui.size, ty.ui.line_height), (16.0, 24.5));
        assert_eq!((ty.small.line_height, ty.mono.line_height), (15.0, 22.0));
        assert!((ty.small.size - 13.5).abs() < 0.1, "{}", ty.small.size);
        assert!((ty.body.size - 17.2).abs() < 0.1, "{}", ty.body.size);
        assert_eq!(ty.body.line_height, 26.0);
        let today = Kit::neutral(true).ty;
        for (grown, was) in styles(&ty).into_iter().zip(styles(&today)) {
            assert!(
                (grown.size - was.size * 16.0 / 13.0).abs() < 1e-4,
                "{grown:?}"
            );
            let line = was.line_height * 16.0 / 13.0;
            assert!((grown.line_height - line).abs() <= 0.25, "{grown:?}");
            assert_eq!(grown.line_height * 2.0, (grown.line_height * 2.0).round());
            assert_eq!((grown.weight, grown.family), (was.weight, was.family));
        }
        assert!((scale(&look(Base::Dark, &Resolved::default(), 16.0)) - 16.0 / 13.0).abs() < 1e-6);
    }

    #[test]
    fn a_heading_is_never_smaller_than_the_body() {
        for size in [12.0, 16.0] {
            let fonts = markdown_fonts(&Kit::neutral(true).ty, size);
            for heading in fonts.headings {
                assert!(heading.size >= fonts.body.size, "{size}: {heading:?}");
            }
            // The look's Markdown is drawn in them: the kit lets them be set, not read.
            let drawn = format!(
                "{:?}",
                look(Base::Dark, &Resolved::default(), size).markdown
            );
            for font in
                fonts
                    .headings
                    .iter()
                    .chain([&fonts.body, &fonts.code_block, &fonts.diagram])
            {
                assert!(drawn.contains(&format!("{font:?}")), "{size}: {font:?}");
            }
        }
        // At 13 they are the kit's own, the body's line of 22.4 included.
        let fonts = markdown_fonts(&Kit::neutral(true).ty, 13.0);
        assert_eq!((fonts.body.size, fonts.body.line_height), (14.0, 22.4));
        let today = [(17.0, 24.0), (15.0, 24.0), (13.0, 20.0), (13.0, 20.0)];
        assert_eq!(fonts.headings.map(|h| (h.size, h.line_height)), today);
        let code = fonts.code_block;
        assert_eq!(
            (code.size, code.line_height, code.family),
            (13.0, 20.0, Family::Mono)
        );
        let diagram = fonts.diagram;
        assert_eq!((diagram.size, diagram.line_height), (13.0, 18.0));
        // At 16 a diagram's text grows as the code's does.
        let diagram = markdown_fonts(&Kit::neutral(true).ty, 16.0).diagram;
        assert_eq!((diagram.size, diagram.line_height), (16.0, 22.0));
    }

    #[test]
    fn the_bundled_look_names_the_bundled_fonts_in_the_built_in_colours() {
        let (sans, mono) = rune_theme_opencode::FAMILIES;
        for dark in [true, false] {
            let own = theme::bundled(dark);
            let built_in = kit(dark);
            for (style, was) in styles(&own.ty).into_iter().zip(styles(&built_in.ty)) {
                let family = match was.family {
                    Family::Mono => Family::Named(mono),
                    _ => Family::Named(sans),
                };
                assert_eq!(style, TextStyle { family, ..was });
            }
            // Its Markdown too: no style of it is in a slot.
            let markdown = format!("{:?}", own.markdown);
            for slot in ["family: Sans", "family: Mono", "family: SystemMono"] {
                assert!(!markdown.contains(slot), "{slot}");
            }
            assert!(markdown.contains(&format!("{:?}", Family::Named(mono))));
            for &key in Key::ALL {
                assert_eq!(drawn(&own, key), drawn(built_in, key), "{}", key.id());
            }
            assert_eq!(own.c.layer_01, built_in.c.layer_01);
            assert_eq!(own.focus, built_in.focus);
            assert_eq!(scale(&own), 1.0);
        }
        // A style that names a font keeps it.
        let named = TextStyle::new(13.0, 400.0).family(Family::Named("Harbour Sans"));
        assert_eq!(bundled_font(named), named);
        let system = TextStyle::new(13.0, 400.0).family(Family::SystemMono);
        assert_eq!(bundled_font(system).family, Family::Named(mono));
    }

    #[test]
    fn rgba_and_color_go_both_ways() {
        for channel in 0..4 {
            for value in 0..=255 {
                let mut bytes = [0x12, 0x80, 0xfe, 0xff];
                bytes[channel] = value;
                let x = Rgba(bytes);
                assert_eq!(rgba(color(x)), x, "{bytes:02x?}");
            }
        }
    }

    #[test]
    fn a_translucent_background_is_drawn_opaque() {
        let half = Rgba([0x20, 0x40, 0x60, 0x80]);
        let opaque = Rgba([0x20, 0x40, 0x60, 0xff]);
        for key in [
            Key::WindowBackground,
            Key::TileBackground,
            Key::MenuBackground,
        ] {
            let mut theme = Theme::new("Harbour", Base::Dark);
            theme.set(key, Some(half));
            assert_eq!(
                drawn(&look(Base::Dark, &theme.resolved(), 13.0), key),
                opaque
            );
        }
        // Other colours keep their alpha.
        let mut theme = Theme::new("Harbour", Base::Dark);
        theme.set(Key::UserMessageBackground, Some(half));
        let look = look(Base::Dark, &theme.resolved(), 13.0);
        assert_eq!(drawn(&look, Key::UserMessageBackground), half);
    }

    /// The colours [`harbour`] sets, each a key and its colour.
    const HARBOUR: [(Key, [u8; 4]); 5] = [
        (Key::UserMessageBackground, [0x21, 0x3a, 0x52, 0xff]),
        (Key::InputBackground, [0x14, 0x2b, 0x3d, 0xff]),
        (Key::CodeBackground, [0x0b, 0x1d, 0x2b, 0xff]),
        (Key::ButtonBackground, [0xe8, 0xc5, 0x6a, 0xff]),
        (Key::StatusNeedsInputBackground, [0xd9, 0x4f, 0x70, 0xff]),
    ];

    /// A dark theme with the colours of [`HARBOUR`].
    fn harbour() -> Theme {
        let mut theme = Theme::new("Harbour", Base::Dark);
        for (key, colour) in HARBOUR {
            theme.set(key, Some(Rgba(colour)));
        }
        theme
    }

    /// Makes `theme` the dark side's theme in use, kept among the user's themes under its name
    /// in lower case; with none, the built-in Slate.
    fn wear(ui: &mut Ui, theme: Option<Theme>) {
        let appearance = &mut ui.appearance;
        appearance.settings.dark = theme.as_ref().map(|theme| theme.name().to_lowercase());
        if let Some(theme) = theme {
            let stem = theme.name().to_lowercase();
            appearance.themes.retain(|stored| stored.stem != stem);
            appearance.themes.push(Stored { stem, theme });
        }
    }

    /// The colour [`HARBOUR`] gives `key`, as the window draws it.
    fn harbours(key: Key) -> Color {
        let (_, colour) = HARBOUR.iter().find(|(k, _)| *k == key).unwrap();
        color(Rgba(*colour))
    }

    /// The `conversation` scene, with the user's message and a reply that has a code block,
    /// then a command whose output shows and a permission request: its session, the user's
    /// message and the reply.
    fn window() -> (Runtime<Ui>, SessionKey, ItemId, ItemId) {
        let mut rt = testkit::window("conversation");
        let key = testkit::focused(&rt).expect("a session is shown");
        let id = |rt: &Runtime<Ui>, user: bool| {
            testkit::shown_session_items(rt)
                .iter()
                .find(|item| match item.body {
                    ItemBody::User { .. } => user,
                    ItemBody::Reply { .. } => !user,
                    _ => false,
                })
                .expect("the item")
                .id
        };
        let (message, reply) = (id(&rt, true), id(&rt, false));
        testkit::emit(&mut rt, SessionEvent::TurnStarted);
        testkit::emit(
            &mut rt,
            SessionEvent::ToolStarted {
                id: ToolCallId("c1".into()),
                name: "Bash".into(),
                detail: ToolDetail::Command {
                    command: "ls".into(),
                },
            },
        );
        testkit::emit(
            &mut rt,
            SessionEvent::ToolFinished {
                id: ToolCallId("c1".into()),
                outcome: ToolOutcome::Ok {
                    output: "a.txt\nb.txt\n".into(),
                },
            },
        );
        testkit::emit(
            &mut rt,
            SessionEvent::NeedsUser(UserRequest {
                id: RequestId("r1".into()),
                kind: UserRequestKind::Permission {
                    tool: "Bash".into(),
                    detail: ToolDetail::Command {
                        command: "touch a.txt".into(),
                    },
                    always_allow_label: None,
                },
            }),
        );
        // The command's details open, so its output shows.
        let tools = testkit::shown_session_items(&rt)
            .iter()
            .find(|item| matches!(item.body, ItemBody::Tools(_)))
            .expect("the command")
            .id;
        rt.update(|ui, _tx| {
            glue::view_mut(ui, key).toggled.insert(tools);
        });
        settle(&mut rt);
        (rt, key, message, reply)
    }

    fn settle(rt: &mut Runtime<Ui>) {
        rt.settle_all();
        testkit::step(rt);
    }

    /// The fill of the element `inner` names in `key`'s tile.
    fn fill(rt: &Runtime<Ui>, key: SessionKey, inner: &str) -> Color {
        testkit::element(rt, &tile(key, inner))
            .unwrap_or_else(|| panic!("no {inner}"))
            .fill
    }

    #[test]
    fn a_theme_reaches_what_the_app_draws_itself() {
        let (mut rt, key, message, reply) = window();
        let user = format!("mr-user-{}", message.0);
        assert_eq!(
            fill(&rt, key, &user),
            kit(true).user_message.fill,
            "built-in"
        );
        rt.update(|ui, _tx| wear(ui, Some(harbour())));
        settle(&mut rt);
        assert_eq!(fill(&rt, key, &user), harbours(Key::UserMessageBackground));
        assert_eq!(fill(&rt, key, "mr-input"), harbours(Key::InputBackground));
        assert_eq!(fill(&rt, key, "mr-output"), harbours(Key::CodeBackground));
        assert_eq!(
            fill(&rt, key, "mr-allow-r1"),
            harbours(Key::ButtonBackground)
        );
        assert_eq!(
            fill(&rt, key, "mr-tile-header"),
            harbours(Key::StatusNeedsInputBackground)
        );
        // The reply's code block is on the code's colour too.
        let reply = format!("/mr-reply-{}/", reply.0);
        assert!(
            rt.elements().iter().any(|e| !e.exiting
                && e.path.contains(&reply)
                && e.fill == harbours(Key::CodeBackground)),
            "the code block"
        );
    }

    #[test]
    fn rows_built_in_one_look_are_rebuilt_in_another() {
        let (mut rt, key, message, _) = window();
        let user = format!("mr-user-{}", message.0);
        let mut paper = Theme::new("Paper", Base::Dark);
        let cream = Rgba([0xf3, 0xe9, 0xd2, 0xff]);
        paper.set(Key::UserMessageBackground, Some(cream));
        let looks = [
            (Some(harbour()), harbours(Key::UserMessageBackground)),
            (Some(paper), color(cream)),
            (None, kit(true).user_message.fill),
        ];
        for (chosen, bubble) in looks {
            rt.update(|ui, _tx| wear(ui, chosen));
            testkit::step(&mut rt);
            assert_eq!(fill(&rt, key, &user), bubble, "at once");
        }
    }
}
