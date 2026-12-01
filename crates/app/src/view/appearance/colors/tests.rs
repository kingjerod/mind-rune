//! The tests of the colour rows.

use std::sync::Arc;

use mr_core::ItemBody;
use mr_core::theme::color::Rgba;
use mr_core::theme::keys::{Group, Key as ThemeKey};
use mr_core::theme::{Base, Resolved, Theme};
use rune::{Color, Key, Runtime};

use super::super::tests::{TALL, click, close, dark_named, open, selected, still, texts_of};
use crate::appearance::{Appearance, Choice, Stored};
use crate::appearance_window::{self, AppearanceWindow};
use crate::glue::{self, Ui};
use crate::testkit::{self, Pair};
use crate::{testkit::pair_sized, theme};

/// The Appearance window of `scene` alone, tall enough for every row of colours to be on
/// screen.
fn window(scene: &str) -> Runtime<AppearanceWindow> {
    testkit::appearance_window_sized(scene, TALL)
}

/// The main window of the `working` scene and the Appearance window of `scene` beside it, tall
/// enough for every row of colours to be on screen.
fn pair(scene: &str) -> Pair {
    pair_sized(scene, (1200.0, 800.0), TALL)
}

fn colour(hex: &str) -> Rgba {
    Rgba::parse(hex).unwrap()
}

/// Harbour, the theme the `appearance-theme` scene chooses.
fn harbour() -> Choice {
    Choice::User("harbour".into())
}

/// What the theme chosen in the screen sets for `key`.
fn set_for(rt: &Runtime<AppearanceWindow>, key: ThemeKey) -> Option<Rgba> {
    let appearance = &rt.state.appearance;
    let theme = appearance.theme(&selected(rt)).expect("a user's theme");
    theme.get(key)
}

/// The text of the element keyed `key`.
fn text_of(rt: &Runtime<AppearanceWindow>, key: &str) -> String {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no {key}"))
        .text
        .unwrap_or_default()
}

/// The key of the colour's text of `key`'s row.
fn hex(key: ThemeKey) -> String {
    format!("mr-color-{}-hex", key.id())
}

/// The fill of the user's message in the main window's shown session, in its next frame.
fn bubble(pair: &mut Pair) -> Color {
    pair.main(|rt| {
        rt.frame(1.0 / 60.0);
        drawn_bubble(rt)
    })
}

/// The fill of the user's message in the shown session.
fn drawn_bubble(rt: &Runtime<Ui>) -> Color {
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

/// Sets `key` in Harbour, as typing it would, and runs the frames that show it.
fn set_in_harbour(rt: &mut Runtime<AppearanceWindow>, key: ThemeKey, hex: &str) {
    Appearance::set_color(&mut rt.state, "harbour", key, Some(colour(hex)));
    rt.invalidate();
    testkit::step(rt);
}

fn select_all(rt: &mut Runtime<AppearanceWindow>) {
    testkit::press_with(rt, Key::Command('a'), testkit::ctrl());
}

#[test]
fn every_key_has_a_row_under_its_group() {
    let rt = window("appearance-theme");
    for &key in ThemeKey::ALL {
        let row = format!("mr-color-{}", key.id());
        assert!(testkit::drawn(&rt, &row), "{row}");
    }
    // In tree order: each group's heading, then the rows of its keys.
    let mut heading = None;
    let mut headings = Vec::new();
    for e in rt.elements().into_iter().filter(|e| !e.exiting) {
        let Some(key) = e.key else { continue };
        if key.starts_with("mr-colors-group-") {
            headings.push(e.text.clone().unwrap_or_default());
            heading = e.text;
        } else if let Some(id) = key.strip_prefix("mr-color-")
            && let Some(row) = ThemeKey::from_id(id)
        {
            assert_eq!(heading.as_deref(), Some(row.group().label()), "{id}");
        }
    }
    let labels: Vec<&str> = Group::ALL.iter().map(|group| group.label()).collect();
    assert_eq!(headings, labels);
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
    assert!(testkit::has_text(&rt, "Colours of Harbour"));
}

#[test]
fn a_row_shows_what_is_drawn_set_or_not() {
    let rt = window("appearance-theme");
    let ready = ThemeKey::StatusReadyBackground;
    assert_eq!(text_of(&rt, &hex(ready)), "#2f6fdb");
    assert!(testkit::drawn(&rt, "mr-color-status.readyBackground-reset"));
    // Harbour leaves the border out: plain Dark's, which a dark theme starts from.
    let plain = theme::look(Base::Dark, &Resolved::default(), 13.0);
    let border = theme::drawn(&plain, ThemeKey::Border).to_hex();
    assert_eq!(text_of(&rt, &hex(ThemeKey::Border)), border);
    assert!(!testkit::drawn(&rt, "mr-color-border-reset"));
    // The swatch is filled with it.
    let swatch = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("mr-color-status.readyBackground-swatch"))
        .expect("the swatch");
    assert_eq!(swatch.fill, theme::color(colour("#2f6fdb")));
    let [_, _, w, h] = swatch.rect;
    assert_eq!((w, h), (20.0, 20.0));
}

