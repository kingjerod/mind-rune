//! The tests of the Appearance window beside the main window: one set of data, two windows.

use std::collections::HashMap;

use mr_core::ItemBody;
use mr_core::theme::Theme;
use mr_core::theme::color::Rgba;
use mr_core::theme::keys::Key as ThemeKey;
use mr_core::theme::{Base, BuiltIn, Settings};
use rune::{Color, ElementInfo, Env, Family, Key, Runtime, Shell, TextStyle};

use crate::appearance::{Appearance, Choice, Font, SETTINGS_KEY};
use crate::appearance_window::{self, AppearanceWindow, Link, MIN_SIZE, SIZE};
use crate::glue::{self, Ui};
use crate::testkit::{self, Pair};
use crate::{demo, theme};

/// The Appearance window tall enough for every row of colours to be on screen.
const TALL: (f32, f32) = (440.0, 2400.0);

fn colour(hex: &str) -> Rgba {
    Rgba::parse(hex).unwrap()
}

fn hex(key: ThemeKey) -> String {
    format!("mr-color-{}-hex", key.id())
}

/// The fill of the user's message in the main window's shown session.
fn bubble(rt: &Runtime<Ui>) -> Color {
    let message = testkit::shown_session_items(rt)
        .iter()
        .find(|item| matches!(item.body, ItemBody::User { .. }))
        .expect("the user's message")
        .id;
    let key = format!("mr-user-{}", message.0);
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key.as_str()))
        .expect("the bubble")
        .fill
}

/// The fill of the main window behind everything: the kit's shell.
fn window_fill(rt: &Runtime<Ui>) -> Color {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some("shell"))
        .expect("the shell")
        .fill
}

/// Types `text` in place of the colour of `key` in the window, as a person does: a click on the
/// colour's text, everything selected, the text typed.
fn type_colour(pair: &mut Pair, key: ThemeKey, text: &str) {
    pair.window(|rt| {
        testkit::click(rt, &hex(key));
        testkit::step(rt);
        testkit::press_with(rt, Key::Command('a'), testkit::ctrl());
        testkit::type_text(rt, text);
    });
}

/// The main window's "Appearance": the screen opens, and the Appearance window draws it.
fn open(pair: &mut Pair) {
    pair.main(|rt| {
        testkit::click(rt, "mr-appearance-open");
        testkit::step(rt);
    });
    pair.window(testkit::step);
}

/// The main window's next frame.
fn main_frame(pair: &mut Pair) {
    pair.main(|rt| rt.frame(1.0 / 60.0));
}

#[test]
fn a_change_in_the_window_is_drawn_by_the_main_window() {
    // Review Focus 1
    let mut pair = testkit::pair_sized("appearance-theme", (1200.0, 800.0), TALL);
    let key = ThemeKey::UserMessageBackground;
    let before = pair.main(|rt| bubble(rt));
    assert_ne!(before, theme::color(colour("#aa3300")));
    let woken = pair.window.state.main.asked().wakes;
    type_colour(&mut pair, key, "#aa3300");
    assert!(
        pair.window.state.main.asked().wakes > woken,
        "the main window was asked to wake"
    );
    main_frame(&mut pair);
    assert_eq!(
        pair.main(|rt| bubble(rt)),
        theme::color(colour("#aa3300")),
        "in the main window's next frame"
    );
}

#[test]
fn the_main_window_draws_no_screen_and_keeps_its_right_panel() {
    let size = (1800.0, 900.0);
    let open_panel = |rt: &mut Runtime<Ui>| {
        rt.update(|ui, _| ui.panel.toggle());
        rt.settle_all();
        testkit::step(rt);
    };
    let mut alone = testkit::window_sized("working", size);
    open_panel(&mut alone);
    let mut pair = testkit::pair_sized("appearance", size, crate::appearance_window::SIZE);
    pair.main(open_panel);
    assert!(
        pair.main(|rt| rt.state.appearance.screen.is_some()),
        "the screen is open"
    );
    pair.main(|rt| {
        assert!(
            !testkit::drawn(rt, "mr-appearance"),
            "no screen in the main window"
        );
        let scrim = theme::kit(true).c.scrim;
        assert!(
            !rt.elements().iter().any(|e| !e.exiting && e.fill == scrim),
            "no scrim"
        );
        for key in ["mr-panel", "mr-panel-title", "mr-panel-context"] {
            let at = testkit::rect(rt, key).unwrap_or_else(|| panic!("no {key}"));
            assert_eq!(
                Some(at),
                testkit::rect(&alone, key),
                "{key} where it is without it"
            );
        }
    });
    // The main window's keys and presses go on as they do without it.
    pair.main(|rt| {
        let a = testkit::add_session(rt, "/home/alex/a");
        let b = testkit::add_session(rt, "/home/alex/b");
        assert_eq!(testkit::focused(rt), Some(b));
        testkit::click(rt, &testkit::row_key(a));
        testkit::step(rt);
        assert_eq!(testkit::focused(rt), Some(a), "the row chose its session");
        assert!(
            rt.state.appearance.screen.is_some(),
            "the screen stays open"
        );
        testkit::press_with(rt, Key::Command('b'), testkit::ctrl_shift());
        assert!(!rt.state.sidebar.is_open(), "the sidebar's key");
    });
}

#[test]
fn the_button_and_ctrl_comma_open_the_window_once() {
    let mut pair = testkit::pair("appearance");
    pair.main(|rt| {
        rt.update(|host, _| Appearance::close_screen(host));
        testkit::step(rt);
    });
    let asked = pair.main.state.appearance_window.asked();
    open(&mut pair);
    let screen = pair.main(|rt| rt.state.appearance.screen.clone());
    let screen = screen.expect("the screen's state is there");
    assert_eq!(
        screen.selected,
        Choice::BuiltIn(BuiltIn::Slate),
        "the theme in use"
    );
    let now = pair.main.state.appearance_window.asked();
    assert_eq!(now.opens, asked.opens + 1, "one opening");
    // The window shows Harbour; Ctrl+comma in the main window brings it to the front.
    pair.window(|rt| {
        testkit::click(rt, "mr-theme-row-harbour");
        testkit::step(rt);
    });
    let harbour = Choice::User("harbour".into());
    pair.main(|rt| {
        testkit::press_with(rt, Key::Command(','), testkit::ctrl());
        testkit::step(rt);
    });
    let again = pair.main(|rt| rt.state.appearance.screen.clone()).unwrap();
    assert_eq!(
        again.selected, harbour,
        "the choice is kept: no second screen state"
    );
    let then = pair.main.state.appearance_window.asked();
    assert_eq!(then.opens, now.opens + 1, "brought to the front");
}

