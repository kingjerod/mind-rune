//! The tests of the colour picker.

use std::path::Path;

use mr_core::theme::Theme;
use mr_core::theme::color::{Hsv, Rgba};
use mr_core::theme::keys::Key as ThemeKey;
use rune::{ElementInfo, Key, Mods, Runtime, WheelEvent};

use super::super::tests::{
    TALL, click, close_alone, dark_named, open as open_screen, reopen_alone, selected, still,
    way_back,
};
use super::FIELD;
use crate::appearance::{Appearance, Choice, Screen};
use crate::appearance_window::{self, AppearanceWindow};
use crate::testkit::{self, Pair};
use crate::{demo, theme};

/// The key the `appearance-picker` scene opens the picker on: Harbour sets it to `#2f6fdb`.
const READY: ThemeKey = ThemeKey::StatusReadyBackground;

/// The Appearance window of `scene` alone, tall enough for every row of colours and a picker
/// under the last to be on screen.
fn window(scene: &str) -> Runtime<AppearanceWindow> {
    testkit::appearance_window_sized(scene, TALL)
}

/// The window as it first opens, its width and height.
const WINDOW: [f32; 4] = [
    0.0,
    0.0,
    appearance_window::SIZE.0,
    appearance_window::SIZE.1,
];

fn colour(hex: &str) -> Rgba {
    Rgba::parse(hex).unwrap()
}

fn swatch(key: ThemeKey) -> String {
    format!("mr-color-{}-swatch", key.id())
}

fn hex(key: ThemeKey) -> String {
    format!("mr-color-{}-hex", key.id())
}

fn screen(rt: &Runtime<AppearanceWindow>) -> &Screen {
    rt.state
        .appearance
        .screen
        .as_ref()
        .expect("the screen is open")
}

/// What the theme chosen in the screen sets for `key`.
fn set_for(rt: &Runtime<AppearanceWindow>, key: ThemeKey) -> Option<Rgba> {
    let theme = rt.state.appearance.theme(&selected(rt));
    theme.expect("a user's theme").get(key)
}

/// The element keyed `key`, not on its way out.
fn element(rt: &Runtime<AppearanceWindow>, key: &str) -> Option<ElementInfo> {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
}

/// The text of the element keyed `key`.
fn text_of(rt: &Runtime<AppearanceWindow>, key: &str) -> String {
    let e = element(rt, key).unwrap_or_else(|| panic!("no {key}"));
    e.text.unwrap_or_default()
}

/// The drawn rectangle of the element keyed `key`.
fn rect(rt: &Runtime<AppearanceWindow>, key: &str) -> [f32; 4] {
    testkit::rect(rt, key).unwrap_or_else(|| panic!("no {key}"))
}

/// Runs `n` frames of a sixtieth of a second, the window's clock going with them.
fn frames(rt: &mut Runtime<AppearanceWindow>, n: usize) {
    for _ in 0..n {
        rt.frame(1.0 / 60.0);
    }
}

/// Presses at the window point `at` and holds the pointer there.
fn hold(rt: &mut Runtime<AppearanceWindow>, at: (f32, f32)) {
    rt.pointer_move(at.0, at.1);
    rt.pointer_down(at.0, at.1);
    frames(rt, 1);
}

/// Moves the held pointer to the window point `at`.
fn move_to(rt: &mut Runtime<AppearanceWindow>, at: (f32, f32)) {
    rt.pointer_move(at.0, at.1);
    frames(rt, 1);
}

/// The window point at the share `(x, y)` of the width and height of the element keyed `key`,
/// a point inside it at its edges.
fn point_in(rt: &Runtime<AppearanceWindow>, key: &str, (x, y): (f32, f32)) -> (f32, f32) {
    let [left, top, w, h] = rect(rt, key);
    let inside = |at: f32, from: f32, length: f32| {
        (from + at * length).clamp(from + 1.0, from + length - 1.0)
    };
    (inside(x, left, w), inside(y, top, h))
}

/// A press in the element keyed `key` at the share `(x, y)` of its width and height, let go of
/// where it went: at an edge (0 or 1) the hand goes on 20 points past it before it lets go.
fn press_in(rt: &mut Runtime<AppearanceWindow>, key: &str, (x, y): (f32, f32)) {
    let at = point_in(rt, key, (x, y));
    hold(rt, at);
    let past = |share: f32| match share {
        0.0 => -20.0,
        1.0 => 20.0,
        _ => 0.0,
    };
    let to = (at.0 + past(x), at.1 + past(y));
    if to != at {
        move_to(rt, to);
    }
    rt.pointer_up(to.0, to.1);
    frames(rt, 1);
}

/// Opens the picker of `key` with a click on its swatch.
fn open(rt: &mut Runtime<AppearanceWindow>, key: ThemeKey) {
    click(rt, &swatch(key));
    assert_eq!(screen(rt).picker, Some(key), "open on {}", key.id());
}

fn shift() -> Mods {
    Mods {
        shift: true,
        ..Mods::default()
    }
}