#[test]
fn typing_a_colour_changes_the_window_as_soon_as_it_reads() {
    let mut pair = pair("appearance-theme");
    let key = ThemeKey::UserMessageBackground;
    let before = bubble(&mut pair);
    pair.window(|rt| {
        assert_eq!(set_for(rt, key), None, "Harbour leaves it to the base");
        testkit::click(rt, &hex(key));
        still(rt, "a click on a colour's text");
        select_all(rt);
        testkit::type_text(rt, "#aa33");
        assert_eq!(set_for(rt, key), None, "nothing changed");
    });
    assert_eq!(bubble(&mut pair), before);
    pair.window(|rt| {
        testkit::type_text(rt, "00");
        assert_eq!(set_for(rt, key), Some(colour("#aa3300")));
    });
    assert_eq!(
        bubble(&mut pair),
        theme::color(colour("#aa3300")),
        "in the next frame"
    );
    // Escape puts back what was there before the typing began: nothing.
    pair.window(|rt| {
        testkit::press(rt, Key::Escape);
        assert_eq!(set_for(rt, key), None);
    });
    assert_eq!(bubble(&mut pair), before);
    // The rest is the window's.
    pair.window(|rt| {
        assert!(
            testkit::has_text(rt, "Colours of Harbour"),
            "the screen stays"
        );
        // Typing again and Return keeps it.
        click(rt, &hex(key));
        select_all(rt);
        testkit::type_text(rt, "#aa3300");
        testkit::press(rt, Key::Enter);
        still(rt, "Return in a colour");
        assert_eq!(set_for(rt, key), Some(colour("#aa3300")));
        assert_eq!(text_of(rt, &hex(key)), "#aa3300");
        assert!(
            rt.state
                .appearance
                .screen
                .as_ref()
                .unwrap()
                .typing
                .is_none()
        );
        assert!(testkit::drawn(rt, "mr-color-userMessage.background-reset"));
        // A text that is no colour when the typing ends is dropped.
        click(rt, &hex(key));
        select_all(rt);
        testkit::type_text(rt, "#zz");
        testkit::press(rt, Key::Enter);
        assert_eq!(set_for(rt, key), Some(colour("#aa3300")));
        assert_eq!(text_of(rt, &hex(key)), "#aa3300");
        // A short shape changes nothing while it is typed, and is kept when the typing ends.
        click(rt, &hex(key));
        select_all(rt);
        testkit::type_text(rt, "#0f8");
        assert_eq!(set_for(rt, key), Some(colour("#aa3300")));
        testkit::press(rt, Key::Enter);
        assert_eq!(set_for(rt, key), Some(colour("#00ff88")));
        assert_eq!(text_of(rt, &hex(key)), "#00ff88");
        // Backspaced down to no colour, Return puts back the colour from before the typing.
        click(rt, &hex(key));
        select_all(rt);
        testkit::type_text(rt, "#aa3300");
        assert_eq!(set_for(rt, key), Some(colour("#aa3300")));
        for _ in 0..5 {
            testkit::press(rt, Key::Backspace);
        }
        assert_eq!(text_of(rt, &hex(key)), "#a");
        assert_eq!(
            set_for(rt, key),
            Some(colour("#aa3300")),
            "nothing by halves"
        );
        testkit::press(rt, Key::Enter);
        assert_eq!(set_for(rt, key), Some(colour("#00ff88")));
        assert_eq!(text_of(rt, &hex(key)), "#00ff88");
    });
}