#[test]
fn closing_the_window_puts_the_themes_in_use_back() {
    let dir = tempfile::tempdir().unwrap();
    let harbour = std::str::from_utf8(demo::HARBOUR).unwrap();
    testkit::put(dir.path(), "harbour.json", harbour);
    let mut pair = testkit::pair_in(dir.path(), false, crate::appearance_window::SIZE);
    open(&mut pair);
    pair.window(|rt| {
        testkit::click(rt, "mr-theme-row-harbour");
        testkit::step(rt);
        testkit::click(rt, "mr-theme-rename");
        testkit::step(rt);
        testkit::type_text(rt, "Quay");
    });
    main_frame(&mut pair);
    assert_eq!(
        pair.main(|rt| window_fill(rt)),
        rune::color::hex("#0f1720").unwrap()
    );
    let woken = pair.window.state.main.asked().wakes;
    pair.window(|rt| rt.update(crate::appearance_window::closing));
    assert!(
        pair.window.state.main.asked().wakes > woken,
        "the main window was woken"
    );
    main_frame(&mut pair);
    pair.main(|rt| {
        let appearance = &rt.state.appearance;
        assert!(appearance.screen.is_none(), "shut");
        let theme = appearance.theme(&Choice::User("harbour".into())).unwrap();
        assert_eq!(theme.name(), "Quay", "the name typed is kept");
        assert!(!appearance.waits(), "nothing waits");
        assert!(std::ptr::eq(&*appearance.look(true), theme::kit(true)));
        assert_eq!(
            window_fill(rt),
            theme::kit(true).c.bg_deep,
            "the themes in use"
        );
    });
    let file = dir.path().join("mindrune/themes/harbour.json");
    let written = Theme::parse(&std::fs::read(&file).unwrap(), "harbour").unwrap();
    assert_eq!(written.name(), "Quay", "written");
}

#[test]
fn a_message_for_the_main_window_finds_the_data() {
    // Review Focus 2
    let dir = tempfile::tempdir().unwrap();
    let harbour = std::str::from_utf8(demo::HARBOUR).unwrap();
    testkit::put(dir.path(), "harbour.json", harbour);
    let settings = Settings {
        dark: Some("harbour".into()),
        ..Settings::default()
    };
    testkit::prefs_in(dir.path())
        .set(SETTINGS_KEY, &settings.to_value())
        .unwrap();
    let mut pair = testkit::pair_in(dir.path(), false, TALL);
    open(&mut pair);
    type_colour(&mut pair, ThemeKey::Accent, "#123456");
    pair.window(|rt| testkit::press(rt, Key::Enter));
    // The data is in the slot now: a message for the main window, as the backend's, the tray's
    // or a second launch's arrives, reads it in the main window's turn.
    assert!(pair.main.state.appearance.is_stand_in(), "between turns");
    let found = pair.main(|rt| {
        let mut found = None;
        rt.update(|ui, _| found = Some(ui.appearance.themes.len()));
        found
    });
    assert_eq!(found, Some(1), "Harbour is there");
    // The write that is due is the main window's poll's, while the window has no event.
    let file = dir.path().join("mindrune/themes/harbour.json");
    let accent = || {
        let theme = Theme::parse(&std::fs::read(&file).unwrap(), "harbour").unwrap();
        theme.get(ThemeKey::Accent)
    };
    assert_ne!(accent(), Some(colour("#123456")), "not at once");
    pair.main(|rt| {
        for _ in 0..60 {
            rt.frame(1.0 / 60.0);
        }
    });
    assert_eq!(
        accent(),
        Some(colour("#123456")),
        "written by the main window's poll"
    );
}

#[test]
fn no_scene_drops_the_links_between_the_windows() {
    // Real handles, as `main` makes them before the run.
    let mut app = rune::App::new(rune::AppSpec::new(
        "MindRune",
        (1200.0, 800.0),
        demo::ui,
        crate::view::view,
    ));
    let main = app.handle();
    let (window_app, window) = app.window(crate::appearance_window::spec(("Inter", "Inter"), true));
    for (name, scene) in demo::SCENES {
        let mut ui = demo::ui();
        ui.appearance_window = Link::to(window_app.clone(), Some(window.clone()));
        scene(&mut ui);
        assert!(
            ui.appearance_window.is_linked(),
            "the main window's scene {name}"
        );
    }
    for (name, scene) in crate::appearance_window::SCENES {
        let mut state = AppearanceWindow::demo();
        state.main = Link::to(main.clone(), None);
        scene(&mut state);
        assert!(state.main.is_linked(), "the window's scene {name}");
    }
}