#[test]
fn a_swatch_opens_the_picker_and_a_built_in_one_does_not() {
    let mut rt = window("appearance-theme");
    assert!(!testkit::drawn(&rt, "mr-picker"));
    testkit::click(&mut rt, &swatch(READY));
    still(&mut rt, "a click on a swatch");
    assert!(testkit::drawn(&rt, "mr-picker"));
    assert_eq!(screen(&rt).picker, Some(READY));
    for part in [
        "mr-picker-field",
        "mr-picker-hue",
        "mr-picker-ring",
        "mr-picker-mark",
    ] {
        assert!(testkit::drawn(&rt, part), "{part}");
    }
    let [_, _, w, h] = rect(&rt, "mr-picker-field");
    assert_eq!((w, h), FIELD);
    let [_, _, bar_w, bar_h] = rect(&rt, "mr-picker-hue");
    assert_eq!((bar_w, bar_h), (FIELD.0, 16.0));
    assert_eq!(text_of(&rt, "mr-picker-hex"), "#2f6fdb");
    // Opening it sets nothing.
    assert_eq!(set_for(&rt, READY), Some(colour("#2f6fdb")));
    assert!(!rt.state.appearance.waits());
    // A press on its edge, over the swatch of a row under it, reaches nothing under it.
    let [x, y, w, h] = rect(&rt, "mr-picker");
    let under = ThemeKey::ALL
        .iter()
        .map(|&key| rect(&rt, &swatch(key)))
        .map(|[_, sy, _, sh]| sy + sh / 2.0)
        .find(|&middle| middle > y + 20.0 && middle < y + h - 20.0)
        .expect("a row's swatch under the picker");
    hold(&mut rt, (x + w - 4.0, under));
    rt.pointer_up(x + w - 4.0, under);
    testkit::step(&mut rt);
    assert_eq!(screen(&rt).picker, Some(READY));
    // One picker at a time: another swatch's takes its place.
    let accent = ThemeKey::Accent;
    click(&mut rt, &swatch(accent));
    assert_eq!(screen(&rt).picker, Some(accent));
    let pickers = rt
        .elements()
        .into_iter()
        .filter(|e| e.key.as_deref() == Some("mr-picker"));
    assert_eq!(pickers.filter(|e| !e.exiting).count(), 1);
    // A click on its swatch again shuts it.
    testkit::click(&mut rt, &swatch(accent));
    still(&mut rt, "a click on the open picker's swatch");
    assert!(!testkit::drawn(&rt, "mr-picker"));
    assert_eq!(screen(&rt).picker, None);
    // Dark's swatches open nothing.
    click(&mut rt, "mr-theme-row-dark");
    assert_eq!(
        selected(&rt),
        Choice::BuiltIn(mr_core::theme::BuiltIn::Dark)
    );
    click(&mut rt, &swatch(READY));
    assert!(!testkit::drawn(&rt, "mr-picker"));
    assert_eq!(screen(&rt).picker, None);
}

#[test]
fn a_press_in_the_field_sets_the_colour() {
    let mut pair = testkit::pair_sized("appearance-theme", (1200.0, 800.0), TALL);
    let key = ThemeKey::WindowBackground;
    let before = pair.window(|rt| set_for(rt, key).expect("Harbour sets it"));
    let hue = before.to_hsv().h;
    pair.window(|rt| {
        open(rt, key);
        press_in(rt, "mr-picker-field", (1.0, 0.0));
    });
    let pure = Rgba::from_hsv(
        Hsv {
            h: hue,
            s: 1.0,
            v: 1.0,
        },
        255,
    );
    let shows = |pair: &mut Pair, want: Rgba| {
        pair.window(|rt| {
            let swatch = element(rt, &swatch(key)).expect("the swatch");
            assert_eq!(swatch.fill, theme::color(want), "the swatch");
            assert_eq!(text_of(rt, &hex(key)), want.to_hex(), "the colour's text");
            assert_eq!(
                text_of(rt, "mr-picker-hex"),
                want.to_hex(),
                "the picker's text"
            );
        });
        pair.main(|rt| {
            rt.frame(1.0 / 60.0);
            let shell = rt
                .elements()
                .into_iter()
                .find(|e| !e.exiting && e.key.as_deref() == Some("shell"))
                .expect("the shell");
            assert_eq!(shell.fill, theme::color(want), "the main window");
        });
    };
    pair.window(|rt| assert_eq!(set_for(rt, key), Some(pure), "the pure hue"));
    shows(&mut pair, pure);
    pair.window(|rt| {
        still(rt, "a press in the field");
        press_in(rt, "mr-picker-field", (0.5, 1.0));
        assert_eq!(
            set_for(rt, key),
            Some(colour("#000000")),
            "the bottom is black"
        );
    });
    shows(&mut pair, colour("#000000"));
    pair.window(|rt| {
        // The ring is where the colour is: at the bottom, half way along.
        let [x, y, w, h] = rect(rt, "mr-picker-field");
        let [rx, ry, rw, rh] = rect(rt, "mr-picker-ring");
        assert!(
            (rx + rw / 2.0 - (x + w / 2.0)).abs() < 1.5,
            "{rx} {rw} {x} {w}"
        );
        assert!((ry + rh / 2.0 - (y + h)).abs() < 1.5, "{ry} {rh} {y} {h}");
        assert!(
            testkit::drawn(rt, "mr-picker"),
            "a press in it keeps it open"
        );
    });
}