#[test]
fn a_press_in_a_field_and_out_again_changes_nothing() {
    let mut rt = window("appearance-theme");
    let before = rt.state.appearance.theme(&harbour()).unwrap().clone();
    // menu.background follows the window's colour: a press does not make it a colour of its own.
    click(&mut rt, &hex(ThemeKey::MenuBackground));
    testkit::press(&mut rt, Key::Enter);
    assert_eq!(rt.state.appearance.theme(&harbour()), Some(&before));
    assert!(!rt.state.appearance.waits(), "nothing to write");
}

#[test]
fn a_typing_ends_when_another_theme_is_chosen_and_edits_only_its_own() {
    let dir = tempfile::tempdir().unwrap();
    let other = dir.path().join("paper.json");
    std::fs::write(
        &other,
        r##"{"name": "Paper", "base": "dark", "colors": {"accent": "#101010"}}"##,
    )
    .unwrap();
    let mut rt = window("appearance-theme");
    // The import's dialog is open while a colour of Harbour is typed.
    click(&mut rt, "mr-theme-import");
    click(&mut rt, &hex(ThemeKey::Accent));
    select_all(&mut rt);
    testkit::type_text(&mut rt, "#123456");
    rt.resolve_file_dialog(Some(other)).unwrap();
    testkit::step(&mut rt);
    let paper = Choice::User("paper".into());
    assert_eq!(selected(&rt), paper);
    assert!(
        rt.state
            .appearance
            .screen
            .as_ref()
            .unwrap()
            .typing
            .is_none()
    );
    let accent = |rt: &Runtime<AppearanceWindow>, choice: &Choice| {
        let theme = rt.state.appearance.theme(choice).unwrap();
        theme.get(ThemeKey::Accent)
    };
    assert_eq!(accent(&rt, &harbour()), Some(colour("#123456")), "kept");
    assert_eq!(accent(&rt, &paper), Some(colour("#101010")), "untouched");
    testkit::press(&mut rt, Key::Escape);
    assert_eq!(accent(&rt, &paper), Some(colour("#101010")));
    assert_eq!(accent(&rt, &harbour()), Some(colour("#123456")));
}

#[test]
fn reset_takes_the_key_out_of_the_theme() {
    let mut pair = pair("appearance-theme");
    let ready = pair.main(|rt| {
        let ready = testkit::add_session(rt, "/home/alex/ready");
        rt.state.app.sessions.get_mut(ready).unwrap().unseen = true;
        glue::run(&mut rt.state, Vec::new());
        rt.invalidate();
        ready
    });
    let bar = |pair: &mut Pair| {
        pair.main(|rt| {
            rt.settle_all();
            testkit::step(rt);
            testkit::element(rt, &testkit::tile(ready, "mr-tile-header"))
                .expect("the header")
                .fill
        })
    };
    assert_eq!(bar(&mut pair), theme::color(colour("#2f6fdb")), "Harbour's");
    pair.window(|rt| {
        testkit::click(rt, "mr-color-status.readyBackground-reset");
        still(rt, "Reset");
        assert_eq!(set_for(rt, ThemeKey::StatusReadyBackground), None);
    });
    // Plain Dark's, which a dark theme's keys left out take their colours from.
    let plain = theme::look(Base::Dark, &Resolved::default(), 13.0);
    assert_eq!(bar(&mut pair), plain.ready.fill, "the built-in green");
    pair.window(|rt| {
        let reset = testkit::drawn(rt, "mr-color-status.readyBackground-reset");
        assert!(!reset);
    });
}