#[test]
fn the_closing_work_runs_once_on_every_way_of_closing() {
    let escape = (Key::Escape, rune::Mods::default());
    let ctrl_comma = (Key::Command(','), testkit::ctrl());
    for (key, mods) in [escape, ctrl_comma] {
        let dir = tempfile::tempdir().unwrap();
        let harbour = std::str::from_utf8(demo::HARBOUR).unwrap();
        testkit::put(dir.path(), "harbour.json", harbour);
        let mut pair = testkit::pair_in(dir.path(), false, crate::appearance_window::SIZE);
        open(&mut pair);
        pair.window(|rt| {
            testkit::click(rt, "mr-theme-row-harbour");
            testkit::step(rt);
            testkit::click(rt, "mr-theme-rename");
            testkit::step(rt);
            testkit::type_text(rt, "Quay");
            testkit::press(rt, Key::Enter);
            testkit::step(rt);
            assert!(
                rt.state.appearance.waits(),
                "the new name waits to be written"
            );
        });
        let file = dir.path().join("mindrune/themes/harbour.json");
        let woken = pair.window.state.main.asked().wakes;
        pair.window(|rt| {
            testkit::press_with(rt, key.clone(), mods);
            assert_eq!(rt.shell_request.take(), Some(rune::Shell::Close), "{key:?}");
        });
        let after = pair.window.state.main.asked().wakes;
        assert!(after > woken, "the main window was woken ({key:?})");
        let written = Theme::parse(&std::fs::read(&file).unwrap(), "harbour").unwrap();
        assert_eq!(written.name(), "Quay", "written ({key:?})");
        // The `on_close` the close then runs finds nothing to close.
        std::fs::remove_file(&file).unwrap();
        pair.window(|rt| rt.update(crate::appearance_window::closing));
        assert_eq!(
            pair.window.state.main.asked().wakes,
            after,
            "no second wake ({key:?})"
        );
        assert!(!file.exists(), "nothing written again ({key:?})");
    }
}

/// The element keyed exactly `key`, not on its way out.
fn keyed<S: 'static>(rt: &Runtime<S>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no {key}"))
}

/// The text the element keyed `key` shows.
fn text_of<S: 'static>(rt: &Runtime<S>, key: &str) -> String {
    keyed(rt, key).text.unwrap_or_default()
}

/// The rectangle of every element that shows text, by its path.
fn text_rects<S: 'static>(rt: &Runtime<S>) -> HashMap<String, [f32; 4]> {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting && e.text.is_some())
        .map(|e| (e.path, e.rect))
        .collect()
}

/// The box of the tooltip of the reset of the text's colour, hovered until it shows.
fn reset_tooltip(rt: &mut Runtime<AppearanceWindow>) -> [f32; 4] {
    rt.pointer_move(1.0, 1.0);
    testkit::step(rt);
    let (x, y) = testkit::find(rt, "mr-color-foreground-reset").expect("the reset");
    rt.pointer_move(x, y);
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
    let (text, at) = rt.help_tooltip().expect("the tooltip shows");
    assert_eq!(text, "Back to the default");
    at
}

/// Ctrl+Shift+0, the way back.
fn ctrl_shift_0<S: 'static>(rt: &mut Runtime<S>) {
    testkit::press_with(rt, Key::Command('0'), testkit::ctrl_shift());
    testkit::step(rt);
}

/// Ctrl+Q.
fn ctrl_q<S: 'static>(rt: &mut Runtime<S>) {
    testkit::press_with(rt, Key::Command('q'), testkit::ctrl());
}

/// Settings kept in `dir` with a theme file, `unreadable.json`, whose text is the colour of
/// what it is written on, in use on the dark side.
fn unreadable_in_use(dir: &std::path::Path) {
    let unreadable = r##"{"name": "Unreadable", "base": "dark",
        "colors": {"foreground": "#202020", "tile.background": "#202020"}}"##;
    testkit::put(dir, "unreadable.json", unreadable);
    let settings = Settings {
        dark: Some("unreadable".into()),
        ..Settings::default()
    };
    testkit::prefs_in(dir)
        .set(SETTINGS_KEY, &settings.to_value())
        .unwrap();
}

#[test]
fn the_window_is_readable_whatever_is_chosen() {
    // Review Focus 4. What this can see: a text drawn in another font has another box, where
    // the box hugs the text. A text in a box of a fixed width (a colour's value, the words
    // before a control, a field) or one that fills its row (a list's option) keeps its box
    // whatever font draws it, so it would pass here in a font of the slots too. Rune tells no
    // element's text style to a test, so that cannot be read from the tree.
    let (sans, mono) = rune_theme_opencode::FAMILIES;
    // The window's switch of families stays out of every other test's measuring.
    let _families = rune::text::with_families(sans, mono);
    // The window on Harbour in the bundled fonts, as a run registers them.
    let mut state = AppearanceWindow::demo();
    demo::shows_harbour(&mut state);
    let text = rune::text::TextSystem::new(rune_theme_opencode::FONTS, (sans, mono));
    let env = Env {
        system_dark: true,
        scale: 1.0,
    };
    let mut rt = Runtime::with_text(state, appearance_window::view, TALL, env, text);
    testkit::step(&mut rt);
    let tooltip = reset_tooltip(&mut rt);
    // The list of the text's font open, so its rows and what it says when nothing is found are
    // measured too. Its search's placeholder is drawn by the field, not a text of its own: it
    // cannot be measured.
    testkit::click(&mut rt, "mr-font-text-trigger");
    testkit::step(&mut rt);
    let before = text_rects(&rt);
    assert!(before.len() > 50, "{} texts", before.len());
    for part in ["Fira Sans", "No font of that name", "Default"] {
        let measured = rt.elements().into_iter().any(|e| {
            !e.exiting
                && e.path.contains("mr-font-text-")
                && e.text.as_deref() == Some(part)
                && before.contains_key(&e.path)
        });
        assert!(measured, "{part} in the font list");
    }
    // Families no style of the window names: the mono font behind the sans slot, the sans
    // behind the mono one. A text in the sans slot is drawn in another font now.
    rt.set_font_families(mono, sans);
    let probe = TextStyle::new(13.0, 400.0);
    assert_ne!(
        rune::text::advance("Appearance", probe),
        rune::text::advance("Appearance", probe.family(Family::Named(sans))),
        "the slots hold other fonts"
    );
    // Harbour's text the colour of its tiles, and the text at its largest.
    rt.update(|window, _| {
        let grey = Rgba::parse("#202020");
        Appearance::set_color(window, "harbour", ThemeKey::Foreground, grey);
        Appearance::set_color(window, "harbour", ThemeKey::TileBackground, grey);
        Appearance::set_text_size(window, 16.0);
    });
    testkit::step(&mut rt);
    assert_eq!(rt.state.appearance.look(true).ty.ui.size, 16.0, "chosen");
    let after = text_rects(&rt);
    for (path, rect) in &before {
        assert_eq!(after.get(path), Some(rect), "{path}");
    }
    // The same screen with the bundled fonts behind the slots again: every text shown after
    // the change, those that came with it too ("Hard to read"), is where it was.
    rt.set_font_families(sans, mono);
    testkit::step(&mut rt);
    assert_eq!(text_rects(&rt), after, "in the slots' fonts or not");
    rt.set_font_families(mono, sans);
    testkit::step(&mut rt);
    testkit::press(&mut rt, Key::Escape);
    testkit::step(&mut rt);
    assert_eq!(reset_tooltip(&mut rt), tooltip, "the tooltip");
    let built_in = theme::kit(true);
    assert_eq!(
        keyed(&rt, crate::view::appearance::ROOT).fill,
        built_in.c.layer_01
    );
    let label = rt
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.path.contains("/mr-color-foreground/") && e.text.is_some())
        .expect("the label of the text's colour");
    assert_eq!(label.text_color, Some(built_in.c.text_base));
    // What the theme makes hard to read is said so: the check reads the theme chosen.
    let hard = rt.elements().into_iter().any(|e| {
        !e.exiting
            && e.path.contains("/mr-color-foreground/")
            && e.key.as_deref() == Some("mr-color-hard")
    });
    assert!(hard, "the text is hard to read on the tiles");
}