#[test]
fn a_drag_on_the_bar_changes_the_hue_and_keeps_it_through_black() {
    let mut rt = window("appearance-theme");
    open(&mut rt, READY);
    let start = point_in(&rt, "mr-picker-hue", (0.1, 0.5));
    let middle = point_in(&rt, "mr-picker-hue", (0.5, 0.5));
    hold(&mut rt, start);
    for i in 1..=8 {
        let t = i as f32 / 8.0;
        move_to(&mut rt, (start.0 + (middle.0 - start.0) * t, start.1));
    }
    rt.pointer_up(middle.0, middle.1);
    frames(&mut rt, 1);
    let ready = set_for(&rt, READY).unwrap();
    assert!((ready.to_hsv().h - 180.0).abs() < 1.5, "{}", ready.to_hex());
    assert!((screen(&rt).picked.h - 180.0).abs() < 1.0);
    let before = colour("#2f6fdb").to_hsv();
    let after = ready.to_hsv();
    assert!((after.s - before.s).abs() < 0.01 && (after.v - before.v).abs() < 0.01);
    // The mark is at the middle of the bar.
    let [x, _, w, _] = rect(&rt, "mr-picker-hue");
    let [mx, _, mw, _] = rect(&rt, "mr-picker-mark");
    assert!((mx + mw / 2.0 - (x + w / 2.0)).abs() < 1.5);
    press_in(&mut rt, "mr-picker-field", (0.0, 1.0));
    assert_eq!(set_for(&rt, READY), Some(colour("#000000")));
    press_in(&mut rt, "mr-picker-field", (1.0, 0.0));
    let cyan = set_for(&rt, READY).unwrap();
    assert!(
        (cyan.to_hsv().h - 180.0).abs() < 1.5,
        "still 180: {}",
        cyan.to_hex()
    );
    assert_eq!(cyan.to_hsv().s, 1.0);
}

#[test]
fn a_pick_on_a_see_through_colour_the_theme_sets_is_solid() {
    let mut rt = window("appearance-theme");
    Appearance::set_color(&mut rt.state, "harbour", READY, Some(colour("#2f6fdb80")));
    rt.invalidate();
    testkit::step(&mut rt);
    open(&mut rt, READY);
    assert_eq!(text_of(&rt, "mr-picker-hex"), "#2f6fdb80");
    press_in(&mut rt, "mr-picker-field", (0.3, 0.4));
    let set = set_for(&rt, READY).unwrap();
    assert_eq!(set.0[3], 0xff, "{}", set.to_hex());
    press_in(&mut rt, "mr-picker-hue", (0.7, 0.5));
    assert_eq!(set_for(&rt, READY).unwrap().0[3], 0xff);
    // Transparency is typed in the row's field; a pick afterwards makes it solid again.
    testkit::press(&mut rt, Key::Escape);
    click(&mut rt, &hex(READY));
    testkit::press_with(&mut rt, Key::Command('a'), testkit::ctrl());
    testkit::type_text(&mut rt, "#2f6fdb80");
    testkit::press(&mut rt, Key::Enter);
    testkit::step(&mut rt);
    assert_eq!(set_for(&rt, READY), Some(colour("#2f6fdb80")), "typed");
    open(&mut rt, READY);
    press_in(&mut rt, "mr-picker-field", (0.5, 0.5));
    assert_eq!(set_for(&rt, READY).unwrap().0[3], 0xff, "picked");
}

#[test]
fn white_picked_for_lines_an_old_picker_made_see_through_is_solid_white() {
    // Jerod's theme, which the first picker left with the built-in lines' transparency.
    let mut rt = window("appearance-theme");
    let key = ThemeKey::Border;
    Appearance::set_color(&mut rt.state, "harbour", key, Some(colour("#ffffff0d")));
    rt.invalidate();
    testkit::step(&mut rt);
    open(&mut rt, key);
    press_in(&mut rt, "mr-picker-field", (0.0, 0.0));
    assert_eq!(set_for(&rt, key), Some(colour("#ffffff")));
    assert_eq!(text_of(&rt, &hex(key)), "#ffffff");
}

#[test]
fn escape_shuts_the_picker_before_the_screen() {
    let mut rt = window("appearance-theme");
    open(&mut rt, READY);
    press_in(&mut rt, "mr-picker-field", (0.5, 0.5));
    let set = set_for(&rt, READY);
    testkit::press(&mut rt, Key::Escape);
    still(&mut rt, "Escape in the picker");
    assert!(!testkit::drawn(&rt, "mr-picker"));
    assert!(
        testkit::drawn(&rt, "mr-appearance-scroll"),
        "the screen stays"
    );
    assert_eq!(set_for(&rt, READY), set, "what it set stays");
    testkit::press(&mut rt, Key::Escape);
    testkit::step(&mut rt);
    assert!(rt.state.appearance.screen.is_none(), "the screen goes");
}