#[test]
fn a_followed_key_moves_with_the_key_it_follows() {
    let mut rt = window("appearance-theme");
    let (window, menu) = (ThemeKey::WindowBackground, ThemeKey::MenuBackground);
    assert_eq!(menu.follows(), Some(window));
    click(&mut rt, &hex(window));
    select_all(&mut rt);
    testkit::type_text(&mut rt, "#123456");
    assert_eq!(text_of(&rt, &hex(menu)), "#123456");
    assert!(!testkit::drawn(&rt, "mr-color-menu.background-reset"));
    // A press on another row's colour ends this typing, keeping it.
    click(&mut rt, &hex(menu));
    let screen = rt.state.appearance.screen.as_ref().unwrap();
    assert_eq!(screen.typing.as_ref().map(|(key, _)| *key), Some(menu));
    assert_eq!(set_for(&rt, window), Some(colour("#123456")));
    assert_eq!(text_of(&rt, &hex(window)), "#123456");
    assert_eq!(set_for(&rt, menu), None, "nothing typed in it");
}

#[test]
fn a_built_in_theme_shows_its_colours_and_cannot_be_changed() {
    let mut rt = window("appearance");
    assert!(testkit::has_text(
        &rt,
        "Slate is built in. Clone it to change its colours."
    ));
    // Plain Dark, whose user's messages the kit makes see-through.
    click(&mut rt, "mr-theme-row-dark");
    assert!(testkit::has_text(
        &rt,
        "Dark is built in. Clone it to change its colours."
    ));
    let plain = theme::look(Base::Dark, &Resolved::default(), 13.0);
    let window = ThemeKey::WindowBackground;
    let shown = theme::drawn(&plain, window).to_hex();
    assert_eq!(text_of(&rt, &hex(window)), shown);
    testkit::click(&mut rt, &hex(window));
    select_all(&mut rt);
    testkit::type_text(&mut rt, "#ff0000");
    testkit::press(&mut rt, Key::Enter);
    testkit::step(&mut rt);
    assert_eq!(text_of(&rt, &hex(window)), shown);
    assert!(Arc::ptr_eq(&rt.state.appearance.look(true), &plain));
    let resets = rt.elements().into_iter().filter(|e| {
        !e.exiting
            && e.key
                .as_deref()
                .is_some_and(|k| k.starts_with("mr-color-") && k.ends_with("-reset"))
    });
    assert_eq!(resets.count(), 0, "no Reset");
    // A ground the kit makes see-through, as the user's messages', is read over its tile.
    assert!(!testkit::has_text(&rt, "Hard to read"));
}

#[test]
fn leaving_the_field_ends_the_typing_and_keeps_it() {
    let mut rt = window("appearance-theme");
    let key = ThemeKey::Accent;
    click(&mut rt, &hex(key));
    select_all(&mut rt);
    testkit::type_text(&mut rt, "#336699");
    rt.update(|_, tx| tx.blur());
    testkit::step(&mut rt);
    still(&mut rt, "leaving the field");
    assert!(
        rt.state
            .appearance
            .screen
            .as_ref()
            .unwrap()
            .typing
            .is_none()
    );
    assert_eq!(set_for(&rt, key), Some(colour("#336699")));
    assert_eq!(text_of(&rt, &hex(key)), "#336699");
    // Escape now shuts the screen.
    testkit::press(&mut rt, Key::Escape);
    testkit::step(&mut rt);
    assert!(rt.state.appearance.screen.is_none());
}