#[test]
fn the_windows_own_look_is_kept_for_the_run() {
    for dark in [true, false] {
        let own = appearance_window::own_look(dark);
        assert!(
            std::ptr::eq(own, appearance_window::own_look(dark)),
            "made once"
        );
        assert_eq!(own.dark, dark);
        assert_ne!(own.id, theme::kit(dark).id, "a look of its own");
    }
}

#[test]
fn the_swatches_show_the_chosen_theme_not_the_windows_look() {
    let rt = testkit::appearance_window_sized("appearance-theme", TALL);
    let key = "mr-color-status.readyBackground";
    let swatch = keyed(&rt, &format!("{key}-swatch"));
    assert_eq!(
        swatch.fill,
        rune::color::hex("#2f6fdb").unwrap(),
        "Harbour's"
    );
    let hex = keyed(&rt, &format!("{key}-hex"));
    assert_eq!(hex.text.as_deref(), Some("#2f6fdb"), "Harbour's value");
    let built_in = theme::kit(true);
    assert_eq!(
        hex.text_color,
        Some(built_in.c.text_base),
        "in the window's look"
    );
    // Harbour's text is #d8e1ea: the row's label is in the built-in text colour.
    let label = rt
        .elements()
        .into_iter()
        .find(|e| {
            !e.exiting
                && e.path.contains(&format!("/{key}/"))
                && e.key.as_deref() == Some("mr-color-label")
        })
        .expect("the row's label");
    assert_eq!(label.text_color, Some(built_in.c.text_base));
}

#[test]
fn the_way_back_from_either_window_reaches_both() {
    // Review Focus 1
    let dir = tempfile::tempdir().unwrap();
    unreadable_in_use(dir.path());
    let murky = r##"{"name": "Murky", "base": "dark",
        "colors": {"window.background": "#405060", "foreground": "#303030",
                   "tile.background": "#303030"}}"##;
    testkit::put(dir.path(), "murky.json", murky);
    let mut pair = testkit::pair_in(dir.path(), false, TALL);
    open(&mut pair);
    let heading = |pair: &mut Pair| {
        pair.window(|rt| {
            rt.frame(1.0 / 60.0);
            text_of(rt, "mr-colors-heading")
        })
    };
    assert_eq!(heading(&mut pair), "Colours of Unreadable");
    // From the main window: the Appearance window has it in its next frame.
    pair.main(ctrl_shift_0);
    assert_eq!(
        heading(&mut pair),
        "Colours of Slate",
        "in the window's next frame"
    );
    // From the Appearance window, with another unreadable theme chosen there: the main window
    // wears the built-in look in its next frame.
    pair.window(|rt| {
        testkit::click(rt, "mr-theme-row-murky");
        testkit::step(rt);
    });
    main_frame(&mut pair);
    assert_eq!(
        pair.main(|rt| window_fill(rt)),
        rune::color::hex("#405060").unwrap()
    );
    pair.window(ctrl_shift_0);
    main_frame(&mut pair);
    assert_eq!(
        pair.main(|rt| window_fill(rt)),
        theme::kit(true).c.bg_deep,
        "in the main window's next frame"
    );
    // A second launch's `--default-theme` reaches the window in its next frame too: on a pair
    // of its own, so no wake asked before it can stand in for the one it asks.
    let mut pair = testkit::pair_in(dir.path(), false, TALL);
    open(&mut pair);
    pair.window(|rt| {
        testkit::click(rt, "mr-theme-row-murky");
        testkit::step(rt);
    });
    assert_eq!(heading(&mut pair), "Colours of Murky");
    pair.main(|rt| {
        rt.update(|ui, tx| glue::launched_again(ui, tx, None, true));
        testkit::step(rt);
    });
    assert_eq!(
        heading(&mut pair),
        "Colours of Slate",
        "after a second launch"
    );
}

#[test]
fn the_main_window_wakes_the_window_only_while_the_screen_is_open() {
    let dir = tempfile::tempdir().unwrap();
    let mut pair = testkit::pair_in(dir.path(), false, SIZE);
    let wakes = |pair: &Pair| pair.main.state.appearance_window.asked().wakes;
    pair.main(|rt| {
        ctrl_shift_0(rt);
        rt.update(|ui, tx| glue::launched_again(ui, tx, None, true));
        testkit::step(rt);
    });
    assert_eq!(wakes(&pair), 0, "the screen is shut: nothing to draw");
    open(&mut pair);
    let open_wakes = wakes(&pair);
    assert!(open_wakes > 0);
    pair.main(ctrl_shift_0);
    assert_eq!(wakes(&pair), open_wakes + 1, "open: woken");
}