#[test]
fn a_key_the_theme_does_not_set_starts_from_what_its_row_shows() {
    let mut rt = window("appearance-theme");
    let key = ThemeKey::Border;
    assert_eq!(set_for(&rt, key), None);
    let shown = theme::drawn(&rt.state.appearance.look(true), key);
    assert!(shown.0[3] < 0xff, "its row shows it see-through");
    open(&mut rt, key);
    assert_eq!(text_of(&rt, "mr-picker-hex"), shown.to_hex());
    let picked = screen(&rt).picked;
    let want = shown.to_hsv();
    assert_eq!((picked.s, picked.v), (want.s, want.v));
    assert_eq!(set_for(&rt, key), None, "opening sets nothing");
    press_in(&mut rt, "mr-picker-field", (0.25, 0.25));
    let set = set_for(&rt, key).expect("the first press sets it");
    assert_eq!(
        set.0[3], 0xff,
        "solid, though the row showed it see-through"
    );
    assert!(testkit::drawn(&rt, &format!("mr-color-{}-reset", key.id())));
}

#[test]
fn white_picked_for_the_lines_is_solid_white() {
    let mut rt = window("appearance-theme");
    let key = ThemeKey::Border;
    assert_eq!(set_for(&rt, key), None, "Harbour does not set it");
    let worn = |rt: &Runtime<AppearanceWindow>| theme::drawn(&rt.state.appearance.look(true), key);
    assert_eq!(worn(&rt), colour("#ffffff0d"), "the built-in lines");
    open(&mut rt, key);
    press_in(&mut rt, "mr-picker-field", (0.0, 0.0));
    assert_eq!(text_of(&rt, &hex(key)), "#ffffff");
    assert_eq!(set_for(&rt, key), Some(colour("#ffffff")));
    assert_eq!(worn(&rt), colour("#ffffff"), "the window's lines");
    // Set now, and solid: a second press elsewhere stays solid.
    press_in(&mut rt, "mr-picker-field", (0.6, 0.3));
    let set = set_for(&rt, key).unwrap();
    assert_ne!(set, colour("#ffffff"), "moved");
    assert_eq!(set.0[3], 0xff, "{}", set.to_hex());
}

#[test]
fn a_colour_picked_for_a_key_that_follows_a_see_through_one_is_solid() {
    let mut rt = window("appearance-theme");
    let text = colour("#d8e1ea80");
    Appearance::set_color(&mut rt.state, "harbour", ThemeKey::Foreground, Some(text));
    rt.invalidate();
    testkit::step(&mut rt);
    let key = ThemeKey::CodeForeground;
    assert_eq!(key.follows(), Some(ThemeKey::Foreground));
    assert_eq!(set_for(&rt, key), None, "Harbour does not set it");
    let shown = theme::drawn(&rt.state.appearance.look(true), key);
    assert_eq!(shown, text, "it follows the text");
    open(&mut rt, key);
    press_in(&mut rt, "mr-picker-field", (0.5, 0.5));
    let set = set_for(&rt, key).expect("the press sets it");
    assert_eq!(set.0[3], 0xff, "{}", set.to_hex());
    assert_eq!(
        set_for(&rt, ThemeKey::Foreground),
        Some(text),
        "the text stays"
    );
}

#[test]
fn the_keys_on_a_key_the_theme_does_not_set_pick_a_solid_colour() {
    let mut rt = window("appearance-theme");
    // Lines with the keys of the field, comments with those of the bar.
    for (key, bar) in [(ThemeKey::Border, false), (ThemeKey::SyntaxComment, true)] {
        assert_eq!(set_for(&rt, key), None, "Harbour does not set {}", key.id());
        let shown = theme::drawn(&rt.state.appearance.look(true), key);
        assert!(shown.0[3] < 0xff, "{} shows see-through", key.id());
        rt.update(|_, tx| tx.focus(swatch(key), true));
        testkit::step(&mut rt);
        testkit::press(&mut rt, Key::Text(" ".into()));
        testkit::step(&mut rt);
        assert_eq!(screen(&rt).picker, Some(key), "Space opens it");
        if bar {
            testkit::press(&mut rt, Key::Tab);
            testkit::step(&mut rt);
        }
        testkit::press(&mut rt, if bar { Key::Right } else { Key::Down });
        let set = set_for(&rt, key).expect("a key sets it");
        assert_eq!(set.0[3], 0xff, "{}: {}", key.id(), set.to_hex());
        testkit::press(&mut rt, Key::Escape);
        testkit::step(&mut rt);
        assert_eq!(screen(&rt).picker, None);
    }
}

#[test]
fn the_keys_move_the_colour_from_the_field_and_the_bar() {
    let mut rt = window("appearance-theme");
    open(&mut rt, READY);
    press_in(&mut rt, "mr-picker-field", (0.5, 0.5));
    let at = screen(&rt).picked;
    let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
    testkit::press(&mut rt, Key::Right);
    assert!(near(screen(&rt).picked.s, at.s + 0.01));
    testkit::press(&mut rt, Key::Down);
    assert!(near(screen(&rt).picked.v, at.v - 0.01));
    testkit::press_with(&mut rt, Key::Up, shift());
    assert!(near(screen(&rt).picked.v, at.v + 0.09));
    testkit::press_with(&mut rt, Key::Left, shift());
    let picked = screen(&rt).picked;
    assert!(near(picked.s, at.s - 0.09));
    assert_eq!(set_for(&rt, READY), Some(Rgba::from_hsv(picked, 255)));
    still(&mut rt, "a key in the field");
    // On the bar, Left and Right move the hue.
    press_in(&mut rt, "mr-picker-hue", (0.5, 0.5));
    let hue = screen(&rt).picked.h;
    testkit::press(&mut rt, Key::Left);
    assert!(near(screen(&rt).picked.h, hue - 1.0));
    testkit::press_with(&mut rt, Key::Right, shift());
    assert!(near(screen(&rt).picked.h, hue + 9.0));
    // Held within its ends.
    for _ in 0..40 {
        testkit::press_with(&mut rt, Key::Right, shift());
    }
    assert_eq!(screen(&rt).picked.h, 360.0);
    assert!(testkit::drawn(&rt, "mr-picker"));
}