#[test]
fn writing_too_close_to_its_ground_is_marked() {
    let mut rt = window("appearance-theme");
    let text = "mr-color-foreground";
    assert!(!texts_of(&rt, text).contains(&"Hard to read".to_owned()));
    set_in_harbour(&mut rt, ThemeKey::Foreground, "#808080");
    set_in_harbour(&mut rt, ThemeKey::TileBackground, "#808080");
    let texts = texts_of(&rt, text);
    assert_eq!(texts[0], "Text");
    assert_eq!(texts[1], "Hard to read", "after the label");
    let mark = rt
        .elements()
        .into_iter()
        .find(|e| {
            e.path.contains("/mr-color-foreground/") && e.text.as_deref() == Some("Hard to read")
        })
        .expect("the mark");
    // Drawn in the window's own look, as the rest of the row is.
    let own = appearance_window::own_look(true);
    assert_eq!(mark.text_color, Some(own.c.warning.fg));
    assert_eq!(mark.fill, Color::TRANSPARENT, "no ground of its own");
}

#[test]
fn a_newer_theme_and_skipped_values_are_said() {
    let mut rt = window("appearance-theme");
    let newer = "This theme was made for a newer version. What this version knows is shown.";
    let skipped = "1 value in this theme's file could not be read and takes its default.";
    assert!(!testkit::has_text(&rt, newer));
    assert!(!testkit::has_text(&rt, skipped));
    let file = br##"{"format": 3, "name": "Later", "base": "dark",
        "colors": {"accent": "blue", "foreground": "#d8e1ea"}}"##;
    let theme = Theme::parse(file, "later").unwrap();
    rt.state.appearance.themes.push(Stored {
        stem: "later".into(),
        theme,
    });
    rt.invalidate();
    rt.settle_all();
    testkit::step(&mut rt);
    click(&mut rt, "mr-theme-row-later");
    assert_eq!(selected(&rt), Choice::User("later".into()));
    assert!(testkit::has_text(&rt, newer));
    assert!(testkit::has_text(&rt, skipped));
    // Harbour, of this version, says neither.
    click(&mut rt, "mr-theme-row-harbour");
    assert_eq!(selected(&rt), harbour());
    assert!(!testkit::has_text(&rt, newer));
    // Two values that cannot be read are said as two.
    let two = "2 values in this theme's file could not be read and take their defaults.";
    let file = br##"{"name": "Two", "base": "dark", "colors": {"accent": "blue", "border": 7}}"##;
    rt.state.appearance.themes.push(Stored {
        stem: "two".into(),
        theme: Theme::parse(file, "two").unwrap(),
    });
    rt.invalidate();
    rt.settle_all();
    testkit::step(&mut rt);
    click(&mut rt, "mr-theme-row-two");
    assert_eq!(selected(&rt), Choice::User("two".into()));
    assert!(testkit::has_text(&rt, two));
    assert!(!testkit::has_text(&rt, skipped));
}

/// A theme whose file holds a value for `border` this version cannot read.
const ODD: &str =
    r##"{"name": "Odd", "base": "dark", "colors": {"border": 7, "accent": "#3d7fd9"}}"##;

/// The main window over a settings folder in `dir` with [`ODD`] in use and the Appearance
/// window open on it: the two, and the path of its file.
fn odd_window(dir: &std::path::Path) -> (Pair, std::path::PathBuf) {
    testkit::put(dir, "odd.json", ODD);
    dark_named(dir, "odd");
    let mut pair = testkit::pair_in(dir, false, TALL);
    open(&mut pair);
    let odd = pair.window(|rt| selected(rt));
    assert_eq!(odd, Choice::User("odd".into()));
    (pair, dir.join("mindrune/themes/odd.json"))
}

/// Runs `n` frames of a sixtieth of a second in the main window, its clock going with them:
/// its poll writes what is due.
fn frames(pair: &mut Pair, n: usize) {
    pair.main(|rt| {
        for _ in 0..n {
            rt.frame(1.0 / 60.0);
        }
    });
}