#[test]
fn the_way_back_gets_through_what_lies_over_the_screen() {
    let mut rt = testkit::appearance_window("appearance-theme");
    let harbour = Choice::User("harbour".into());
    let selected = |rt: &Runtime<AppearanceWindow>| {
        rt.state
            .appearance
            .screen
            .as_ref()
            .unwrap()
            .selected
            .clone()
    };
    testkit::click(&mut rt, "mr-theme-delete");
    testkit::step(&mut rt);
    assert!(rt.state.appearance.screen.as_ref().unwrap().delete_ask);
    let woken = rt.state.main.asked().wakes;
    ctrl_shift_0(&mut rt);
    assert_eq!(selected(&rt), Choice::BuiltIn(BuiltIn::Slate));
    assert!(!rt.state.appearance.screen.as_ref().unwrap().delete_ask);
    assert!(
        rt.state.main.asked().wakes > woken,
        "the main window is woken"
    );
    assert!(
        rt.state.appearance.theme(&harbour).is_some(),
        "nothing deleted"
    );
}

#[test]
fn opening_the_window_asks_for_the_fonts_and_opens_its_lists_shut() {
    let dir = tempfile::tempdir().unwrap();
    let mut pair = testkit::pair_in(dir.path(), false, SIZE);
    assert_eq!(pair.main.state.appearance_window.asked().fonts, 0);
    open(&mut pair);
    assert_eq!(pair.main.state.appearance_window.asked().fonts, 1, "asked");
    pair.window(|rt| {
        assert_eq!(rt.state.fonts, demo::fonts(), "a test reads none");
        testkit::click(rt, "mr-font-text-trigger");
        testkit::step(rt);
        assert!(testkit::drawn(rt, "mr-font-text-content"));
    });
    // The main window closes, hiding this one with its list open: it opens with it shut.
    pair.main(|rt| rt.update(glue::closing));
    pair.window(testkit::step);
    assert!(
        pair.window.state.font_list(Font::Text).is_open(),
        "left open"
    );
    open(&mut pair);
    pair.window(|rt| {
        assert!(!rt.state.font_list(Font::Text).is_open());
        assert!(!testkit::drawn(rt, "mr-font-text-content"));
    });
    // Asked again, the window, which has read them, reads none.
    assert_eq!(pair.main.state.appearance_window.asked().fonts, 2);
}

#[test]
fn closing_or_leaving_the_main_window_closes_the_appearance_window() {
    // Review Focus 3
    for leave in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let harbour = std::str::from_utf8(demo::HARBOUR).unwrap();
        testkit::put(dir.path(), "harbour.json", harbour);
        let mut pair = testkit::pair_in(dir.path(), false, TALL);
        let session = leave.then(|| pair.main(|rt| testkit::add_session(rt, "/home/alex/a")));
        open(&mut pair);
        pair.window(|rt| {
            testkit::click(rt, "mr-theme-row-harbour");
            testkit::step(rt);
        });
        type_colour(&mut pair, ThemeKey::Accent, "#123456");
        let typing = pair.window(|rt| {
            rt.state
                .appearance
                .screen
                .as_ref()
                .unwrap()
                .typing
                .is_some()
        });
        assert!(typing, "a colour is being typed ({leave})");
        let asked = pair.main.state.appearance_window.asked();
        pair.main(|rt| match session {
            None => rt.update(glue::closing),
            Some(key) => {
                let open = rt.state.app.sessions.get(key).unwrap().open.unwrap();
                rt.update(|ui, _| {
                    let effects = ui.app.open_failed(open, mr_agent::AgentError::NotInstalled);
                    glue::run(ui, effects);
                });
                rt.frame(1.0 / 60.0);
                assert_eq!(rt.state.app.screen, mr_core::Screen::NotInstalled);
            }
        });
        let now = pair.main.state.appearance_window.asked();
        assert_eq!(
            now.hides,
            asked.hides + 1,
            "the window is asked to hide ({leave})"
        );
        assert!(now.wakes > asked.wakes, "and woken ({leave})");
        pair.main(|rt| {
            let appearance = &rt.state.appearance;
            assert!(appearance.screen.is_none(), "shut ({leave})");
            let theme = appearance.theme(&Choice::User("harbour".into())).unwrap();
            assert_eq!(
                theme.get(ThemeKey::Accent),
                Some(colour("#123456")),
                "kept ({leave})"
            );
            assert!(!appearance.waits(), "nothing waits ({leave})");
            assert!(
                std::ptr::eq(&*appearance.look(true), theme::kit(true)),
                "{leave}"
            );
        });
        let file = dir.path().join("mindrune/themes/harbour.json");
        let written = Theme::parse(&std::fs::read(&file).unwrap(), "harbour").unwrap();
        assert_eq!(
            written.get(ThemeKey::Accent),
            Some(colour("#123456")),
            "written ({leave})"
        );
        // The window draws the screen shut in its next frame; its own close, should it come,
        // finds nothing to close.
        pair.window(|rt| {
            rt.frame(1.0 / 60.0);
            assert!(!testkit::drawn(rt, "mr-appearance-scroll"), "{leave}");
        });
        std::fs::remove_file(&file).unwrap();
        let wakes = pair.window.state.main.asked().wakes;
        pair.window(|rt| rt.update(appearance_window::closing));
        assert_eq!(pair.window.state.main.asked().wakes, wakes, "{leave}");
        assert!(!file.exists(), "nothing written again ({leave})");
        let hides = pair.main.state.appearance_window.asked().hides;
        if !leave {
            pair.main(|rt| rt.update(glue::closing));
            assert_eq!(
                pair.main.state.appearance_window.asked().hides,
                hides,
                "once"
            );
        }
    }
}