#[test]
fn a_press_on_a_colour_s_text_shuts_the_picker_and_starts_the_typing() {
    let mut rt = window("appearance-theme");
    let accent = ThemeKey::Accent;
    open(&mut rt, READY);
    click(&mut rt, &hex(accent));
    assert_eq!(screen(&rt).picker, None);
    assert!(!testkit::drawn(&rt, "mr-picker"));
    assert_eq!(
        screen(&rt).typing.as_ref().map(|(key, _)| *key),
        Some(accent)
    );
    // Opening the picker ends the typing, keeping it.
    testkit::press_with(&mut rt, Key::Command('a'), testkit::ctrl());
    testkit::type_text(&mut rt, "#123456");
    open(&mut rt, READY);
    assert!(screen(&rt).typing.is_none());
    assert_eq!(set_for(&rt, accent), Some(colour("#123456")));
    // A press on the screen's plain parts shuts it.
    click(&mut rt, "mr-colors-heading");
    assert_eq!(screen(&rt).picker, None);
}

#[test]
fn the_picker_shuts_with_every_other_change_of_the_screen() {
    let mut rt = window("appearance-theme");
    let shut = |rt: &mut Runtime<AppearanceWindow>, what: &str| {
        testkit::step(rt);
        let picker = rt.state.appearance.screen.as_ref().and_then(|s| s.picker);
        assert_eq!(picker, None, "{what}");
        assert!(!testkit::drawn(rt, "mr-picker"), "{what}");
    };
    // A press on the window's plain part, in the room around the screen's content, shuts it and
    // goes no further.
    open(&mut rt, READY);
    let before = rt.state.appearance.theme(&selected(&rt)).cloned();
    let [x, y, _, _] = rect(&rt, "mr-appearance-top");
    let outside = (x - 8.0, y + 4.0);
    hold(&mut rt, outside);
    rt.pointer_up(outside.0, outside.1);
    shut(&mut rt, "a press on the plain part");
    assert_eq!(
        selected(&rt),
        Choice::User("harbour".into()),
        "nothing chosen"
    );
    let after = rt.state.appearance.theme(&selected(&rt)).cloned();
    assert_eq!(after, before, "nothing set");
    assert!(testkit::drawn(&rt, "mr-appearance-scroll"));
    for button in [
        "mr-theme-clone",
        "mr-theme-rename",
        "mr-theme-delete",
        "mr-theme-import",
    ] {
        open(&mut rt, READY);
        click(&mut rt, button);
        shut(&mut rt, button);
        match button {
            "mr-theme-rename" => testkit::press(&mut rt, Key::Escape),
            "mr-theme-delete" => click(&mut rt, "mr-appearance-delete-cancel"),
            "mr-theme-import" => rt.resolve_file_dialog(None).unwrap(),
            _ => {}
        }
        testkit::step(&mut rt);
    }
    assert_eq!(selected(&rt), Choice::User("harbour-copy".into()));
    open(&mut rt, READY);
    click(&mut rt, "mr-theme-row-harbour");
    shut(&mut rt, "choosing another theme");
    open(&mut rt, READY);
    click(&mut rt, "mr-appearance-mode/segment2");
    shut(&mut rt, "the mode");
    open(&mut rt, READY);
    way_back(&mut rt);
    shut(&mut rt, "Ctrl+Shift+0");
    click(&mut rt, "mr-theme-row-harbour");
    open(&mut rt, READY);
    close_alone(&mut rt);
    assert!(rt.state.appearance.screen.is_none());
    reopen_alone(&mut rt);
    shut(&mut rt, "shutting the screen");
}

#[test]
fn the_picker_sits_under_its_swatch_or_over_it_low_in_the_window() {
    let mut rt = window("appearance-theme");
    open(&mut rt, READY);
    let row = rect(&rt, &format!("mr-color-{}", READY.id()));
    let [sx, _, sw, _] = rect(&rt, &swatch(READY));
    let [x, y, w, h] = rect(&rt, "mr-picker");
    assert!(y >= row[1] + row[3], "under its row: {y} {row:?}");
    assert!(
        (x + w - (sx + sw)).abs() < 0.5,
        "its right end under the swatch's"
    );
    assert!(x >= 0.0 && x + w <= TALL.0 && y + h <= TALL.1);
    // In a window that ends just under the row, it goes over the swatch instead.
    let height = (row[1] + row[3] + 40.0).round();
    let mut rt = testkit::appearance_window_sized("appearance-theme", (TALL.0, height));
    open(&mut rt, READY);
    let row = rect(&rt, &format!("mr-color-{}", READY.id()));
    let [_, y, _, h] = rect(&rt, "mr-picker");
    assert!(y + h <= row[1], "over its row: {y} {h} {row:?}");
    assert!(y >= 0.0);
}