#[test]
fn a_colour_put_back_restores_the_theme_whole_and_leaves_its_file_alone() {
    // Escape in the window, then Ctrl+Shift+0 in the main window.
    for way_back in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let (mut pair, file) = odd_window(dir.path());
        let bytes = std::fs::read(&file).unwrap();
        let odd = Choice::User("odd".into());
        let before = pair.window(|rt| rt.state.appearance.theme(&odd).unwrap().clone());
        assert_eq!(before.skipped(), 1);
        pair.window(|rt| {
            click(rt, &hex(ThemeKey::Border));
            select_all(rt);
            testkit::type_text(rt, "#123456");
            assert_eq!(set_for(rt, ThemeKey::Border), Some(colour("#123456")));
        });
        if way_back {
            pair.main(|rt| {
                testkit::press_with(rt, Key::Command('0'), testkit::ctrl_shift());
                testkit::step(rt);
            });
        } else {
            pair.window(|rt| {
                testkit::press(rt, Key::Escape);
                testkit::step(rt);
            });
        }
        pair.main(|rt| {
            let theme = rt.state.appearance.theme(&odd).unwrap();
            assert_eq!(theme, &before, "the unreadable value is back ({way_back})");
            assert_eq!(theme.skipped(), 1);
            assert!(!rt.state.appearance.waits(), "nothing waits ({way_back})");
            Appearance::write_due(&mut rt.state, 1.0e6);
            Appearance::write_due(&mut rt.state, 2.0e6);
        });
        frames(&mut pair, 60);
        assert_eq!(std::fs::read(&file).unwrap(), bytes, "{way_back}");
        if pair.main(|rt| rt.state.appearance.screen.is_some()) {
            close(&mut pair);
        }
        assert_eq!(std::fs::read(&file).unwrap(), bytes, "{way_back}");
    }
}

#[test]
fn a_kept_colour_is_written_a_moment_after_the_typing_ends() {
    let dir = tempfile::tempdir().unwrap();
    let (mut pair, file) = odd_window(dir.path());
    let bytes = std::fs::read(&file).unwrap();
    let accent = |file: &std::path::Path| {
        let theme = Theme::parse(&std::fs::read(file).unwrap(), "odd").unwrap();
        theme.get(ThemeKey::Accent)
    };
    pair.window(|rt| {
        click(rt, &hex(ThemeKey::Accent));
        select_all(rt);
        testkit::type_text(rt, "#123456");
    });
    frames(&mut pair, 120);
    assert_eq!(
        std::fs::read(&file).unwrap(),
        bytes,
        "not while it is typed"
    );
    pair.window(|rt| testkit::press(rt, Key::Enter));
    frames(&mut pair, 6);
    assert_eq!(std::fs::read(&file).unwrap(), bytes, "not at once");
    frames(&mut pair, 60);
    assert_eq!(accent(&file), Some(colour("#123456")));
    let theme = Theme::parse(&std::fs::read(&file).unwrap(), "odd").unwrap();
    assert_eq!(
        theme.skipped(),
        1,
        "the unreadable value is kept in the file"
    );
}

#[test]
fn writing_all_ends_the_typing_first() {
    let dir = tempfile::tempdir().unwrap();
    let (mut pair, file) = odd_window(dir.path());
    pair.window(|rt| {
        click(rt, &hex(ThemeKey::Accent));
        select_all(rt);
        testkit::type_text(rt, "#123456");
    });
    // As the main window's close and quit write.
    pair.main(|rt| {
        Appearance::write_all(&mut rt.state);
        let screen = rt.state.appearance.screen.as_ref().unwrap();
        assert!(screen.typing.is_none());
    });
    let theme = Theme::parse(&std::fs::read(&file).unwrap(), "odd").unwrap();
    assert_eq!(theme.get(ThemeKey::Accent), Some(colour("#123456")));
}