#[test]
fn ctrl_q_in_the_window_asks_the_main_window_to_quit() {
    // A turn is running: the question shows in the main window. The question about deleting a
    // theme in the Appearance window is that window's own, and stays.
    let mut pair = testkit::pair("appearance-theme");
    pair.window(|rt| {
        testkit::click(rt, "mr-theme-delete");
        testkit::step(rt);
        assert!(testkit::drawn(rt, "mr-appearance-delete-dialog"));
    });
    let sent = pair.window.state.main.asked().sent;
    pair.window(|rt| {
        ctrl_q(rt);
        assert_eq!(
            rt.shell_request.take(),
            None,
            "nothing quits in the window's own turn"
        );
    });
    assert_eq!(pair.window.state.main.asked().sent, sent + 1, "one request");
    assert!(!pair.main.state.quit_ask);
    pair.main(|rt| {
        testkit::step(rt);
        assert!(rt.state.quit_ask);
        assert!(testkit::drawn(rt, "mr-quit-dialog"), "the question shows");
        assert_eq!(rt.shell_request.take(), None);
    });
    pair.window(|rt| {
        rt.frame(1.0 / 60.0);
        assert!(
            testkit::drawn(rt, "mr-appearance-delete-dialog"),
            "it stays"
        );
    });
    // Nothing would be cut off: it quits, and what waits is written once.
    let dir = tempfile::tempdir().unwrap();
    let harbour = std::str::from_utf8(demo::HARBOUR).unwrap();
    testkit::put(dir.path(), "harbour.json", harbour);
    let mut pair = testkit::pair_in(dir.path(), false, SIZE);
    open(&mut pair);
    pair.window(|rt| {
        testkit::click(rt, "mr-theme-row-harbour");
        testkit::step(rt);
        testkit::click(rt, "mr-theme-rename");
        testkit::step(rt);
        testkit::type_text(rt, "Quay");
        testkit::press(rt, Key::Enter);
        testkit::step(rt);
        assert!(rt.state.appearance.waits());
        ctrl_q(rt);
    });
    let file = dir.path().join("mindrune/themes/harbour.json");
    pair.main(|rt| {
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.shell_request.take(), Some(Shell::Quit));
        assert!(rt.state.quitting);
    });
    let written = Theme::parse(&std::fs::read(&file).unwrap(), "harbour").unwrap();
    assert_eq!(written.name(), "Quay", "written");
    // Rune's quit then runs the main window's `on_quit`: nothing is written again.
    std::fs::remove_file(&file).unwrap();
    pair.main(|rt| rt.update(glue::quitting));
    assert!(!file.exists(), "written once");
}

#[test]
fn quitting_keeps_a_name_being_typed() {
    // Ctrl+Q in the Appearance window, then the main window's own, with the rename field still
    // open: the name typed is kept, as closing the window keeps it, and written.
    for from_window in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let harbour = std::str::from_utf8(demo::HARBOUR).unwrap();
        testkit::put(dir.path(), "harbour.json", harbour);
        let mut pair = testkit::pair_in(dir.path(), false, SIZE);
        open(&mut pair);
        pair.window(|rt| {
            testkit::click(rt, "mr-theme-row-harbour");
            testkit::step(rt);
            testkit::click(rt, "mr-theme-rename");
            testkit::step(rt);
            testkit::type_text(rt, "Quay");
            let screen = rt.state.appearance.screen.as_ref().unwrap();
            assert!(screen.renaming.is_some(), "the name is being typed");
            if from_window {
                ctrl_q(rt);
            }
        });
        pair.main(|rt| {
            if !from_window {
                ctrl_q(rt);
            }
            rt.frame(1.0 / 60.0);
            assert_eq!(rt.shell_request.take(), Some(Shell::Quit));
            assert!(!rt.state.appearance.waits(), "nothing waits");
        });
        let file = dir.path().join("mindrune/themes/harbour.json");
        let written = Theme::parse(&std::fs::read(&file).unwrap(), "harbour").unwrap();
        assert_eq!(
            written.name(),
            "Quay",
            "kept (from the window: {from_window})"
        );
    }
}

#[test]
fn quitting_from_the_window_brings_the_question_forward() {
    // A turn is running: the question shows in the main window, which is asked to come to
    // the front, where it may be behind the Appearance window.
    let mut pair = testkit::pair("appearance");
    pair.window(ctrl_q);
    assert_eq!(pair.window.state.main.asked().opens, 0);
    pair.main(|rt| {
        testkit::step(rt);
        assert!(testkit::drawn(rt, "mr-quit-dialog"), "the question shows");
    });
    pair.window(testkit::step);
    assert_eq!(
        pair.window.state.main.asked().opens,
        1,
        "the main window opens"
    );
    // Nothing would be cut off: it quits, and nothing opens.
    let dir = tempfile::tempdir().unwrap();
    let mut pair = testkit::pair_in(dir.path(), false, SIZE);
    open(&mut pair);
    pair.window(ctrl_q);
    pair.main(|rt| {
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.shell_request.take(), Some(Shell::Quit));
    });
    pair.window(testkit::step);
    assert_eq!(pair.window.state.main.asked().opens, 0, "nothing opens");
}

#[test]
fn no_other_key_of_the_main_window_acts_in_the_window() {
    let mut pair = testkit::pair("appearance");
    let tiles = pair.main(|rt| testkit::tile_keys(rt));
    let asked = pair.window.state.main.asked();
    let keys = [
        (Key::Command('b'), testkit::ctrl_shift()),
        (Key::Command('n'), testkit::ctrl()),
        (Key::Command('n'), testkit::ctrl_shift()),
        (Key::Command('w'), testkit::ctrl()),
    ];
    pair.window(|rt| {
        for (key, mods) in keys {
            testkit::press_with(rt, key, mods);
        }
        assert!(rt.state.appearance.screen.is_some(), "the screen stays");
    });
    assert_eq!(
        pair.window.state.main.asked(),
        asked,
        "nothing asked of the main window"
    );
    pair.main(|rt| {
        assert!(rt.state.sidebar.is_open());
        assert!(rt.state.folder_menu.is_none());
        assert_eq!(testkit::tile_keys(rt), tiles);
    });
}