/// Runs `n` frames of a sixtieth of a second in each window, the main window's first: its poll
/// writes what is due.
fn both_frames(pair: &mut Pair, n: usize) {
    for _ in 0..n {
        pair.main(|rt| rt.frame(1.0 / 60.0));
        pair.window(|rt| rt.frame(1.0 / 60.0));
    }
}

#[test]
fn a_drag_is_written_once_a_moment_after_it_ends() {
    let dir = tempfile::tempdir().unwrap();
    let harbour = std::str::from_utf8(demo::HARBOUR).unwrap();
    testkit::put(dir.path(), "harbour.json", harbour);
    dark_named(dir.path(), "harbour");
    let file = dir.path().join("mindrune/themes/harbour.json");
    let bytes = std::fs::read(&file).unwrap();
    let mut pair = testkit::pair_in(dir.path(), false, TALL);
    open_screen(&mut pair);
    pair.window(|rt| {
        assert_eq!(selected(rt), Choice::User("harbour".into()));
        open(rt, READY);
        let from = point_in(rt, "mr-picker-field", (0.1, 0.1));
        hold(rt, from);
    });
    for i in 1..=20 {
        let t = i as f32 / 20.0;
        pair.window(|rt| {
            let to = point_in(rt, "mr-picker-field", (0.1 + 0.8 * t, 0.1 + 0.5 * t));
            move_to(rt, to);
        });
        both_frames(&mut pair, 5);
        assert_eq!(
            std::fs::read(&file).unwrap(),
            bytes,
            "not during the drag ({i})"
        );
    }
    let last = pair.window(|rt| {
        let last = set_for(rt, READY);
        assert_ne!(last, Some(colour("#2f6fdb")));
        let (x, y) = rt.pointer().unwrap();
        rt.pointer_up(x, y);
        last
    });
    both_frames(&mut pair, 6);
    assert_eq!(std::fs::read(&file).unwrap(), bytes, "not at once");
    both_frames(&mut pair, 60);
    let written = Theme::parse(&std::fs::read(&file).unwrap(), "harbour").unwrap();
    assert_eq!(written.get(READY), last, "the last colour of the drag");
    assert!(!pair.main(|rt| rt.state.appearance.waits()));
    // Written once: nothing touches the file again.
    let modified = || std::fs::metadata(&file).unwrap().modified().unwrap();
    let (at, bytes) = (modified(), std::fs::read(&file).unwrap());
    both_frames(&mut pair, 180);
    assert_eq!(modified(), at, "no second write");
    assert_eq!(std::fs::read(&file).unwrap(), bytes);
}

/// Whether `inner` lies wholly inside `outer`, both `[x, y, w, h]`.
fn inside(inner: [f32; 4], outer: [f32; 4]) -> bool {
    let [x, y, w, h] = inner;
    let [ox, oy, ow, oh] = outer;
    x >= ox && y >= oy && x + w <= ox + ow && y + h <= oy + oh
}

#[test]
fn the_scene_shows_the_picker_inside_the_default_window() {
    let mut rt = testkit::appearance_window("appearance-picker");
    still(&mut rt, "the scene");
    assert_eq!(screen(&rt).picker, Some(READY));
    let window = WINDOW;
    let row = rect(&rt, &format!("mr-color-{}", READY.id()));
    let [sx, _, sw, _] = rect(&rt, &swatch(READY));
    let picker = rect(&rt, "mr-picker");
    assert!(inside(row, window), "its row is in view: {row:?}");
    assert!(
        inside(picker, window),
        "the picker is in the window: {picker:?}"
    );
    assert!(
        picker[1] >= row[1] + row[3],
        "under its row: {picker:?} {row:?}"
    );
    assert!((picker[0] + picker[2] - (sx + sw)).abs() < 0.5);
    assert_eq!(screen(&rt).reveal, None, "asked for once");
}

#[test]
fn a_swatch_low_in_the_window_opens_the_picker_over_it() {
    let mut rt = testkit::appearance_window("appearance-theme");
    let window = WINDOW;
    // The lowest row wholly in view.
    let low = ThemeKey::ALL
        .iter()
        .copied()
        .filter(|key| inside(rect(&rt, &format!("mr-color-{}", key.id())), window))
        .max_by(|a, b| {
            let y = |key: &ThemeKey| rect(&rt, &format!("mr-color-{}", key.id()))[1];
            y(a).total_cmp(&y(b))
        })
        .expect("a row in view");
    let row = rect(&rt, &format!("mr-color-{}", low.id()));
    assert!(
        row[1] + row[3] > WINDOW[3] - 214.0,
        "no room under it: {row:?}"
    );
    open(&mut rt, low);
    let picker = rect(&rt, "mr-picker");
    assert!(inside(picker, window), "in the window: {picker:?}");
    assert!(
        picker[1] + picker[3] <= row[1],
        "over its row: {picker:?} {row:?}"
    );
}