#[test]
fn the_picker_stays_inside_the_appearance_window() {
    let (w, h) = MIN_SIZE;
    let mut rt = testkit::appearance_window_sized("appearance-theme", MIN_SIZE);
    // The colours scrolled up to the window's top, then the lowest swatch wholly in it.
    rt.update(|_, tx| {
        tx.instant();
        tx.scroll_key_to("mr-colors", 0.0);
    });
    testkit::step(&mut rt);
    let low = rt
        .elements()
        .into_iter()
        .filter(|e| {
            let key = e.key.as_deref().unwrap_or_default();
            let [x, y, sw, sh] = e.rect;
            !e.exiting
                && key.starts_with("mr-color-")
                && key.ends_with("-swatch")
                && e.visible == e.rect
                && x >= 0.0
                && y >= 0.0
                && x + sw <= w
                && y + sh <= h
        })
        .max_by(|a, b| a.rect[1].total_cmp(&b.rect[1]))
        .expect("a swatch in the window");
    assert!(low.rect[1] > h / 2.0, "low in the window: {:?}", low.rect);
    let key = low.key.unwrap();
    testkit::click(&mut rt, &key);
    testkit::step(&mut rt);
    let picker = keyed(&rt, "mr-picker");
    let elements = rt.elements();
    let surface = picker.parent.map_or(picker.rect, |at| elements[at].rect);
    for [x, y, pw, ph] in [picker.rect, surface] {
        assert!(x >= 0.0 && y >= 0.0, "{key}: {x} {y}");
        assert!(x + pw <= w && y + ph <= h, "{key}: {x} {y} {pw} {ph}");
    }
}

/// The keyboard goes to the Appearance window, or leaves it, as Rune tells its `on_focus`.
fn window_focus(pair: &mut Pair, focused: bool) {
    pair.window(|rt| rt.update(|window, tx| appearance_window::focus_changed(window, focused, tx)));
}

/// The keyboard goes to the main window, or leaves it, as Rune tells its `on_focus`.
fn main_focus(pair: &mut Pair, focused: bool) {
    pair.main(|rt| rt.update(|ui, tx| glue::focus_changed(ui, focused, tx)));
}

/// Whether the main window's core holds that the user is looking, in its next turn.
fn looking(pair: &mut Pair) -> bool {
    pair.main(|rt| rt.state.app.looking())
}

/// The main window of the `empty` scene, a notifier listening, and the Appearance window beside
/// it with the screen open; then a turn of the focused session, sent now, that ends a second
/// after it starts, and the notes the notifier was told.
fn a_turn_beside_the_window(
    keyboard: impl FnOnce(&mut Pair),
) -> (Pair, mr_core::SessionKey, Vec<crate::notify::Note>) {
    use mr_agent::{FakeStep, SessionEvent, TurnSummary};
    let mut main = testkit::window("empty");
    let (notifier, told) = std::sync::mpsc::channel();
    main.state.notifier = Some(notifier);
    let key = testkit::focused(&main).unwrap();
    let mut pair = Pair::of(main);
    open(&mut pair);
    keyboard(&mut pair);
    pair.main(|rt| {
        rt.state.fake.clone().unwrap().reply(vec![
            FakeStep::at(0.0, SessionEvent::TurnStarted),
            FakeStep::at(
                1.0,
                SessionEvent::TurnFinished(TurnSummary {
                    cost_usd: 0.0,
                    context_used: None,
                    duration_ms: 1,
                    interrupted: false,
                }),
            ),
        ]);
        let ui = &mut rt.state;
        let effects = ui.app.submit(key, "Tidy the notes");
        glue::run(ui, effects);
        let mut now = 100.0;
        let idle =
            |ui: &Ui| ui.app.sessions.get(key).unwrap().session.phase == mr_core::Phase::Idle;
        while !idle(ui) && now < 110.0 {
            now += 0.25;
            glue::poll(ui, now, &mut rune::Tx::default());
        }
        assert!(idle(ui), "the turn ended");
        assert_eq!(ui.app.focused(), Some(key));
    });
    let told = told.try_iter().collect();
    (pair, key, told)
}

#[test]
fn the_app_is_active_while_either_window_has_the_keyboard() {
    // The keyboard goes from the main window to the Appearance window beside it: the user is
    // still looking, so a turn that ends in the focused tile is seen and notifies nothing.
    let (mut pair, key, told) = a_turn_beside_the_window(|pair| {
        main_focus(pair, false);
        window_focus(pair, true);
        assert!(
            looking(pair),
            "active while the Appearance window has the keyboard"
        );
    });
    assert!(
        !told
            .iter()
            .any(|note| matches!(note, crate::notify::Note::Show { .. })),
        "no notification: {told:?}"
    );
    let unseen = pair.main(|rt| rt.state.app.sessions.get(key).unwrap().unseen);
    assert!(!unseen, "the focused tile is not left ready");
    // Back to the main window, and to the Appearance window again: active all along.
    window_focus(&mut pair, false);
    main_focus(&mut pair, true);
    assert!(looking(&mut pair));
    main_focus(&mut pair, false);
    window_focus(&mut pair, true);
    assert!(looking(&mut pair));
    // Both lose it, to another app: not active.
    window_focus(&mut pair, false);
    assert!(!looking(&mut pair));

    // With neither window holding the keyboard, the same turn is notified, as before. The
    // window opened with it, so it loses it too, to another app.
    let (mut pair, key, told) = a_turn_beside_the_window(|pair| {
        window_focus(pair, true);
        main_focus(pair, false);
        window_focus(pair, false);
        assert!(!looking(pair));
    });
    assert!(
        told.iter()
            .any(|note| matches!(note, crate::notify::Note::Show { .. })),
        "notified: {told:?}"
    );
    assert!(pair.main(|rt| rt.state.app.sessions.get(key).unwrap().unseen));
}

#[test]
fn the_appearance_window_opened_again_holds_the_keyboard_without_a_focus_change() {
    // On Wayland a hidden window is destroyed, and Rune still holds it focused: when it opens
    // again with the keyboard, no focus change comes. Opening counts it as holding the keyboard.
    let dir = tempfile::tempdir().unwrap();
    let mut pair = testkit::pair_in(dir.path(), false, appearance_window::SIZE);
    open(&mut pair);
    main_focus(&mut pair, false);
    window_focus(&mut pair, true);
    pair.window(|rt| testkit::press(rt, Key::Escape));
    assert!(!looking(&mut pair), "shut, and the main window lost it");
    main_focus(&mut pair, true);
    open(&mut pair);
    main_focus(&mut pair, false);
    assert!(
        looking(&mut pair),
        "opened again: the Appearance window has the keyboard"
    );
    // It goes on as before: clicking out to another app ends it.
    window_focus(&mut pair, false);
    assert!(!looking(&mut pair));
}

#[test]
fn the_appearance_window_brought_forward_while_open_is_left_as_its_focus_says() {
    // Ctrl+comma in the main window while the Appearance window is open: on Wayland it may only
    // be marked urgent and never get the keyboard, so the press does not count it as holding it.
    let dir = tempfile::tempdir().unwrap();
    let mut pair = testkit::pair_in(dir.path(), false, appearance_window::SIZE);
    open(&mut pair);
    main_focus(&mut pair, false);
    window_focus(&mut pair, true);
    window_focus(&mut pair, false);
    main_focus(&mut pair, true);
    open(&mut pair);
    main_focus(&mut pair, false);
    assert!(
        !looking(&mut pair),
        "no window has the keyboard: away, and notified"
    );
}

#[test]
fn the_appearance_window_opened_and_never_focused_counts_as_holding_the_keyboard() {
    // The accepted cost (ruling W16): a window opened that the desktop never gives the keyboard
    // counts as holding it until it gains it and loses it once.
    let dir = tempfile::tempdir().unwrap();
    let mut pair = testkit::pair_in(dir.path(), false, appearance_window::SIZE);
    open(&mut pair);
    main_focus(&mut pair, false);
    assert!(looking(&mut pair), "counted present");
    window_focus(&mut pair, true);
    window_focus(&mut pair, false);
    assert!(!looking(&mut pair), "away once it gains and loses it");
}

#[test]
fn the_appearance_window_shut_with_the_keyboard_no_longer_holds_it() {
    // Shut by its own close (Escape), and hidden by the main window (closed to the tray): no
    // focus change may come for a hidden window, so the shutting itself lets the keyboard go.
    for own in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let mut pair = testkit::pair_in(dir.path(), false, appearance_window::SIZE);
        open(&mut pair);
        main_focus(&mut pair, false);
        window_focus(&mut pair, true);
        assert!(looking(&mut pair), "{own}");
        if own {
            pair.window(|rt| testkit::press(rt, Key::Escape));
            assert!(pair.main(|rt| rt.state.appearance.screen.is_none()), "shut");
            assert!(
                !looking(&mut pair),
                "only the main window could hold it, and does not"
            );
        } else {
            pair.main(|rt| rt.update(glue::closing));
            assert!(pair.main(|rt| rt.state.appearance.screen.is_none()), "shut");
            // The main window shows again and gets the keyboard back, then loses it.
            pair.main(|rt| {
                rt.update(|ui, tx| glue::shown(ui, true, tx));
            });
            main_focus(&mut pair, true);
            main_focus(&mut pair, false);
            assert!(!looking(&mut pair), "the hidden window holds nothing");
        }
    }
}

#[test]
fn what_the_main_window_puts_away_leaves_the_appearance_window_alone() {
    // A picture opened large and a question about deleting in the main window are the main
    // window's own: the question and the list in the Appearance window stay.
    let mut main = testkit::window("viewer");
    let viewing = main
        .state
        .viewing
        .as_ref()
        .expect("the scene's picture is open");
    let (key, picture) = (viewing.key, viewing.picture);
    main.update(|ui, _| glue::close_picture(ui));
    testkit::step(&mut main);
    // Harbour among the themes, the screen open.
    demo::shows_built_in(&mut main.state);
    let mut pair = Pair::of(main);
    pair.window(|rt| {
        testkit::click(rt, "mr-theme-row-harbour");
        testkit::step(rt);
        testkit::click(rt, "mr-theme-delete");
        testkit::step(rt);
        assert!(testkit::drawn(rt, "mr-appearance-delete-dialog"));
    });
    let asking = |pair: &mut Pair| {
        pair.window(|rt| {
            rt.frame(1.0 / 60.0);
            let screen = rt.state.appearance.screen.as_ref().unwrap();
            screen.delete_ask && testkit::drawn(rt, "mr-appearance-delete-dialog")
        })
    };
    pair.main(|rt| {
        rt.update(|ui, _| glue::open_picture(ui, key, picture));
        testkit::step(rt);
        assert!(rt.state.viewing.is_some(), "the picture is open large");
    });
    assert!(asking(&mut pair), "the question stays beside a picture");
    pair.main(|rt| {
        rt.update(|ui, _| glue::close_picture(ui));
        rt.update(|ui, _| glue::ask_delete_all(ui));
        assert!(rt.state.delete_ask.is_some(), "the main window asks");
        testkit::step(rt);
    });
    assert!(
        asking(&mut pair),
        "and beside a question of the main window's"
    );
    // The "When dark" list open in the Appearance window stays open too.
    pair.main(|rt| {
        rt.update(|ui, _| glue::put_away(ui));
        let screen = rt.state.appearance.screen.as_mut().unwrap();
        screen.delete_ask = false;
        screen.side_list = Some(Base::Dark);
        glue::put_away(&mut rt.state);
        let screen = rt.state.appearance.screen.as_ref().unwrap();
        assert_eq!(screen.side_list, Some(Base::Dark));
    });
}