#[test]
fn scrolling_the_screen_shuts_the_picker() {
    // A little taller than the window first opens, so the accent's swatch is wholly inside.
    let (width, height) = appearance_window::SIZE;
    let mut rt = testkit::appearance_window_sized("appearance-theme", (width, height + 40.0));
    let accent = ThemeKey::Accent;
    open(&mut rt, accent);
    let before = rect(&rt, &swatch(accent));
    // The wheel over the screen, beside the picker.
    let (x, y) = point_in(&rt, "mr-colors-heading", (0.1, 0.5));
    rt.wheel_event(WheelEvent::new(0.0, -120.0).at(x, y));
    // The frame that draws the scroll reports where the row went; the next has no picker.
    frames(&mut rt, 2);
    assert_eq!(screen(&rt).picker, None);
    assert!(!testkit::drawn(&rt, "mr-picker"));
    still(&mut rt, "the wheel with the picker open");
    let after = rect(&rt, &swatch(accent));
    assert!(
        after[1] < before[1] - 1.0,
        "the screen scrolled: {before:?} {after:?}"
    );
    // The wheel over the picker shuts it too.
    open(&mut rt, accent);
    let (x, y) = point_in(&rt, "mr-picker-field", (0.5, 0.5));
    rt.wheel_event(WheelEvent::new(0.0, 120.0).at(x, y));
    frames(&mut rt, 2);
    assert_eq!(screen(&rt).picker, None);
    assert!(!testkit::drawn(&rt, "mr-picker"));
}

/// The main window over a settings folder in `dir` holding Harbour, in use, and the Appearance
/// window open on it.
fn harbour_window(dir: &Path) -> Pair {
    let harbour = std::str::from_utf8(demo::HARBOUR).unwrap();
    testkit::put(dir, "harbour.json", harbour);
    dark_named(dir, "harbour");
    let mut pair = testkit::pair_in(dir, false, TALL);
    open_screen(&mut pair);
    let chosen = pair.window(|rt| selected(rt));
    assert_eq!(chosen, Choice::User("harbour".into()));
    pair
}

/// Puts a file where the themes folder of `dir` was, so no theme can be written there.
fn unwritable(dir: &Path) {
    let themes = dir.join("mindrune/themes");
    std::fs::remove_dir_all(&themes).unwrap();
    std::fs::write(&themes, "not a folder").unwrap();
}

/// Whether the picker lies right under its swatch.
fn under_its_swatch(rt: &Runtime<AppearanceWindow>, key: ThemeKey) -> bool {
    let [sx, sy, sw, sh] = rect(rt, &swatch(key));
    let [x, y, w, _] = rect(rt, "mr-picker");
    (x + w - (sx + sw)).abs() < 0.5 && (y - (sy + sh + 6.0)).abs() < 0.5
}

#[test]
fn a_line_that_moves_the_rows_moves_the_picker_and_does_not_shut_it() {
    let dir = tempfile::tempdir().unwrap();
    let mut pair = harbour_window(dir.path());
    let before = pair.window(|rt| {
        open(rt, READY);
        rect(rt, &swatch(READY))
    });
    unwritable(dir.path());
    pair.window(|rt| press_in(rt, "mr-picker-field", (0.4, 0.4)));
    both_frames(&mut pair, 30);
    pair.window(|rt| {
        assert!(
            testkit::drawn(rt, "mr-appearance-problem"),
            "the write failed"
        );
        let after = rect(rt, &swatch(READY));
        assert!(
            after[1] > before[1] + 1.0,
            "the line moved the rows: {before:?} {after:?}"
        );
        assert_eq!(screen(rt).picker, Some(READY), "still open");
        assert!(under_its_swatch(rt, READY), "moved with its swatch");
        still(rt, "the line that says the write failed");
        // A drag held still past the write, then moved on, still sets the colour.
        let from = point_in(rt, "mr-picker-field", (0.2, 0.2));
        hold(rt, from);
    });
    both_frames(&mut pair, 30);
    let moved = pair.window(|rt| {
        let to = point_in(rt, "mr-picker-field", (0.8, 0.3));
        move_to(rt, to);
        let moved = set_for(rt, READY).unwrap();
        rt.pointer_up(to.0, to.1);
        moved
    });
    both_frames(&mut pair, 30);
    pair.window(|rt| {
        let picked = screen(rt).picked;
        assert!(
            (picked.s - 0.8).abs() < 0.02 && (picked.v - 0.7).abs() < 0.02,
            "{picked:?}"
        );
        assert_eq!(set_for(rt, READY), Some(moved));
        assert_eq!(screen(rt).picker, Some(READY), "still open");
        assert!(under_its_swatch(rt, READY));
    });
}

#[test]
fn the_keyboard_opens_the_picker_and_moves_its_colour() {
    let mut rt = window("appearance-theme");
    rt.update(|_, tx| tx.focus(swatch(READY), true));
    testkit::step(&mut rt);
    testkit::press(&mut rt, Key::Text(" ".into()));
    testkit::step(&mut rt);
    assert_eq!(screen(&rt).picker, Some(READY), "Space opens it");
    let before = set_for(&rt, READY);
    testkit::press(&mut rt, Key::Left);
    let after = set_for(&rt, READY);
    assert_ne!(after, before, "an arrow moves the colour");
    assert!((screen(&rt).picked.s - (colour("#2f6fdb").to_hsv().s - 0.01)).abs() < 1e-4);
    // Tab goes from the field to the bar, and the picker stays.
    testkit::press(&mut rt, Key::Tab);
    testkit::step(&mut rt);
    assert_eq!(screen(&rt).picker, Some(READY));
    let hue = screen(&rt).picked.h;
    testkit::press(&mut rt, Key::Right);
    assert!(
        (screen(&rt).picked.h - (hue + 1.0)).abs() < 1e-4,
        "the bar has the keys"
    );
    // Escape shuts it and gives the keyboard back to the swatch.
    testkit::press(&mut rt, Key::Escape);
    testkit::step(&mut rt);
    assert_eq!(screen(&rt).picker, None);
    testkit::press(&mut rt, Key::Text(" ".into()));
    testkit::step(&mut rt);
    assert_eq!(
        screen(&rt).picker,
        Some(READY),
        "the swatch has the keyboard again"
    );
}

#[test]
fn in_a_window_too_short_for_either_side_the_picker_is_whole() {
    let height = 280.0;
    let mut rt = testkit::appearance_window_sized("appearance-picker", (TALL.0, height));
    still(&mut rt, "the scene in a short window");
    let [sx, sy, _, sh] = rect(&rt, &swatch(READY));
    let picker = rect(&rt, "mr-picker");
    let [_, _, _, h] = picker;
    assert_eq!(
        h,
        super::height(&rt.state.appearance.look(true)),
        "its height is known"
    );
    assert!(
        sy - 6.0 - h < 8.0 && sy + sh + 6.0 + h > height - 8.0,
        "neither side has room"
    );
    assert!(
        inside(picker, [0.0, 0.0, TALL.0, height]),
        "whole: {picker:?}"
    );
    assert!(
        picker[0] + picker[2] <= sx,
        "beside its swatch, which shows"
    );
    let [_, fy, _, fh] = rect(&rt, "mr-picker-field");
    assert_eq!(fh, FIELD.1);
    assert!(fy + fh <= height, "the field is not cut");
}

/// Turns the wheel one notch over the screen's colour heading and runs the frames that shut the
/// picker: the one that draws the scroll and the next.
fn one_notch(rt: &mut Runtime<AppearanceWindow>) {
    let (x, y) = point_in(rt, "mr-colors-heading", (0.1, 0.5));
    rt.wheel_event(WheelEvent::new(0.0, -40.0).at(x, y));
    frames(rt, 2);
}

#[test]
fn the_first_scroll_after_any_opening_shuts_the_picker() {
    // After a switch from one swatch to another, in a window the screen scrolls in.
    let mut rt = testkit::appearance_window("appearance-theme");
    open(&mut rt, ThemeKey::WindowBackground);
    // A swatch in view that the open picker, over its own swatch, does not cover.
    open(&mut rt, ThemeKey::Border);
    one_notch(&mut rt);
    assert_eq!(screen(&rt).picker, None, "after a switch");
    assert!(!testkit::drawn(&rt, "mr-picker"));
    // After Escape and opening again.
    open(&mut rt, ThemeKey::Accent);
    testkit::press(&mut rt, Key::Escape);
    testkit::step(&mut rt);
    open(&mut rt, ThemeKey::Accent);
    one_notch(&mut rt);
    assert_eq!(screen(&rt).picker, None, "after Escape and again");
    // After a scroll shut one, the next opening.
    open(&mut rt, ThemeKey::Accent);
    one_notch(&mut rt);
    open(&mut rt, ThemeKey::WindowBackground);
    one_notch(&mut rt);
    assert_eq!(screen(&rt).picker, None, "after a scroll and again");
    // The scene's, once its reveal has run.
    let mut rt = testkit::appearance_window("appearance-picker");
    assert_eq!(screen(&rt).reveal, None);
    let (x, y) = point_in(&rt, "mr-color-status.readyBackground", (0.1, 0.5));
    rt.wheel_event(WheelEvent::new(0.0, 40.0).at(x, y));
    frames(&mut rt, 2);
    assert_eq!(screen(&rt).picker, None, "the scene's");
}

#[test]
fn a_drag_in_the_picker_leaves_no_looks_behind() {
    let mut rt = window("appearance-theme");
    // A colour no other test sets: every look of the drag is this test's alone, and looks are
    // counted on the thread that made them.
    let own = colour("#0d1e2f");
    Appearance::set_color(
        &mut rt.state,
        "harbour",
        ThemeKey::SyntaxPunctuation,
        Some(own),
    );
    rt.invalidate();
    testkit::step(&mut rt);
    open(&mut rt, READY);
    frames(&mut rt, 10);
    let (before, made) = (theme::live_looks(), theme::made_looks());
    let from = point_in(&rt, "mr-picker-field", (0.05, 0.05));
    hold(&mut rt, from);
    for i in 1..=200 {
        let t = i as f32 / 200.0;
        let to = point_in(&rt, "mr-picker-field", (0.05 + 0.9 * t, 0.05 + 0.9 * t));
        move_to(&mut rt, to);
    }
    let passed = theme::made_looks() - made;
    assert!(
        passed >= 100,
        "a look for each colour the drag passed: {passed}"
    );
    let (x, y) = rt.pointer().unwrap();
    rt.pointer_up(x, y);
    frames(&mut rt, 1);
    testkit::press(&mut rt, Key::Escape);
    still(&mut rt, "Escape after the drag");
    assert_eq!(screen(&rt).picker, None);
    let live = theme::live_looks();
    assert!(
        live <= before + 8,
        "{live} looks live, {before} before a drag through {passed}"
    );
}
