//! The tests of the Appearance screen, in its window: alone on its own demo data, or beside the
//! main window over one set of data ([`Pair`]) where a test asserts what the main window draws.

use std::path::Path;
use std::sync::Arc;

use mr_agent::SessionCommand;
use mr_core::theme::keys::Key as ThemeKey;
use mr_core::theme::{Base, BuiltIn, Mode, Settings, Theme};
use mr_core::{Phase, Screen as AppScreen};
use rune::{Color, FileDialogKind, Key, Runtime, Shell, WheelEvent};

use super::{PAD, ROOT};
use crate::appearance::fonts::{self, Fonts};
use crate::appearance::{Appearance, Choice, Font, Host, SETTINGS_KEY};
use crate::appearance_window::{self, AppearanceWindow};
use crate::glue::{self, Picker, Ui};
use crate::testkit::{self, Pair};
use crate::{demo, theme};

/// Harbour's window colour, as the kept fixture sets it.
const HARBOUR_WINDOW: &str = "#0f1720";

/// A light theme.
const PAPER: &str =
    r##"{"name": "Paper", "base": "light", "colors": {"window.background": "#f6f1e7"}}"##;

/// The height of the Appearance window as it first opens.
const HEIGHT: f32 = appearance_window::SIZE.1;

fn harbour_window() -> Color {
    rune::color::hex(HARBOUR_WINDOW).unwrap()
}

/// Whether the screen is drawn in the window: its content, which the root holds while it is
/// open.
fn shown(rt: &Runtime<AppearanceWindow>) -> bool {
    testkit::drawn(rt, "mr-appearance-scroll")
}

/// The theme chosen in the screen's list, in either window's state.
pub(super) fn selected<S: Host + 'static>(rt: &Runtime<S>) -> Choice {
    let screen = rt.state.appearance().screen.as_ref();
    screen.expect("the screen is open").selected.clone()
}

/// The fill of the main window behind everything: the kit's shell.
fn window_fill(rt: &Runtime<Ui>) -> Color {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some("shell"))
        .expect("the shell")
        .fill
}

/// The main window's fill in its next frame.
fn main_fill(pair: &mut Pair) -> Color {
    pair.main(|rt| {
        rt.frame(1.0 / 60.0);
        window_fill(rt)
    })
}

fn ctrl_comma<S: 'static>(rt: &mut Runtime<S>) {
    testkit::press_with(rt, Key::Command(','), testkit::ctrl());
    testkit::step(rt);
}

fn escape<S: 'static>(rt: &mut Runtime<S>) {
    testkit::press(rt, Key::Escape);
    testkit::step(rt);
}

pub(super) fn click<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    testkit::click(rt, key);
    testkit::step(rt);
}

/// How many times the fake was told to stop a turn.
fn stops(rt: &Runtime<Ui>) -> usize {
    let sent = testkit::sent(rt);
    sent.iter().filter(|c| **c == SessionCommand::Stop).count()
}

/// The Appearance window tall enough for every row of colours to be on screen.
pub(super) const TALL: (f32, f32) = (440.0, 2400.0);

/// The main window's "Appearance": the screen opens and the Appearance window draws it.
pub(super) fn open(pair: &mut Pair) {
    pair.main(|rt| click(rt, "mr-appearance-open"));
    pair.window(testkit::step);
}

/// The window manager's close button on the Appearance window: its `on_close` runs.
pub(super) fn close(pair: &mut Pair) {
    pair.window(close_alone);
}

/// [`close`], for the window alone.
pub(super) fn close_alone(rt: &mut Runtime<AppearanceWindow>) {
    rt.update(appearance_window::closing);
    testkit::step(rt);
}

/// The screen opened again in the window alone, as the main window's "Appearance" opens it.
pub(super) fn reopen_alone(rt: &mut Runtime<AppearanceWindow>) {
    rt.update(|window, _| Appearance::open_screen(window, true));
    testkit::step(rt);
}

/// The way back, Ctrl+Shift+0, pressed in the Appearance window with the screen open: it gets
/// through whatever lies over the screen.
pub(super) fn way_back(rt: &mut Runtime<AppearanceWindow>) {
    testkit::press_with(rt, Key::Command('0'), testkit::ctrl_shift());
    testkit::step(rt);
}

/// Ctrl+Shift+0 pressed in the main window.
fn ctrl_shift_0(rt: &mut Runtime<Ui>) {
    testkit::press_with(rt, Key::Command('0'), testkit::ctrl_shift());
    testkit::step(rt);
}

/// The window draws the data as it now is, as a wake from the main window has it draw: at
/// once.
fn redrawn(rt: &mut Runtime<AppearanceWindow>) {
    rt.update_if(|_, tx| {
        tx.instant();
        true
    });
    testkit::step(rt);
}

/// Settings kept in `dir` that name `stem` for the dark side.
pub(super) fn dark_named(dir: &Path, stem: &str) {
    let settings = Settings {
        dark: Some(stem.into()),
        ..Settings::default()
    };
    testkit::prefs_in(dir)
        .set(SETTINGS_KEY, &settings.to_value())
        .unwrap();
}

#[test]
fn escape_and_ctrl_comma_close_the_window_and_the_main_window_keeps_its_escape() {
    let mut pair = testkit::pair("appearance");
    assert!(pair.window(|rt| shown(rt)));
    // Escape in the main window's input box is its own: it stops the turn, and leaves the
    // screen open.
    pair.main(|rt| {
        let key = testkit::focused(rt).unwrap();
        assert_eq!(rt.state.focused_session().unwrap().phase, Phase::Working);
        testkit::click(rt, &testkit::tile(key, "mr-input"));
        assert!(testkit::box_focused(rt, key));
        escape(rt);
        assert_eq!(stops(rt), 1);
        assert!(rt.state.appearance.screen.is_some(), "the screen stays");
    });
    // Escape in the window shuts the screen and closes the window.
    let woken = pair.window.state.main.asked().wakes;
    pair.window(|rt| {
        escape(rt);
        assert!(!shown(rt));
        assert!(rt.state.appearance.screen.is_none());
        assert_eq!(
            rt.shell_request.take(),
            Some(Shell::Close),
            "the window closes"
        );
    });
    assert!(
        pair.window.state.main.asked().wakes > woken,
        "the main window was woken"
    );
    open(&mut pair);
    assert!(pair.window(|rt| shown(rt)));
    assert_eq!(
        pair.window(|rt| selected(rt)),
        Choice::BuiltIn(BuiltIn::Slate)
    );
    // Ctrl+comma in the window closes it too.
    pair.window(|rt| {
        ctrl_comma(rt);
        assert!(!shown(rt));
        assert_eq!(rt.shell_request.take(), Some(Shell::Close));
    });
    pair.main(|rt| assert_eq!(stops(rt), 1, "no other interrupt"));
}

#[test]
fn the_root_fills_its_window_and_the_rows_its_width() {
    for size in [
        appearance_window::SIZE,
        appearance_window::MIN_SIZE,
        (640.0, 900.0),
    ] {
        let rt = testkit::appearance_window_sized("appearance", size);
        let root = testkit::rect(&rt, ROOT).expect("the root");
        assert_eq!(root, [0.0, 0.0, size.0, size.1], "fills {size:?}");
        let line = testkit::rect(&rt, "mr-appearance-mode-line").unwrap();
        assert!(
            (line[2] - (size.0 - 2.0 * PAD)).abs() < 0.5,
            "{line:?} in {size:?}"
        );
        // The controls take what the words leave.
        for key in ["mr-appearance-mode", "mr-font-text-trigger", "mr-text-size"] {
            let control = testkit::rect(&rt, key).unwrap_or_else(|| panic!("no {key}"));
            let end = control[0] + control[2];
            assert!(
                (end - (size.0 - PAD)).abs() < 0.5,
                "{key} ends at {end} in {size:?}"
            );
        }
    }
    // Shut, the window holds its root alone.
    let mut rt = testkit::appearance_window("appearance");
    close_alone(&mut rt);
    assert!(testkit::drawn(&rt, ROOT));
    assert!(!shown(&rt));
}

#[test]
fn the_mode_switches_the_window_at_once() {
    let mut pair = testkit::pair("appearance");
    assert_eq!(main_fill(&mut pair), theme::kit(true).c.bg_deep);
    pair.window(|rt| testkit::click(rt, "mr-appearance-mode/segment1"));
    assert_eq!(main_fill(&mut pair), theme::kit(false).c.bg_deep);
    pair.window(|rt| {
        assert_eq!(rt.state.appearance.settings.mode, Mode::Light);
        assert_eq!(selected(rt), Choice::BuiltIn(BuiltIn::Light));
        testkit::step(rt);
        testkit::click(rt, "mr-appearance-mode/segment2");
    });
    assert_eq!(main_fill(&mut pair), theme::kit(true).c.bg_deep);
    pair.window(|rt| assert_eq!(rt.state.appearance.settings.mode, Mode::Dark));
}

#[test]
fn choosing_a_theme_in_the_list_shows_it_without_using_it() {
    let mut pair = testkit::pair("appearance");
    pair.window(|rt| {
        let none = !testkit::has_text(rt, "Showing");
        assert!(none, "nothing while they are the same");
        click(rt, "mr-theme-row-harbour");
        assert_eq!(selected(rt), Choice::User("harbour".into()));
    });
    assert_eq!(main_fill(&mut pair), harbour_window());
    pair.window(|rt| {
        assert!(testkit::has_text(rt, "Showing Harbour. In use: Slate."));
        assert_eq!(rt.state.appearance.settings.dark, None);
    });
    close(&mut pair);
    assert_eq!(main_fill(&mut pair), theme::kit(true).c.bg_deep);
}

#[test]
fn use_this_theme_keeps_it_after_the_screen_shuts() {
    let mut pair = testkit::pair("appearance-theme");
    assert_eq!(main_fill(&mut pair), harbour_window());
    pair.window(|rt| {
        assert!(!texts_of(rt, "mr-theme-row-harbour").contains(&"In use".to_owned()));
        click(rt, "mr-theme-use");
        assert!(!testkit::drawn(rt, "mr-theme-use"), "it is in use now");
        assert!(texts_of(rt, "mr-theme-row-harbour").contains(&"In use".to_owned()));
        assert!(!testkit::has_text(rt, "Showing"));
    });
    close(&mut pair);
    assert_eq!(main_fill(&mut pair), harbour_window());
    pair.main(|rt| {
        let dark = rt.state.appearance.settings.dark.as_deref();
        assert_eq!(dark, Some("harbour"));
    });
}

/// The texts inside the row keyed `key`.
pub(super) fn texts_of<S: 'static>(rt: &Runtime<S>, key: &str) -> Vec<String> {
    let inside = format!("/{key}/");
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting && e.path.contains(&inside))
        .filter_map(|e| e.text)
        .collect()
}

#[test]
fn a_light_theme_chosen_while_dark_shows_the_window_light() {
    let mut pair = testkit::pair("appearance");
    pair.window(|rt| {
        click(rt, "mr-theme-row-light");
        click(rt, "mr-theme-clone");
        assert_eq!(selected(rt), Choice::User("light-copy".into()));
        assert!(!rt.state.appearance.look(true).dark);
    });
    assert_eq!(main_fill(&mut pair), theme::kit(false).c.bg_deep);
}

#[test]
fn clone_rename_and_delete_work_from_their_buttons() {
    let mut rt = testkit::appearance_window("appearance");
    assert!(
        !testkit::drawn(&rt, "mr-theme-rename"),
        "not for a built-in theme"
    );
    assert!(!testkit::drawn(&rt, "mr-theme-delete"));
    click(&mut rt, "mr-theme-clone");
    assert_eq!(selected(&rt), Choice::User("slate-copy".into()));
    assert_eq!(texts_of(&rt, "mr-theme-row-slate-copy")[0], "Slate copy");
    click(&mut rt, "mr-theme-rename");
    assert!(testkit::drawn(&rt, "mr-theme-name"));
    testkit::type_text(&mut rt, "Quay");
    testkit::press(&mut rt, Key::Enter);
    testkit::step(&mut rt);
    assert!(!testkit::drawn(&rt, "mr-theme-name"));
    assert_eq!(texts_of(&rt, "mr-theme-row-slate-copy")[0], "Quay");
    let quay = Choice::User("slate-copy".into());
    assert_eq!(rt.state.appearance.theme(&quay).unwrap().name(), "Quay");
    click(&mut rt, "mr-theme-delete");
    assert!(testkit::drawn(&rt, "mr-appearance-delete-dialog"));
    assert!(testkit::has_text(&rt, "Delete the theme “Quay”?"));
    assert!(testkit::has_text(
        &rt,
        "Its file is removed. This cannot be undone."
    ));
    click(&mut rt, "mr-appearance-delete-cancel");
    assert!(!testkit::drawn(&rt, "mr-appearance-delete-dialog"));
    assert!(rt.state.appearance.theme(&quay).is_some());
    // Return is Cancel.
    click(&mut rt, "mr-theme-delete");
    testkit::press(&mut rt, Key::Enter);
    testkit::step(&mut rt);
    assert!(rt.state.appearance.theme(&quay).is_some());
    click(&mut rt, "mr-theme-delete");
    click(&mut rt, "mr-appearance-delete-yes");
    assert!(!testkit::drawn(&rt, "mr-appearance-delete-dialog"));
    assert!(rt.state.appearance.theme(&quay).is_none());
    assert!(!testkit::drawn(&rt, "mr-theme-row-slate-copy"));
    assert_eq!(selected(&rt), Choice::BuiltIn(BuiltIn::Slate));
}

#[test]
fn import_and_export_go_through_the_file_dialogs() {
    let dir = tempfile::tempdir().unwrap();
    let shared = dir.path().join("shared.json");
    std::fs::write(&shared, demo::HARBOUR).unwrap();
    let mut rt = testkit::appearance_window("appearance");
    click(&mut rt, "mr-theme-import");
    let (kind, options) = rt.file_dialog().expect("the file dialog is open");
    assert_eq!(kind, FileDialogKind::Open);
    assert_eq!(options.title, "Import a theme");
    let filters = &options.filters;
    assert!(
        filters.iter().any(|(_, ext)| ext == &["json".to_owned()]),
        "{filters:?}"
    );
    rt.resolve_file_dialog(Some(shared)).unwrap();
    testkit::step(&mut rt);
    assert_eq!(selected(&rt), Choice::User("harbour-2".into()));
    // Two themes of one name: the file's name tells them apart.
    let texts = texts_of(&rt, "mr-theme-row-harbour-2");
    assert_eq!(texts[0], "Harbour");
    assert!(
        texts.iter().any(|t| t.contains("harbour-2.json")),
        "{texts:?}"
    );
    let list = dir.path().join("list.json");
    std::fs::write(&list, "[1]").unwrap();
    click(&mut rt, "mr-theme-import");
    rt.resolve_file_dialog(Some(list)).unwrap();
    testkit::step(&mut rt);
    let refused = "That file is not a theme: it is not a JSON object.";
    assert!(testkit::has_text(&rt, refused));
    assert_eq!(selected(&rt), Choice::User("harbour-2".into()));
    // The next action takes the line away.
    click(&mut rt, "mr-theme-row-harbour");
    assert!(!testkit::has_text(&rt, refused));
    click(&mut rt, "mr-theme-export");
    let (kind, options) = rt.file_dialog().expect("the file dialog is open");
    assert_eq!(kind, FileDialogKind::Save);
    assert_eq!(options.title, "Export theme");
    assert_eq!(options.file_name.as_deref(), Some("harbour.json"));
    let out = dir.path().join("out.json");
    rt.resolve_file_dialog(Some(out.clone())).unwrap();
    testkit::step(&mut rt);
    let written = Theme::parse(&std::fs::read(&out).unwrap(), "out").unwrap();
    let harbour = Theme::parse(demo::HARBOUR, "harbour").unwrap();
    assert_eq!(written, harbour);
    // A built-in theme is exported under its own name.
    click(&mut rt, "mr-theme-row-dark");
    click(&mut rt, "mr-theme-export");
    let (_, options) = rt.file_dialog().expect("the file dialog is open");
    assert_eq!(options.file_name.as_deref(), Some("dark.json"));
    rt.resolve_file_dialog(None).unwrap();
    testkit::step(&mut rt);
}

#[test]
fn a_file_put_in_the_folder_by_hand_shows_up_when_the_screen_opens() {
    let dir = tempfile::tempdir().unwrap();
    let mut pair = testkit::pair_in(dir.path(), false, appearance_window::SIZE);
    testkit::put(dir.path(), "paper.json", PAPER);
    open(&mut pair);
    let paper = pair.window(|rt| texts_of(rt, "mr-theme-row-paper"));
    assert_eq!(paper[0], "Paper");
}

#[test]
fn the_way_back_works_with_the_screen_open() {
    // Review Focus 4
    let dir = tempfile::tempdir().unwrap();
    let unreadable = r##"{"name": "Unreadable", "base": "dark",
        "colors": {"foreground": "#202020", "tile.background": "#202020"}}"##;
    testkit::put(dir.path(), "unreadable.json", unreadable);
    dark_named(dir.path(), "unreadable");
    let file = dir.path().join("mindrune/themes/unreadable.json");
    let before = std::fs::read(&file).unwrap();
    let mut pair = testkit::pair_in(dir.path(), false, appearance_window::SIZE);
    open(&mut pair);
    let worn = |rt: &Runtime<Ui>| rt.state.appearance.look(true);
    pair.main(|rt| {
        assert_eq!(selected(rt), Choice::User("unreadable".into()));
        assert!(!std::ptr::eq(&*worn(rt), theme::kit(true)));
    });
    // With a name being typed for it, which is dropped.
    pair.window(|rt| {
        click(rt, "mr-theme-rename");
        testkit::type_text(rt, "Quay");
    });
    pair.main(|rt| {
        ctrl_shift_0(rt);
        assert!(std::ptr::eq(&*worn(rt), theme::kit(true)));
        assert_eq!(selected(rt), Choice::BuiltIn(BuiltIn::Slate));
        assert_eq!(rt.state.appearance.settings.dark, None);
    });
    pair.window(|rt| {
        redrawn(rt);
        assert!(!testkit::drawn(rt, "mr-theme-name"));
    });
    close(&mut pair);
    pair.main(|rt| {
        let unreadable = Choice::User("unreadable".into());
        let theme = rt.state.appearance.theme(&unreadable).unwrap();
        assert_eq!(theme.name(), "Unreadable");
    });
    assert_eq!(
        std::fs::read(&file).unwrap(),
        before,
        "the file is untouched"
    );
}

/// A dark theme whose text cannot be seen on its tiles.
const UNREADABLE: &str = r##"{"name": "Unreadable", "base": "dark",
    "colors": {"foreground": "#202020", "tile.background": "#202020"}}"##;

#[test]
fn a_second_launch_with_default_theme_brings_an_open_screen_back() {
    for typing in ["a colour", "a name"] {
        let dir = tempfile::tempdir().unwrap();
        testkit::put(dir.path(), "unreadable.json", UNREADABLE);
        dark_named(dir.path(), "unreadable");
        let file = dir.path().join("mindrune/themes/unreadable.json");
        let bytes = std::fs::read(&file).unwrap();
        let mut pair = testkit::pair_in(dir.path(), false, TALL);
        open(&mut pair);
        let unreadable = Choice::User("unreadable".into());
        let (settings, theme) = pair.window(|rt| {
            assert_eq!(selected(rt), unreadable);
            let appearance = &rt.state.appearance;
            (
                appearance.settings.clone(),
                appearance.theme(&unreadable).cloned(),
            )
        });
        pair.window(|rt| {
            if typing == "a colour" {
                click(rt, &format!("mr-color-{}-hex", ThemeKey::Border.id()));
                testkit::press_with(rt, Key::Command('a'), testkit::ctrl());
                testkit::type_text(rt, "#fafafa");
                let typed = rt.state.appearance.theme(&unreadable).cloned();
                assert_ne!(typed, theme, "the colour typed shows");
            } else {
                click(rt, "mr-theme-rename");
                testkit::type_text(rt, "Quay");
            }
        });
        pair.main(|rt| {
            rt.update(|ui, tx| glue::launched_again(ui, tx, None, true));
            rt.frame(1.0 / 60.0);
            assert!(
                std::ptr::eq(&*rt.state.appearance.look(true), theme::kit(true)),
                "the built-in look in the next frame ({typing})"
            );
            assert_eq!(window_fill(rt), theme::kit(true).c.bg_deep, "{typing}");
        });
        pair.window(|rt| {
            redrawn(rt);
            assert!(shown(rt), "the screen stays open ({typing})");
            assert_eq!(selected(rt), Choice::BuiltIn(BuiltIn::Slate), "{typing}");
            let screen = rt.state.appearance.screen.as_ref().unwrap();
            let ended = screen.typing.is_none() && screen.renaming.is_none();
            assert!(ended, "{typing}");
            assert_eq!(rt.state.appearance.theme(&unreadable).cloned(), theme);
            still(rt, "the second launch's ask");
            assert_eq!(rt.state.appearance.settings, settings, "{typing}");
        });
        let kept = testkit::prefs_in(dir.path()).get::<serde_json::Value>(SETTINGS_KEY);
        assert_eq!(kept.map(|kept| Settings::from_value(&kept)), Some(settings));
        close(&mut pair);
        assert_eq!(std::fs::read(&file).unwrap(), bytes, "the file ({typing})");
    }
}

#[test]
fn the_shortcut_with_the_screen_open_acts_on_the_theme_chosen() {
    let dir = tempfile::tempdir().unwrap();
    let harbour = std::str::from_utf8(demo::HARBOUR).unwrap();
    testkit::put(dir.path(), "harbour.json", harbour);
    testkit::put(dir.path(), "paper.json", PAPER);
    let settings = Settings {
        dark: Some("harbour".into()),
        light: Some("paper".into()),
        ..Settings::default()
    };
    testkit::prefs_in(dir.path())
        .set(SETTINGS_KEY, &settings.to_value())
        .unwrap();
    // The test's system is dark: the good dark theme is the one worn.
    let mut pair = testkit::pair_in(dir.path(), false, appearance_window::SIZE);
    open(&mut pair);
    pair.window(|rt| {
        assert_eq!(selected(rt), Choice::User("harbour".into()));
        click(rt, "mr-theme-row-paper");
    });
    pair.main(ctrl_shift_0);
    pair.window(|rt| {
        redrawn(rt);
        still(rt, "Ctrl+Shift+0 on the theme chosen");
    });
    pair.main(|rt| {
        let now = &rt.state.appearance.settings;
        assert_eq!(now.dark.as_deref(), Some("harbour"), "the other side");
        assert_eq!(now.light, None);
        assert_eq!(selected(rt), Choice::BuiltIn(BuiltIn::Light));
        let look = rt.state.appearance.look(true);
        assert!(std::ptr::eq(&*look, theme::kit(false)));
        assert_eq!(window_fill(rt), theme::kit(false).c.bg_deep);
    });
    let kept = testkit::prefs_in(dir.path()).get::<serde_json::Value>(SETTINGS_KEY);
    let kept = Settings::from_value(&kept.unwrap());
    assert_eq!((kept.dark.as_deref(), kept.light), (Some("harbour"), None));
    // A theme that is not in use: no setting changes.
    pair.window(|rt| click(rt, "mr-theme-row-paper"));
    pair.main(|rt| {
        let before = rt.state.appearance.settings.clone();
        ctrl_shift_0(rt);
        assert_eq!(rt.state.appearance.settings, before);
        assert_eq!(selected(rt), Choice::BuiltIn(BuiltIn::Light));
    });
}

#[test]
fn a_change_of_choice_ends_all_that_was_tied_to_the_old_one() {
    let dir = tempfile::tempdir().unwrap();
    let shared = dir.path().join("shared.json");
    std::fs::write(&shared, demo::HARBOUR).unwrap();
    let mut rt = testkit::appearance_window("appearance-theme");
    let harbour = Choice::User("harbour".into());
    // A rename begun while the import's dialog is open.
    click(&mut rt, "mr-theme-import");
    assert!(rt.file_dialog().is_some());
    click(&mut rt, "mr-theme-rename");
    testkit::type_text(&mut rt, "Quay");
    rt.resolve_file_dialog(Some(shared)).unwrap();
    testkit::step(&mut rt);
    assert_eq!(selected(&rt), Choice::User("harbour-2".into()));
    let screen = rt.state.appearance.screen.as_ref().unwrap();
    assert!(screen.renaming.is_none(), "no name field is live");
    assert!(!testkit::drawn(&rt, "mr-theme-name"));
    click(&mut rt, "mr-theme-row-harbour");
    let name = |rt: &Runtime<AppearanceWindow>, choice: &Choice| {
        let theme = rt.state.appearance.theme(choice).unwrap();
        theme.name().to_owned()
    };
    assert_eq!(name(&rt, &harbour), "Harbour");
    assert_eq!(name(&rt, &Choice::User("harbour-2".into())), "Harbour");
    // The question about deleting, and the way back.
    click(&mut rt, "mr-theme-delete");
    assert!(testkit::drawn(&rt, "mr-appearance-delete-dialog"));
    way_back(&mut rt);
    assert!(!testkit::drawn(&rt, "mr-appearance-delete-dialog"));
    assert!(!testkit::has_text(&rt, "Delete the theme"));
    let screen = |rt: &Runtime<AppearanceWindow>| rt.state.appearance.screen.clone().unwrap();
    assert!(!screen(&rt).delete_ask);
    let kept = rt.state.appearance.theme(&harbour);
    assert!(kept.is_some(), "nothing deleted");
    // An open list of a theme picker shuts with it too.
    click(&mut rt, "mr-theme-row-harbour");
    click(&mut rt, "mr-appearance-dark-trigger");
    assert!(screen(&rt).side_list.is_some());
    way_back(&mut rt);
    assert!(screen(&rt).side_list.is_none());
}

#[test]
fn escape_ends_the_innermost_thing_first() {
    let mut pair = testkit::pair("appearance-theme");
    let harbour = Choice::User("harbour".into());
    let name = |rt: &Runtime<AppearanceWindow>| {
        let theme = rt.state.appearance.theme(&harbour).unwrap();
        theme.name().to_owned()
    };
    pair.window(|rt| {
        // A name being typed is dropped, with the field focused and without.
        click(rt, "mr-theme-rename");
        testkit::type_text(rt, "Quay");
        escape(rt);
        assert!(!testkit::drawn(rt, "mr-theme-name"));
        assert_eq!(name(rt), "Harbour");
        assert!(shown(rt));
        click(rt, "mr-theme-rename");
        testkit::type_text(rt, "Quay");
        rt.update(|_, tx| tx.blur());
        testkit::step(rt);
        assert!(testkit::drawn(rt, "mr-theme-name"));
        escape(rt);
        assert!(!testkit::drawn(rt, "mr-theme-name"));
        assert_eq!(name(rt), "Harbour");
        assert!(shown(rt));
        // The question about deleting is put away, nothing deleted.
        click(rt, "mr-theme-delete");
        assert!(testkit::drawn(rt, "mr-appearance-delete-dialog"));
        escape(rt);
        assert!(!testkit::drawn(rt, "mr-appearance-delete-dialog"));
        assert!(rt.state.appearance.theme(&harbour).is_some());
        assert!(shown(rt));
        // Then the window closes.
        escape(rt);
        assert!(!shown(rt));
        assert_eq!(rt.shell_request.take(), Some(Shell::Close));
    });
    // The turn in the main window still runs.
    pair.main(|rt| {
        assert_eq!(stops(rt), 0);
        assert_eq!(rt.state.focused_session().unwrap().phase, Phase::Working);
    });
}

#[test]
fn the_question_about_deleting_holds_the_window_s_keys() {
    let mut pair = testkit::pair("appearance-theme");
    pair.window(|rt| {
        click(rt, "mr-theme-delete");
        ctrl_comma(rt);
        assert!(shown(rt), "Ctrl+comma waits");
        assert_eq!(rt.shell_request, None);
    });
    // The main window's keys are its own: the question is in another window.
    pair.main(|rt| {
        assert!(rt.state.sidebar.is_open());
        testkit::press_with(rt, Key::Command('b'), testkit::ctrl_shift());
        assert!(!rt.state.sidebar.is_open(), "the sidebar's key works");
    });
    assert!(pair.window(|rt| shown(rt)));
}

#[test]
fn problems_show_under_the_buttons_until_the_next_action() {
    let mut rt = testkit::appearance_window("appearance");
    rt.state.appearance.problem = Some("The theme could not be saved: no room".into());
    rt.state.appearance.left_out = 3;
    rt.invalidate();
    testkit::step(&mut rt);
    assert!(testkit::has_text(
        &rt,
        "The theme could not be saved: no room"
    ));
    let left_out = "3 more files in the themes folder were not read.";
    assert!(testkit::has_text(&rt, left_out));
    click(&mut rt, "mr-theme-row-harbour");
    assert!(!testkit::has_text(&rt, "The theme could not be saved"));
    assert!(testkit::has_text(&rt, left_out), "that line stays");
}

#[test]
fn the_files_left_out_are_counted_in_words() {
    let mut rt = testkit::appearance_window("appearance");
    for (n, said) in [
        (1, "1 more file in the themes folder was not read."),
        (3, "3 more files in the themes folder were not read."),
    ] {
        rt.state.appearance.left_out = n;
        rt.invalidate();
        testkit::step(&mut rt);
        assert!(testkit::has_text(&rt, said), "{n}");
    }
}

#[test]
fn opening_the_screen_clears_what_the_last_action_said() {
    let dir = tempfile::tempdir().unwrap();
    testkit::put(dir.path(), "harbour.json", r#"{"name": "Harbour"}"#);
    let list = dir.path().join("list.json");
    std::fs::write(&list, "[1]").unwrap();
    let mut pair = testkit::pair_in(dir.path(), false, appearance_window::SIZE);
    open(&mut pair);
    let refused = "That file is not a theme: it is not a JSON object.";
    pair.window(|rt| {
        click(rt, "mr-theme-import");
        rt.resolve_file_dialog(Some(list)).unwrap();
        testkit::step(rt);
        assert!(testkit::has_text(rt, refused));
    });
    close(&mut pair);
    open(&mut pair);
    pair.window(|rt| {
        assert!(!testkit::has_text(rt, refused), "last time's sentence");
        assert_eq!(rt.state.appearance.problem, None);
        // A write that failed and still waits is still said.
        let red = mr_core::theme::color::Rgba::parse("#ff0000");
        Appearance::set_color(&mut rt.state, "harbour", ThemeKey::WindowBackground, red);
    });
    let themes = dir.path().join("mindrune/themes");
    std::fs::remove_dir_all(&themes).unwrap();
    std::fs::write(&themes, "not a folder").unwrap();
    close(&mut pair);
    open(&mut pair);
    let said = pair.window(|rt| testkit::has_text(rt, "The theme could not be saved: "));
    assert!(said);
}

#[test]
fn leaving_the_main_screen_shuts_the_screen_and_writes_what_waits() {
    let dir = tempfile::tempdir().unwrap();
    testkit::put(dir.path(), "harbour.json", r#"{"name": "Harbour"}"#);
    let mut pair = testkit::pair_in(dir.path(), false, appearance_window::SIZE);
    let key = pair.main(|rt| testkit::add_session(rt, "/home/alex/a"));
    open(&mut pair);
    let red = mr_core::theme::color::Rgba::parse("#ff0000");
    pair.window(|rt| {
        click(rt, "mr-theme-row-harbour");
        click(rt, "mr-theme-delete");
        Appearance::set_color(&mut rt.state, "harbour", ThemeKey::WindowBackground, red);
    });
    let hides = pair.main.state.appearance_window.asked().hides;
    pair.main(|rt| {
        let entry = rt.state.app.sessions.get(key).unwrap();
        let open = entry.open.expect("its program runs");
        rt.update(|ui, _| {
            let effects = ui.app.open_failed(open, mr_agent::AgentError::NotInstalled);
            glue::run(ui, effects);
        });
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.app.screen, AppScreen::NotInstalled);
        assert!(rt.state.appearance.screen.is_none(), "shut");
        assert!(
            std::ptr::eq(&*rt.state.appearance.look(true), theme::kit(true)),
            "the theme in use is worn"
        );
    });
    let asked = pair.main.state.appearance_window.asked().hides;
    assert_eq!(asked, hides + 1, "the window hides");
    let file = dir.path().join("mindrune/themes/harbour.json");
    let written = Theme::parse(&std::fs::read(&file).unwrap(), "harbour").unwrap();
    assert_eq!(written.get(ThemeKey::WindowBackground), red, "written");
}

#[test]
fn a_theme_whose_write_failed_is_kept_when_the_screen_opens_again() {
    let dir = tempfile::tempdir().unwrap();
    testkit::put(dir.path(), "harbour.json", r#"{"name": "Harbour"}"#);
    let mut pair = testkit::pair_in(dir.path(), false, appearance_window::SIZE);
    open(&mut pair);
    let red = mr_core::theme::color::Rgba::parse("#ff0000");
    pair.window(|rt| {
        Appearance::set_color(&mut rt.state, "harbour", ThemeKey::WindowBackground, red);
    });
    // The themes folder cannot be written, nor read.
    let themes = dir.path().join("mindrune/themes");
    std::fs::remove_dir_all(&themes).unwrap();
    std::fs::write(&themes, "not a folder").unwrap();
    close(&mut pair);
    pair.main(|rt| {
        let problem = rt.state.appearance.problem.clone().unwrap_or_default();
        assert!(
            problem.starts_with("The theme could not be saved: "),
            "{problem}"
        );
    });
    open(&mut pair);
    pair.window(|rt| {
        let harbour = Choice::User("harbour".into());
        let kept = rt.state.appearance.theme(&harbour).expect("still there");
        assert_eq!(kept.get(ThemeKey::WindowBackground), red, "with its change");
    });
    // Once the folder is back, the change is written as the screen shuts, and a file put
    // there meanwhile shows up beside it.
    std::fs::remove_file(&themes).unwrap();
    testkit::put(dir.path(), "paper.json", PAPER);
    close(&mut pair);
    pair.main(|rt| assert_eq!(rt.state.appearance.problem, None));
    open(&mut pair);
    let on_disk = std::fs::read(themes.join("harbour.json")).unwrap();
    let on_disk = Theme::parse(&on_disk, "harbour").unwrap();
    assert_eq!(on_disk.get(ThemeKey::WindowBackground), red);
    pair.window(|rt| {
        let stems: Vec<&str> = rt
            .state
            .appearance
            .themes
            .iter()
            .map(|s| &*s.stem)
            .collect();
        assert_eq!(stems, ["harbour", "paper"]);
    });
}

#[test]
fn a_theme_whose_base_cannot_be_read_stays_on_its_side_when_its_window_changes() {
    let dir = tempfile::tempdir().unwrap();
    let harbour =
        r##"{"name": "Harbour", "base": "Dark", "colors": {"window.background": "#0b2a3c"}}"##;
    testkit::put(dir.path(), "harbour.json", harbour);
    dark_named(dir.path(), "harbour");
    let mut pair = testkit::pair_in(dir.path(), false, appearance_window::SIZE);
    let choice = Choice::User("harbour".into());
    pair.main(|rt| assert_eq!(rt.state.appearance.in_use(true), choice));
    open(&mut pair);
    let white = mr_core::theme::color::Rgba::parse("#ffffff");
    pair.window(|rt| {
        Appearance::set_color(&mut rt.state, "harbour", ThemeKey::WindowBackground, white);
    });
    close(&mut pair);
    let file = dir.path().join("mindrune/themes/harbour.json");
    let written = Theme::parse(&std::fs::read(&file).unwrap(), "harbour").unwrap();
    assert_eq!(written.get(ThemeKey::WindowBackground), white, "written");
    open(&mut pair);
    pair.window(|rt| {
        assert_eq!(rt.state.appearance.base_of(&choice), Base::Dark);
        assert_eq!(
            rt.state.appearance.in_use(true),
            choice,
            "still worn when dark"
        );
    });
}

#[test]
fn the_launch_option_ends_with_a_choice_and_the_list_still_shows_a_theme() {
    let dir = tempfile::tempdir().unwrap();
    let harbour = std::str::from_utf8(demo::HARBOUR).unwrap();
    testkit::put(dir.path(), "harbour.json", harbour);
    dark_named(dir.path(), "harbour");
    let mut pair = testkit::pair_in(dir.path(), true, appearance_window::SIZE);
    assert_eq!(
        main_fill(&mut pair),
        theme::kit(true).c.bg_deep,
        "the built-in one"
    );
    open(&mut pair);
    let worn = pair.window(|rt| selected(rt));
    assert_eq!(
        worn,
        Choice::BuiltIn(BuiltIn::Slate),
        "what the window wears"
    );
    assert_eq!(main_fill(&mut pair), theme::kit(true).c.bg_deep);
    pair.window(|rt| click(rt, "mr-theme-row-harbour"));
    assert_eq!(
        main_fill(&mut pair),
        harbour_window(),
        "shown in that state too"
    );
    close(&mut pair);
    assert_eq!(
        main_fill(&mut pair),
        theme::kit(true).c.bg_deep,
        "the option holds"
    );
    // A choice in "When dark" ends it.
    open(&mut pair);
    pair.window(|rt| {
        click(rt, "mr-appearance-dark-trigger");
        testkit::click_text(rt, "Harbour");
        testkit::step(rt);
    });
    close(&mut pair);
    assert_eq!(main_fill(&mut pair), harbour_window());
    // "Use this theme" ends it as well.
    let mut pair = testkit::pair_in(dir.path(), true, appearance_window::SIZE);
    open(&mut pair);
    pair.window(|rt| {
        click(rt, "mr-theme-row-dark");
        click(rt, "mr-theme-use");
        rt.state.appearance.wear_built_in();
        click(rt, "mr-theme-row-harbour");
        click(rt, "mr-theme-use");
    });
    close(&mut pair);
    assert_eq!(main_fill(&mut pair), harbour_window());
    pair.main(|rt| {
        let dark = rt.state.appearance.settings.dark.as_deref();
        assert_eq!(dark, Some("harbour"));
    });
}

#[test]
fn a_theme_named_like_a_button_has_its_own_row() {
    let mut rt = testkit::appearance_window("appearance");
    let theme = Theme::new("Clone", Base::Dark);
    let stored = crate::appearance::Stored {
        stem: "clone".into(),
        theme,
    };
    rt.state.appearance.themes.insert(0, stored);
    rt.invalidate();
    rt.settle_all();
    testkit::step(&mut rt);
    let keyed = |rt: &Runtime<AppearanceWindow>, key: &str| {
        let found = rt.elements().into_iter();
        found
            .filter(|e| !e.exiting && e.key.as_deref() == Some(key))
            .count()
    };
    assert_eq!(keyed(&rt, "mr-theme-row-clone"), 1, "the row");
    assert_eq!(keyed(&rt, "mr-theme-clone"), 1, "the button");
    click(&mut rt, "mr-theme-row-clone");
    assert_eq!(selected(&rt), Choice::User("clone".into()));
    assert_eq!(rt.state.appearance.themes.len(), 2, "no clone made");
    click(&mut rt, "mr-theme-clone");
    assert_eq!(selected(&rt), Choice::User("clone-copy".into()));
    assert_eq!(rt.state.appearance.themes.len(), 3);
}

#[test]
fn the_pickers_offer_the_themes_of_their_side() {
    let mut rt = testkit::appearance_window("appearance");
    click(&mut rt, "mr-appearance-light-trigger");
    assert!(testkit::has_text(&rt, "Light"));
    let offered: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.path.contains("mr-appearance-light-content/"))
        .filter_map(|e| e.text)
        .collect();
    assert_eq!(offered, ["Light"], "Harbour is dark");
    escape(&mut rt);
    assert!(shown(&rt), "Escape shut the list only");
    click(&mut rt, "mr-appearance-dark-trigger");
    testkit::click_text(&mut rt, "Harbour");
    testkit::step(&mut rt);
    assert_eq!(
        rt.state.appearance.settings.dark.as_deref(),
        Some("harbour")
    );
    assert!(texts_of(&rt, "mr-theme-row-harbour").contains(&"In use".to_owned()));
}

#[test]
fn the_theme_list_starts_with_slate_dark_and_light() {
    let rt = testkit::appearance_window("appearance");
    let rows: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| e.key)
        .filter(|key| key.starts_with("mr-theme-row-"))
        .collect();
    assert_eq!(
        rows[..3],
        [
            "mr-theme-row-slate",
            "mr-theme-row-dark",
            "mr-theme-row-light"
        ]
    );
    for (row, name) in rows.iter().zip(["Slate", "Dark", "Light"]) {
        let texts = texts_of(&rt, row);
        assert_eq!(texts[0], name, "{row}");
        assert!(texts.contains(&"Built in".to_owned()), "{row}: {texts:?}");
    }
    assert_eq!(rows[3..], ["mr-theme-row-harbour"], "then the user's");
}

#[test]
fn when_dark_offers_slate_then_dark() {
    let mut rt = testkit::appearance_window("appearance");
    click(&mut rt, "mr-appearance-dark-trigger");
    let offered: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.path.contains("mr-appearance-dark-content/"))
        .filter_map(|e| e.text)
        .collect();
    assert_eq!(offered, ["Slate", "Dark", "Harbour"]);
    // Plain Dark chosen there is kept as such, and Slate again as nothing.
    testkit::click_text(&mut rt, "Dark");
    testkit::step(&mut rt);
    let dark = rt.state.appearance.settings.dark.clone();
    assert_eq!(dark.as_deref(), Some("dark"));
    assert!(texts_of(&rt, "mr-theme-row-dark").contains(&"In use".to_owned()));
    click(&mut rt, "mr-appearance-dark-trigger");
    testkit::click_text(&mut rt, "Slate");
    testkit::step(&mut rt);
    assert_eq!(rt.state.appearance.settings.dark, None);
    assert!(texts_of(&rt, "mr-theme-row-slate").contains(&"In use".to_owned()));
}

#[test]
fn the_built_in_slate_has_no_rename_or_delete() {
    let mut rt = testkit::appearance_window("appearance");
    click(&mut rt, "mr-theme-row-slate");
    assert_eq!(selected(&rt), Choice::BuiltIn(BuiltIn::Slate));
    assert!(!testkit::drawn(&rt, "mr-theme-rename"));
    assert!(!testkit::drawn(&rt, "mr-theme-delete"));
    assert!(testkit::drawn(&rt, "mr-theme-clone"));
    assert!(testkit::drawn(&rt, "mr-theme-export"));
}

#[test]
fn deleting_the_shown_dark_theme_chooses_slate() {
    // Review Focus 5
    let mut rt = testkit::appearance_window("appearance");
    click(&mut rt, "mr-theme-row-harbour");
    click(&mut rt, "mr-theme-delete");
    click(&mut rt, "mr-appearance-delete-yes");
    let harbour = Choice::User("harbour".into());
    assert!(rt.state.appearance.theme(&harbour).is_none(), "deleted");
    let screen = rt.state.appearance.screen.as_ref().unwrap();
    assert_eq!(screen.selected, Choice::BuiltIn(BuiltIn::Slate));
}

#[test]
fn a_built_in_theme_is_exported_under_its_id() {
    let mut rt = testkit::appearance_window("appearance");
    for id in ["slate", "dark", "light"] {
        click(&mut rt, &format!("mr-theme-row-{id}"));
        click(&mut rt, "mr-theme-export");
        let (_, options) = rt.file_dialog().expect("the save dialog");
        assert_eq!(options.file_name, Some(format!("{id}.json")));
        rt.resolve_file_dialog(None).unwrap();
        testkit::step(&mut rt);
    }
}

/// What the screen, its lists, the font lists, its question and its colour picker show, element
/// by element: where each is, how opaque, its fill, and whether it is on its way out.
fn poses<S: 'static>(rt: &Runtime<S>) -> Vec<(String, [f32; 4], f32, Color, bool)> {
    rt.elements()
        .into_iter()
        .filter(|e| {
            let mut segments = e.path.split('/');
            segments.any(|s| {
                (s.starts_with("mr-appearance") && s != "mr-appearance-open")
                    || s.starts_with("mr-picker")
                    || s.starts_with("mr-font")
            })
        })
        .map(|e| (e.path, e.rect, e.opacity, e.fill, e.exiting))
        .collect()
}

/// Asserts that nothing of the screen moves after `what`: in the frame after it, every element
/// is where it is once every motion has landed.
pub(super) fn still<S: 'static>(rt: &mut Runtime<S>, what: &str) {
    still_but(rt, what, None);
}

/// [`still`], but for the elements whose path holds `but`.
fn still_but<S: 'static>(rt: &mut Runtime<S>, what: &str, but: Option<&str>) {
    let poses = |rt: &Runtime<S>| {
        let mut all = poses(rt);
        all.retain(|(path, ..)| but.is_none_or(|but| !path.contains(but)));
        all
    };
    let now = poses(rt);
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
    let then = poses(rt);
    let moved: Vec<_> = now.iter().filter(|pose| !then.contains(pose)).collect();
    let came: Vec<_> = then.iter().filter(|pose| !now.contains(pose)).collect();
    assert!(
        moved.is_empty() && came.is_empty(),
        "{what} moved something: {moved:#?}\nto {came:#?}"
    );
}

#[test]
fn nothing_on_the_screen_springs_or_fades() {
    let dir = tempfile::tempdir().unwrap();
    let list = dir.path().join("list.json");
    std::fs::write(&list, "[1]").unwrap();
    let mut rt = testkit::appearance_window("appearance");
    testkit::click(&mut rt, "mr-theme-row-harbour");
    still(&mut rt, "a click on a row");
    testkit::click(&mut rt, "mr-theme-use");
    still(&mut rt, "Use this theme");
    testkit::click(&mut rt, "mr-theme-clone");
    still(&mut rt, "Clone");
    testkit::click(&mut rt, "mr-theme-rename");
    still(&mut rt, "Rename");
    testkit::type_text(&mut rt, "Anchor");
    testkit::press(&mut rt, Key::Enter);
    still(&mut rt, "Return in the name, which moves the row up");
    assert_eq!(texts_of(&rt, "mr-theme-row-harbour-copy")[0], "Anchor");
    testkit::click(&mut rt, "mr-theme-rename");
    testkit::type_text(&mut rt, "Quay");
    testkit::press(&mut rt, Key::Escape);
    still(&mut rt, "Escape in the name");
    for segment in ["segment1", "segment2", "segment0"] {
        testkit::click(&mut rt, &format!("mr-appearance-mode/{segment}"));
        still(&mut rt, segment);
    }
    testkit::click(&mut rt, "mr-appearance-dark-trigger");
    still(&mut rt, "opening a picker");
    testkit::press(&mut rt, Key::Escape);
    still(&mut rt, "Escape in a picker");
    testkit::click(&mut rt, "mr-appearance-dark-trigger");
    testkit::click_text(&mut rt, "Harbour");
    still(&mut rt, "a choice in a picker");
    testkit::click(&mut rt, "mr-appearance-light-trigger");
    testkit::click(&mut rt, "mr-appearance-light-trigger");
    still(&mut rt, "shutting a picker from its field");
    testkit::click(&mut rt, "mr-theme-delete");
    still(&mut rt, "Delete");
    testkit::press(&mut rt, Key::Escape);
    still(&mut rt, "Escape in the question");
    testkit::click(&mut rt, "mr-theme-delete");
    testkit::click(&mut rt, "mr-appearance-delete-cancel");
    still(&mut rt, "Cancel");
    testkit::click(&mut rt, "mr-theme-delete");
    testkit::click(&mut rt, "mr-appearance-delete-dialog/header/close");
    still(&mut rt, "the question's close button");
    testkit::click(&mut rt, "mr-theme-delete");
    testkit::click(&mut rt, "mr-appearance-delete-yes");
    still(&mut rt, "Delete in the question");
    testkit::click(&mut rt, "mr-theme-import");
    rt.resolve_file_dialog(Some(list)).unwrap();
    rt.frame(1.0 / 60.0);
    assert!(testkit::drawn(&rt, "mr-appearance-problem"));
    still(&mut rt, "the problem line coming");
    testkit::click(&mut rt, "mr-theme-row-dark");
    assert!(!testkit::drawn(&rt, "mr-appearance-problem"));
    still(&mut rt, "the problem line going");
}

#[test]
fn the_way_back_moves_nothing_on_the_screen() {
    let mut rt = testkit::appearance_window("appearance-theme");
    way_back(&mut rt);
    still(&mut rt, "Ctrl+Shift+0");
}

#[test]
fn escape_in_the_main_window_shuts_its_folder_menu_and_leaves_the_screen() {
    let dir = tempfile::tempdir().unwrap();
    let notes = dir.path().join("notes");
    std::fs::create_dir(&notes).unwrap();
    let mut pair = testkit::pair("appearance");
    pair.main(|rt| {
        rt.state.app.recent_folders = vec![notes];
        testkit::press_with(rt, Key::Command('n'), testkit::ctrl());
        testkit::step(rt);
        assert_eq!(rt.state.folder_menu, Some(None), "the folder menu");
        escape(rt);
        assert_eq!(rt.state.folder_menu, None, "the menu");
        assert!(rt.state.appearance.screen.is_some(), "the screen stays");
        // Also when the window's keys hear it first: with Ctrl held the menu's own Escape does
        // not take it.
        testkit::press_with(rt, Key::Command('n'), testkit::ctrl());
        testkit::step(rt);
        assert_eq!(rt.state.folder_menu, Some(None), "open again");
        testkit::press_with(rt, Key::Escape, testkit::ctrl());
        testkit::step(rt);
        assert_eq!(rt.state.folder_menu, None, "the menu, with Ctrl");
        assert!(
            rt.state.appearance.screen.is_some(),
            "the screen stays, with Ctrl"
        );
    });
    // The screen's Escape is the Appearance window's.
    pair.window(|rt| {
        escape(rt);
        assert!(!shown(rt));
    });
}

#[test]
fn the_screen_s_own_lists_draw_over_it() {
    let mut rt = testkit::appearance_window("appearance");
    click(&mut rt, "mr-appearance-light-trigger");
    let screen = place(&rt, ROOT);
    assert!(
        place(&rt, "mr-appearance-light-content") > screen,
        "the screen's own"
    );
}

/// The place in the window's tree of the element keyed `key`: what comes later draws over it.
fn place<S: 'static>(rt: &Runtime<S>, key: &str) -> usize {
    let found = rt.elements().into_iter().filter(|e| !e.exiting);
    found
        .into_iter()
        .position(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no {key}"))
}

#[test]
fn a_change_of_mode_that_keeps_the_side_keeps_the_choice() {
    let mut pair = testkit::pair("appearance-theme");
    pair.window(|rt| {
        assert_eq!(rt.state.appearance.settings.mode, Mode::System);
        // The test's system is dark: Dark keeps the side shown.
        testkit::click(rt, "mr-appearance-mode/segment2");
        testkit::step(rt);
        assert_eq!(rt.state.appearance.settings.mode, Mode::Dark);
        assert_eq!(selected(rt), Choice::User("harbour".into()));
    });
    assert_eq!(main_fill(&mut pair), harbour_window());
    pair.window(|rt| {
        // Light does not.
        testkit::click(rt, "mr-appearance-mode/segment1");
        testkit::step(rt);
        assert_eq!(selected(rt), Choice::BuiltIn(BuiltIn::Light));
        // System, on a dark system, shows the dark side again: the theme worn there.
        testkit::click(rt, "mr-appearance-mode/segment0");
        testkit::step(rt);
        assert_eq!(selected(rt), Choice::BuiltIn(BuiltIn::Slate));
    });
}

/// Runs frames of a sixtieth of a second in both windows, the main window's first, until
/// `done` holds of the Appearance window, a second at most.
fn frames_until(pair: &mut Pair, done: impl Fn(&Runtime<AppearanceWindow>) -> bool) {
    for _ in 0..60 {
        pair.main(|rt| rt.frame(1.0 / 60.0));
        if pair.window(|rt| {
            rt.frame(1.0 / 60.0);
            done(rt)
        }) {
            return;
        }
    }
    panic!("not within a second");
}

#[test]
fn a_timed_write_leaves_what_an_action_said_and_says_its_own_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let harbour = std::str::from_utf8(demo::HARBOUR).unwrap();
    testkit::put(dir.path(), "harbour.json", harbour);
    testkit::put(dir.path(), "paper.json", PAPER);
    let list = dir.path().join("list.json");
    std::fs::write(&list, "[1]").unwrap();
    let mut pair = testkit::pair_in(dir.path(), false, appearance_window::SIZE);
    open(&mut pair);
    let refused = "That file is not a theme: it is not a JSON object.";
    let red = mr_core::theme::color::Rgba::parse("#ff0000");
    pair.window(|rt| {
        click(rt, "mr-theme-import");
        rt.resolve_file_dialog(Some(list)).unwrap();
        testkit::step(rt);
        assert!(testkit::has_text(rt, refused));
        // Another theme's change is written a moment later: the sentence stays.
        Appearance::set_color(&mut rt.state, "paper", ThemeKey::Accent, red);
    });
    let paper = dir.path().join("mindrune/themes/paper.json");
    frames_until(&mut pair, |_| {
        let theme = Theme::parse(&std::fs::read(&paper).unwrap(), "paper").unwrap();
        theme.get(ThemeKey::Accent) == red
    });
    pair.window(|rt| {
        testkit::step(rt);
        assert!(testkit::has_text(rt, refused), "until the next action");
    });
    // A timed write that fails says so in the next frame, where it stays.
    let themes = dir.path().join("mindrune/themes");
    std::fs::remove_dir_all(&themes).unwrap();
    std::fs::write(&themes, "not a folder").unwrap();
    pair.window(|rt| Appearance::set_color(&mut rt.state, "paper", ThemeKey::Accent, None));
    frames_until(&mut pair, |rt| {
        testkit::drawn(rt, "mr-appearance-problem") && !testkit::has_text(rt, refused)
    });
    pair.window(|rt| {
        still(rt, "a failed write's line");
        let problem = rt.state.appearance.problem.clone().unwrap_or_default();
        assert!(
            problem.starts_with("The theme could not be saved: "),
            "{problem}"
        );
    });
    // Once a write succeeds, the line it set goes, at once too.
    std::fs::remove_file(&themes).unwrap();
    std::fs::create_dir(&themes).unwrap();
    pair.window(|rt| Appearance::set_color(&mut rt.state, "paper", ThemeKey::Accent, red));
    frames_until(&mut pair, |rt| !testkit::drawn(rt, "mr-appearance-problem"));
    pair.window(|rt| still(rt, "a write's line going"));
}

/// Keeps the families a test's window switches to out of every other test's measuring, for as
/// long as it lives: hold it for the whole test.
fn own_families() -> rune::text::FamiliesGuard {
    rune::text::with_families("Inter", "Inter")
}

/// The box of the text's font and the box of the code's.
const TEXT: &str = "mr-font-text";
const CODE: &str = "mr-font-code";

/// The main window over settings kept in `dir` and the Appearance window with the screen open,
/// its code font's box in view.
fn fonts_window(dir: &Path) -> Pair {
    let mut pair = testkit::pair_in(dir, false, appearance_window::SIZE);
    open(&mut pair);
    pair.window(|rt| {
        let [_, y, _, h] = testkit::rect(rt, &trigger(CODE)).expect("the code font's box");
        assert!(y > 0.0 && y + h < HEIGHT, "on screen: {y} {h}");
    });
    pair
}

/// The fonts behind the main window's slots in its next frame.
fn main_families(pair: &mut Pair) -> (String, String) {
    pair.main(|rt| {
        rt.frame(1.0 / 60.0);
        let (sans, mono) = rt.font_families();
        (sans.to_owned(), mono.to_owned())
    })
}

/// The key of the box keyed `key`, which a press opens and shuts.
fn trigger(key: &str) -> String {
    format!("{key}-trigger")
}

/// The key of the row of `name` in the list of the box keyed `key`; "" is "Default".
fn option_key(key: &str, name: &str) -> String {
    format!("{key}-option-{}", super::option_id(name))
}

/// What the box keyed `key` shows.
fn box_text<S: 'static>(rt: &Runtime<S>, key: &str) -> String {
    texts_of(rt, &trigger(key)).join(" ")
}

/// Opens the list of the box keyed `key`, as a press on the box does.
fn open_list<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    click(rt, &trigger(key));
    assert!(list_open(rt, key), "{key}'s list opens");
}

/// Turns the wheel over the screen a notch at a time, as a person scrolls to it, until the
/// element keyed `key` is wholly inside the window, `height` points tall.
fn scroll_to(rt: &mut Runtime<AppearanceWindow>, key: &str, height: f32) {
    for _ in 0..20 {
        let [_, y, _, h] = testkit::rect(rt, key).unwrap_or_else(|| panic!("no {key}"));
        if y >= 0.0 && y + h <= height {
            return;
        }
        let [x, top, w, tall] = testkit::rect(rt, "mr-appearance-scroll").expect("the screen");
        rt.wheel_event(WheelEvent::new(0.0, -40.0).at(x + w / 2.0, top + tall / 2.0));
        testkit::step(rt);
        testkit::step(rt);
    }
    panic!("{key} never came into view");
}

/// Whether the list of the box keyed `key` is drawn.
fn list_open<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    testkit::drawn(rt, &format!("{key}-content"))
}

/// The words of the rows the open list of the box keyed `key` holds, in order: those a virtual
/// list has mounted.
fn options<S: 'static>(rt: &Runtime<S>, key: &str) -> Vec<String> {
    let prefix = format!("{key}-option-");
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting && e.role == "option")
        .filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with(&prefix)))
        .filter_map(|e| e.label)
        .collect()
}

/// The words of the row the keys have lit in the open list of the box keyed `key`.
fn lit<S: 'static>(rt: &Runtime<S>, key: &str) -> Option<String> {
    let prefix = format!("{key}-option-");
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting && e.role == "option" && e.item_selected)
        .filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with(&prefix)))
        .find_map(|e| e.label)
}

/// Whether the open list of the box keyed `key` says `said`, as it does with no row to show.
fn list_says<S: 'static>(rt: &Runtime<S>, key: &str, said: &str) -> bool {
    let inside = format!("{key}-content/");
    rt.elements().into_iter().any(|e| {
        !e.exiting && e.path.contains(&inside) && e.text.as_deref() == Some(said) && e.opacity > 0.0
    })
}

/// The search typed in the open list's field taken away.
fn clear_search<S: 'static>(rt: &mut Runtime<S>) {
    testkit::press_with(rt, Key::Command('a'), testkit::ctrl());
    testkit::press(rt, Key::Backspace);
    testkit::step(rt);
}

/// The fonts the settings kept in `dir` choose.
fn kept_fonts(dir: &Path) -> (Option<String>, Option<String>) {
    let settings = Appearance::open(&testkit::prefs_in(dir), false).settings;
    (settings.text_font, settings.code_font)
}

/// The Appearance window alone on its demo data with `fonts` listed, the text's font `text`.
fn listing(fonts: Fonts, text: Option<&str>) -> Runtime<AppearanceWindow> {
    let mut rt = testkit::appearance_window("appearance");
    let text = text.map(str::to_owned);
    rt.update(move |window, tx| {
        window.fonts = fonts;
        Appearance::set_fonts(window, text, None, tx);
    });
    testkit::step(&mut rt);
    rt
}

#[test]
fn a_font_is_chosen_from_the_list_and_reaches_the_main_window() {
    let _families = own_families();
    let dir = tempfile::tempdir().unwrap();
    let mut pair = fonts_window(dir.path());
    pair.window(|rt| {
        assert!(!testkit::has_text(
            rt,
            "A font this computer does not have is replaced by the default."
        ));
        assert_eq!(box_text(rt, TEXT), "Default");
        open_list(rt, TEXT);
        let all = [
            "Default",
            "Atkinson Hyperlegible",
            "Fira Sans",
            "JetBrains Mono",
            "Noto Sans",
        ];
        assert_eq!(options(rt, TEXT), all);
        testkit::type_text(rt, "fira");
        testkit::step(rt);
        assert_eq!(options(rt, TEXT), ["Fira Sans"]);
    });
    let wakes = pair.window.state.main.asked().wakes;
    pair.window(|rt| {
        testkit::press(rt, Key::Enter);
        testkit::step(rt);
        assert!(!list_open(rt, TEXT), "a choice shuts the list");
        let settings = &rt.state.appearance.settings;
        assert_eq!(settings.text_font.as_deref(), Some("Fira Sans"));
        assert_eq!(box_text(rt, TEXT), "Fira Sans");
    });
    assert!(
        pair.window.state.main.asked().wakes > wakes,
        "the main window woken"
    );
    assert_eq!(main_families(&mut pair).0, "\"Fira Sans\", Inter");
    assert_eq!(kept_fonts(dir.path()).0.as_deref(), Some("Fira Sans"));
    // The code font, chosen with a press on its row, leaves the text font as it is.
    pair.window(|rt| {
        open_list(rt, CODE);
        click(rt, &option_key(CODE, "JetBrains Mono"));
        assert!(!list_open(rt, CODE));
        assert_eq!(box_text(rt, CODE), "JetBrains Mono");
    });
    let both = (
        "\"Fira Sans\", Inter".to_owned(),
        "\"JetBrains Mono\", IBM Plex Mono".to_owned(),
    );
    assert_eq!(main_families(&mut pair), both);
    let kept = (
        Some("Fira Sans".to_owned()),
        Some("JetBrains Mono".to_owned()),
    );
    assert_eq!(kept_fonts(dir.path()), kept);
    // "Default" clears it.
    pair.window(|rt| {
        open_list(rt, TEXT);
        click(rt, &option_key(TEXT, ""));
        assert_eq!(rt.state.appearance.settings.text_font, None);
        assert_eq!(box_text(rt, TEXT), "Default");
    });
    assert_eq!(main_families(&mut pair).0, "Inter");
    assert_eq!(
        kept_fonts(dir.path()),
        (None, Some("JetBrains Mono".into()))
    );
    // The font in use chosen again writes nothing and switches nothing.
    let marker = Settings {
        text_font: Some("Marker".into()),
        ..Settings::default()
    };
    testkit::prefs_in(dir.path())
        .set(SETTINGS_KEY, &marker.to_value())
        .unwrap();
    pair.main(|rt| rt.set_font_families("Inter", "Inter"));
    pair.window(|rt| {
        open_list(rt, CODE);
        click(rt, &option_key(CODE, "JetBrains Mono"));
        assert!(!list_open(rt, CODE));
    });
    assert_eq!(main_families(&mut pair), ("Inter".into(), "Inter".into()));
    assert_eq!(
        kept_fonts(dir.path()),
        (Some("Marker".into()), None),
        "nothing written"
    );
}

#[test]
fn escape_shuts_a_font_list_and_chooses_nothing() {
    let _families = own_families();
    let dir = tempfile::tempdir().unwrap();
    let mut pair = fonts_window(dir.path());
    let before = main_families(&mut pair);
    pair.window(|rt| {
        open_list(rt, TEXT);
        testkit::type_text(rt, "noto");
        testkit::press(rt, Key::Down);
        escape(rt);
        assert!(!list_open(rt, TEXT), "Escape shut the list");
        assert!(shown(rt), "and the list only");
        assert_eq!(rt.state.appearance.settings.text_font, None);
        assert_eq!(box_text(rt, TEXT), "Default");
        // Opened again, its search is empty.
        open_list(rt, TEXT);
        assert_eq!(options(rt, TEXT).len(), 5);
        escape(rt);
        // Then the window closes.
        escape(rt);
        assert!(!shown(rt));
    });
    assert_eq!(main_families(&mut pair), before, "nothing switched");
    assert_eq!(kept_fonts(dir.path()), (None, None));
}

#[test]
fn the_boxes_work_before_the_list_is_known_and_when_it_is_empty() {
    // Review Focus 5
    let _families = own_families();
    let cases = [
        (Fonts::NotAsked, "Reading the fonts…"),
        (Fonts::Reading, "Reading the fonts…"),
        (Fonts::Known(Vec::new()), "No font of that name"),
    ];
    for (fonts, said) in cases {
        let mut rt = listing(fonts, Some("Fira Sans"));
        assert_eq!(box_text(&rt, TEXT), "Fira Sans");
        open_list(&mut rt, TEXT);
        assert_eq!(options(&rt, TEXT), ["Default", "Fira Sans"], "{said}");
        assert_eq!(
            lit(&rt, TEXT).as_deref(),
            Some("Fira Sans"),
            "the font in use"
        );
        testkit::type_text(&mut rt, "zzz");
        testkit::step(&mut rt);
        assert!(options(&rt, TEXT).is_empty());
        assert!(list_says(&rt, TEXT, said), "{said}");
        // Return with nothing found chooses nothing.
        testkit::press(&mut rt, Key::Enter);
        testkit::step(&mut rt);
        assert!(!list_open(&rt, TEXT));
        let settings = &rt.state.appearance.settings;
        assert_eq!(settings.text_font.as_deref(), Some("Fira Sans"));
        open_list(&mut rt, CODE);
        assert_eq!(options(&rt, CODE), ["Default"]);
        escape(&mut rt);
        assert!(!list_open(&rt, CODE) && shown(&rt));
    }
}

#[test]
fn a_font_in_use_that_the_list_lacks_is_still_shown() {
    let _families = own_families();
    let mut rt = testkit::appearance_window("appearance");
    rt.update(|window, tx| Appearance::set_fonts(window, None, Some("Gone Mono".into()), tx));
    testkit::step(&mut rt);
    assert_eq!(box_text(&rt, CODE), "Gone Mono");
    open_list(&mut rt, CODE);
    let offered = options(&rt, CODE);
    assert_eq!(offered[..2], ["Default", "Gone Mono"], "{offered:?}");
    assert_eq!(
        offered.len(),
        6,
        "and the fonts the computer has: {offered:?}"
    );
    assert_eq!(lit(&rt, CODE).as_deref(), Some("Gone Mono"), "chosen");
    // Another font chosen, it is no option any more.
    click(&mut rt, &option_key(CODE, "Fira Sans"));
    open_list(&mut rt, CODE);
    assert!(!options(&rt, CODE).contains(&"Gone Mono".to_owned()));
}

#[test]
fn an_odd_name_is_shown_as_it_is_and_chosen() {
    // Review Focus 5: a name holding what a key path or an escape would read.
    let _families = own_families();
    let odd = ["Sans/Serif", "100%2F Sans", "#Hash Sans", "Ünïcode Sans"];
    let fonts = Fonts::Known(fonts::cleaned(odd.map(String::from)));
    let mut rt = listing(fonts, None);
    open_list(&mut rt, TEXT);
    let offered = options(&rt, TEXT);
    assert_eq!(offered.len(), 5, "{offered:?}");
    for name in odd {
        assert!(offered.contains(&name.to_owned()), "{name} shown as it is");
        let key = option_key(TEXT, name);
        assert!(!key["mr-font-text-option-".len()..].contains('/'), "{key}");
        assert!(testkit::drawn(&rt, &key), "{key}");
    }
    for name in odd {
        if !list_open(&rt, TEXT) {
            open_list(&mut rt, TEXT);
        }
        click(&mut rt, &option_key(TEXT, name));
        let text = rt.state.appearance.settings.text_font.clone();
        assert_eq!(text.as_deref(), Some(name));
        assert_eq!(box_text(&rt, TEXT), name);
        open_list(&mut rt, TEXT);
        assert_eq!(
            lit(&rt, TEXT).as_deref(),
            Some(name),
            "the box knows its font"
        );
        escape(&mut rt);
    }
}

#[test]
fn the_font_lists_do_not_move() {
    let _families = own_families();
    let mut rt = testkit::appearance_window("appearance");
    testkit::click(&mut rt, &trigger(TEXT));
    still(&mut rt, "opening a font list");
    testkit::type_text(&mut rt, "s");
    still(&mut rt, "typing in its search");
    testkit::press(&mut rt, Key::Down);
    still(&mut rt, "a row lit by the keys");
    testkit::press(&mut rt, Key::Enter);
    still(&mut rt, "choosing a font");
    assert!(!list_open(&rt, TEXT));
    testkit::click(&mut rt, &trigger(CODE));
    still(&mut rt, "opening the other");
    testkit::press(&mut rt, Key::Escape);
    still(&mut rt, "Escape in a font list");
    testkit::click(&mut rt, &trigger(CODE));
    testkit::click(&mut rt, &trigger(CODE));
    still(&mut rt, "a press on the box shutting it");
    assert!(!list_open(&rt, CODE));
}

#[test]
fn three_thousand_fonts_open_and_filter() {
    // Review Focus 5
    let _families = own_families();
    let names: Vec<String> = (0..3000).map(|n| format!("Font {n:04}")).collect();
    let mut rt = listing(Fonts::Known(fonts::cleaned(names)), None);
    open_list(&mut rt, TEXT);
    let offered = options(&rt, TEXT);
    assert_eq!(offered.first().map(String::as_str), Some("Default"));
    assert!(
        offered.len() < 100,
        "only the rows in view are mounted: {}",
        offered.len()
    );
    testkit::type_text(&mut rt, "2999");
    testkit::step(&mut rt);
    assert_eq!(options(&rt, TEXT), ["Font 2999"]);
    clear_search(&mut rt);
    testkit::press(&mut rt, Key::End);
    testkit::step(&mut rt);
    assert_eq!(lit(&rt, TEXT).as_deref(), Some("Font 2999"), "the last row");
    // The list's scroll bar, an overlay bar as the system has them, shows while the list scrolls
    // and fades at rest as every scrolled list's does: all else holds.
    still_but(&mut rt, "End in three thousand fonts", Some("/scroll-bar"));
    testkit::press(&mut rt, Key::Enter);
    testkit::step(&mut rt);
    let text = rt.state.appearance.settings.text_font.as_deref();
    assert_eq!(text, Some("Font 2999"));
}

#[test]
fn the_fonts_hold_in_every_theme_and_the_way_back_leaves_them() {
    let _families = own_families();
    let dir = tempfile::tempdir().unwrap();
    testkit::put(dir.path(), "paper.json", PAPER);
    let mut pair = fonts_window(dir.path());
    pair.window(|rt| {
        open_list(rt, TEXT);
        click(rt, &option_key(TEXT, "Noto Sans"));
        open_list(rt, CODE);
        click(rt, &option_key(CODE, "JetBrains Mono"));
        // Another theme chosen: the boxes show the settings, whatever the theme.
        click(rt, "mr-theme-row-paper");
        assert_eq!(selected(rt), Choice::User("paper".into()));
        assert_eq!(box_text(rt, TEXT), "Noto Sans");
        assert_eq!(box_text(rt, CODE), "JetBrains Mono");
    });
    let chosen = (
        "\"Noto Sans\", Inter".to_owned(),
        "\"JetBrains Mono\", IBM Plex Mono".to_owned(),
    );
    assert_eq!(main_families(&mut pair), chosen);
    // The way back names themes only: Paper's base is light.
    pair.window(|rt| {
        open_list(rt, TEXT);
        way_back(rt);
        assert_eq!(selected(rt), Choice::BuiltIn(BuiltIn::Light));
        assert_eq!(box_text(rt, TEXT), "Noto Sans");
    });
    assert_eq!(main_families(&mut pair), chosen);
    // The window closed with a list open: it opens again with its lists shut.
    pair.window(|rt| {
        if !list_open(rt, TEXT) {
            open_list(rt, TEXT);
        }
        ctrl_comma(rt);
        assert!(!shown(rt));
    });
    open(&mut pair);
    pair.window(|rt| {
        assert!(shown(rt));
        assert!(!list_open(rt, TEXT) && !list_open(rt, CODE));
    });
    assert_eq!(main_families(&mut pair), chosen);
    let kept = (
        Some("Noto Sans".to_owned()),
        Some("JetBrains Mono".to_owned()),
    );
    assert_eq!(kept_fonts(dir.path()), kept);
}

#[test]
fn a_font_list_that_opens_ends_the_rest() {
    let _families = own_families();
    let mut rt = testkit::appearance_window_sized("appearance-theme", TALL);
    let screen = |rt: &Runtime<AppearanceWindow>| rt.state.appearance.screen.clone().unwrap();
    let harbour = Choice::User("harbour".into());
    click(&mut rt, "mr-theme-rename");
    testkit::type_text(&mut rt, "Quay");
    Appearance::open_picker(&mut rt.state, ThemeKey::Accent);
    rt.invalidate();
    testkit::step(&mut rt);
    // Opening a list is enough: the list is then the only thing live.
    open_list(&mut rt, TEXT);
    let now = screen(&rt);
    assert!(now.renaming.is_none(), "the name typed is kept");
    assert!(now.picker.is_none(), "the picker shut");
    assert_eq!(rt.state.appearance.theme(&harbour).unwrap().name(), "Quay");
    assert!(list_open(&rt, TEXT), "the list stays open");
    escape(&mut rt);
    // A colour being typed in a short shape, which waits for the typing's end, is kept too.
    let accent = format!("mr-color-{}-hex", ThemeKey::Accent.id());
    click(&mut rt, &accent);
    testkit::press_with(&mut rt, Key::Command('a'), testkit::ctrl());
    testkit::type_text(&mut rt, "#369");
    open_list(&mut rt, CODE);
    assert!(screen(&rt).typing.is_none(), "the typing ended");
    let set = rt
        .state
        .appearance
        .theme(&harbour)
        .unwrap()
        .get(ThemeKey::Accent);
    assert_eq!(set, mr_core::theme::color::Rgba::parse("#369"), "kept");
    // Choosing a font sets it.
    click(&mut rt, &option_key(CODE, "JetBrains Mono"));
    let code = rt.state.appearance.settings.code_font.as_deref();
    assert_eq!(code, Some("JetBrains Mono"));
}

#[test]
fn a_font_list_ends_the_rest_once_as_it_opens() {
    let _families = own_families();
    let mut rt = testkit::appearance_window_sized("appearance-theme", TALL);
    let screen = |rt: &Runtime<AppearanceWindow>| rt.state.appearance.screen.clone().unwrap();
    open_list(&mut rt, TEXT);
    // With the list open, a colour's typing begins, as Tab from its search to a colour's text
    // and a key would begin one: the layouts after it do not end it.
    rt.update(|window, tx| {
        tx.instant();
        Appearance::begin_typing(window, ThemeKey::Accent, "#2f6fdb");
    });
    testkit::step(&mut rt);
    testkit::step(&mut rt);
    assert!(list_open(&rt, TEXT), "the list is still open");
    assert!(screen(&rt).typing.is_some(), "the typing goes on");
    rt.update(|window, tx| {
        tx.instant();
        Appearance::end_typing(window, false);
    });
    click(&mut rt, &trigger(TEXT));
    assert!(!list_open(&rt, TEXT));
    // Opened again, it ends a name being typed again.
    click(&mut rt, "mr-theme-rename");
    testkit::type_text(&mut rt, "Quay");
    assert!(screen(&rt).renaming.is_some());
    open_list(&mut rt, CODE);
    assert!(screen(&rt).renaming.is_none(), "the name typed is kept");
    let harbour = Choice::User("harbour".into());
    assert_eq!(rt.state.appearance.theme(&harbour).unwrap().name(), "Quay");
}

#[test]
fn a_shut_font_list_is_given_only_default_and_the_font_in_use() {
    let _families = own_families();
    let names: Vec<String> = (0..3000).map(|n| format!("Font {n:04}")).collect();
    let mut rt = listing(Fonts::Known(fonts::cleaned(names)), Some("Font 0042"));
    super::HANDED.take();
    // The view runs again with both lists shut, as on each step of a colour picker's drag.
    rt.invalidate();
    testkit::step(&mut rt);
    let handed = super::HANDED.take();
    for font in Font::ALL {
        let built: Vec<usize> = handed
            .iter()
            .filter(|(of, _)| *of == font)
            .map(|(_, n)| *n)
            .collect();
        assert!(!built.is_empty(), "{font:?}'s box was built");
        assert!(built.iter().all(|&n| n <= 2), "{font:?}: {built:?}");
    }
    assert_eq!(box_text(&rt, TEXT), "Font 0042", "the box shows its font");
    assert_eq!(box_text(&rt, CODE), "Default");
    // Opened, the list is given every font.
    open_list(&mut rt, TEXT);
    let handed = super::HANDED.take();
    let last = |font: Font| {
        let found = handed.iter().rev().find(|(of, _)| *of == font);
        found.map(|(_, n)| *n)
    };
    assert_eq!(
        last(Font::Text),
        Some(3001),
        "Default and the three thousand"
    );
    assert!(
        last(Font::Code).is_some_and(|n| n <= 2),
        "the other stays shut"
    );
    assert_eq!(
        lit(&rt, TEXT).as_deref(),
        Some("Font 0042"),
        "the font in use lit"
    );
    testkit::type_text(&mut rt, "2999");
    testkit::step(&mut rt);
    assert_eq!(options(&rt, TEXT), ["Font 2999"]);
    testkit::press(&mut rt, Key::Enter);
    testkit::step(&mut rt);
    let text = rt.state.appearance.settings.text_font.as_deref();
    assert_eq!(text, Some("Font 2999"), "chosen from the whole list");
    assert_eq!(box_text(&rt, TEXT), "Font 2999");
}

/// The placeholders of the text fields drawn, as the accessibility tree gives them.
fn placeholders<S: 'static>(rt: &Runtime<S>) -> Vec<String> {
    fn walk(node: &serde_json::Value, found: &mut Vec<String>) {
        if let Some(said) = node.get("placeholder").and_then(|p| p.as_str()) {
            found.push(said.to_owned());
        }
        for child in node
            .get("children")
            .and_then(|c| c.as_array())
            .into_iter()
            .flatten()
        {
            walk(child, found);
        }
    }
    let mut found = Vec::new();
    walk(&rt.accessibility_json(), &mut found);
    found
}

#[test]
fn while_the_fonts_are_read_the_search_says_so() {
    let _families = own_families();
    let cases = [
        (Fonts::NotAsked, "Reading the fonts…"),
        (Fonts::Reading, "Reading the fonts…"),
        (demo::fonts(), "Search fonts"),
    ];
    for (fonts, said) in cases {
        let mut rt = listing(fonts, None);
        assert!(
            !placeholders(&rt).contains(&said.to_owned()),
            "shut: {said}"
        );
        // A plain click opens the list: its search says it.
        open_list(&mut rt, TEXT);
        assert!(
            placeholders(&rt).contains(&said.to_owned()),
            "{said}: {:?}",
            placeholders(&rt)
        );
        assert_eq!(
            options(&rt, TEXT).first().map(String::as_str),
            Some("Default")
        );
        escape(&mut rt);
    }
}

/// Clicks the segment of the text size `size` and runs the one frame that shows it.
fn click_size(rt: &mut Runtime<AppearanceWindow>, size: usize) {
    testkit::click(rt, &format!("mr-text-size/segment{}", size - 12));
}

/// The look of `size`-point text the built-in theme `built_in` gives.
fn look_at(built_in: BuiltIn, size: f32) -> Arc<theme::Look> {
    theme::look(built_in.base(), built_in.resolved(), size)
}

/// The height of the first summary line's words in the conversation: one line of the window's
/// ui type, as tall as that type's line.
fn line_words_height(rt: &Runtime<Ui>) -> f32 {
    let elements = rt.elements();
    let in_line = |e: &rune::ElementInfo| {
        let parent = e.parent.and_then(|p| elements[p].key.as_deref());
        parent.is_some_and(|k| k.starts_with("mr-line-") || k.starts_with("mr-toggle-"))
    };
    let words = elements
        .iter()
        .find(|e| !e.exiting && e.text.is_some() && in_line(e))
        .expect("a summary line in the conversation");
    words.rect[3]
}

/// The main window's summary line's height ([`line_words_height`]) in its next frame.
fn main_line(pair: &mut Pair) -> f32 {
    pair.main(|rt| {
        rt.frame(1.0 / 60.0);
        line_words_height(rt)
    })
}

/// Where five keyed elements across the two windows are: a message in a tile, the session's
/// row in the sidebar and the message box of the main window, and a theme's row and a font's
/// box of the Appearance window, each in the window's next frame.
fn across(pair: &mut Pair) -> Vec<[f32; 4]> {
    let mut found = pair.main(|rt| {
        rt.frame(1.0 / 60.0);
        let key = testkit::focused(rt).expect("a session is shown");
        let message = testkit::shown_session_items(rt)
            .iter()
            .find(|item| matches!(item.body, mr_core::ItemBody::User { .. }))
            .expect("the user's message")
            .id;
        let keys = [
            format!("mr-user-{}", message.0),
            testkit::row_key(key),
            testkit::tile(key, "mr-input"),
        ];
        let rects: Vec<[f32; 4]> = keys
            .iter()
            .map(|k| testkit::rect(rt, k).unwrap_or_else(|| panic!("no {k}")))
            .collect();
        rects
    });
    pair.window(|rt| {
        rt.frame(1.0 / 60.0);
        for k in ["mr-theme-row-harbour", "mr-font-code-trigger"] {
            found.push(testkit::rect(rt, k).unwrap_or_else(|| panic!("no {k}")));
        }
    });
    found
}

/// Whether the text size control shows `size` chosen.
fn chosen_size(rt: &Runtime<AppearanceWindow>, size: usize) -> bool {
    let segment = format!("mr-text-size/segment{}", size - 12);
    rt.elements()
        .into_iter()
        .any(|e| !e.exiting && e.path.ends_with(&segment) && e.item_selected)
}

/// The size the settings kept in `rt`'s settings hold.
fn written_size(rt: &Runtime<AppearanceWindow>) -> Option<f32> {
    let value = rt.state.prefs.get::<serde_json::Value>(SETTINGS_KEY)?;
    Some(Settings::from_value(&value).text_size)
}

#[test]
fn a_size_is_set_kept_and_shown_at_once() {
    let mut pair = testkit::pair("appearance");
    let start = across(&mut pair);
    let line = |size| look_at(BuiltIn::Slate, size).ty.ui.line_height;
    assert_eq!(main_line(&mut pair), line(13.0));
    pair.window(|rt| {
        assert_eq!(written_size(rt), None, "nothing written yet");
        click_size(rt, 16);
        assert_eq!(rt.state.appearance.settings.text_size, 16.0);
        assert_eq!(written_size(rt), Some(16.0), "written");
    });
    // The next frame: the conversation's words are of the type of 16 points.
    assert_eq!(look_at(BuiltIn::Slate, 16.0).ty.ui.size, 16.0);
    assert_eq!(main_line(&mut pair), line(16.0));
    pair.window(|rt| {
        assert!(Arc::ptr_eq(
            &rt.state.appearance.look(true),
            &look_at(BuiltIn::Slate, 16.0)
        ));
        still(rt, "a click on 16");
    });
    let large = across(&mut pair);
    for (at_16, at_13) in large.iter().zip(&start).take(3) {
        assert_ne!(at_16, at_13, "the main window grows: {large:?} {start:?}");
    }
    assert_eq!(large[3..], start[3..], "the Appearance window stays at 13");
    pair.window(|rt| {
        assert!(chosen_size(rt, 16), "16 is shown chosen");
        click_size(rt, 13);
        still(rt, "a click on 13");
    });
    assert_eq!(across(&mut pair), start, "everything is where it was");
    assert_eq!(main_line(&mut pair), line(13.0));
    pair.window(|rt| {
        assert_eq!(written_size(rt), Some(13.0));
        assert!(std::ptr::eq(
            &*rt.state.appearance.look(true),
            theme::kit(true)
        ));
    });
}

#[test]
fn the_size_holds_in_every_theme() {
    let mut pair = testkit::pair("appearance");
    pair.window(|rt| click_size(rt, 15));
    let at_15 = look_at(BuiltIn::Slate, 15.0).ty.ui.line_height;
    pair.window(|rt| {
        click(rt, "mr-theme-row-harbour");
        assert_eq!(selected(rt), Choice::User("harbour".into()));
        assert_eq!(rt.state.appearance.look(true).ty.ui.size, 15.0);
    });
    assert_eq!(main_fill(&mut pair), harbour_window());
    assert_eq!(main_line(&mut pair), at_15);
    pair.window(|rt| {
        click(rt, "mr-theme-row-light");
        let look = rt.state.appearance.look(true);
        assert!(
            Arc::ptr_eq(&look, &look_at(BuiltIn::Light, 15.0)),
            "light, at 15"
        );
        assert!(
            chosen_size(rt, 15),
            "the control shows 15 whatever theme is chosen"
        );
    });
    assert_eq!(main_line(&mut pair), at_15);
    // The way back names themes only: it goes back from the light theme chosen.
    pair.main(|rt| {
        ctrl_shift_0(rt);
        assert_eq!(selected(rt), Choice::BuiltIn(BuiltIn::Light));
        assert!(Arc::ptr_eq(
            &rt.state.appearance.look(true),
            &look_at(BuiltIn::Light, 15.0)
        ));
        assert_eq!(rt.state.appearance.settings.text_size, 15.0);
    });
    // So does `--default-theme`, on a launch over settings that keep 15.
    let dir = tempfile::tempdir().unwrap();
    let harbour = std::str::from_utf8(demo::HARBOUR).unwrap();
    testkit::put(dir.path(), "harbour.json", harbour);
    let settings = Settings {
        dark: Some("harbour".into()),
        text_size: 15.0,
        ..Settings::default()
    };
    testkit::prefs_in(dir.path())
        .set(SETTINGS_KEY, &settings.to_value())
        .unwrap();
    let rt = testkit::main_in(dir.path(), true);
    assert_eq!(window_fill(&rt), theme::kit(true).c.bg_deep, "built in");
    assert!(Arc::ptr_eq(
        &rt.state.appearance.look(true),
        &look_at(BuiltIn::Slate, 15.0)
    ));
    assert_eq!(rt.state.appearance.settings.text_size, 15.0);
}

#[test]
fn a_size_out_of_the_steps_shows_as_the_step_it_is_held_to() {
    let mut rt = testkit::appearance_window("appearance");
    rt.update(|window, _tx| window.appearance.settings.text_size = 13.4);
    testkit::step(&mut rt);
    assert!(chosen_size(&rt, 13), "13.4 shows as 13");
    rt.update(|window, _tx| window.appearance.settings.text_size = 40.0);
    testkit::step(&mut rt);
    assert!(chosen_size(&rt, 16), "40 shows as 16");
}

#[test]
fn choosing_a_size_ends_what_is_typed_and_shuts_the_picker() {
    let mut rt = testkit::appearance_window_sized("appearance-theme", TALL);
    // A colour typed in a short shape, which waits for the typing's end, is set.
    let accent = format!("mr-color-{}-hex", ThemeKey::Accent.id());
    click(&mut rt, &accent);
    testkit::press_with(&mut rt, Key::Command('a'), testkit::ctrl());
    testkit::type_text(&mut rt, "#369");
    click_size(&mut rt, 15);
    let screen = rt.state.appearance.screen.as_ref().unwrap();
    assert!(screen.typing.is_none(), "the typing ended");
    let harbour = rt.state.appearance.theme(&Choice::User("harbour".into()));
    let set = harbour.unwrap().get(ThemeKey::Accent);
    assert_eq!(set, mr_core::theme::color::Rgba::parse("#369"), "kept");
    assert_eq!(rt.state.appearance.settings.text_size, 15.0);
    // An open picker shuts: the rows move.
    let picker =
        |rt: &Runtime<AppearanceWindow>| rt.state.appearance.screen.as_ref().unwrap().picker;
    Appearance::open_picker(&mut rt.state, ThemeKey::Accent);
    rt.invalidate();
    testkit::step(&mut rt);
    assert_eq!(picker(&rt), Some(ThemeKey::Accent));
    click_size(&mut rt, 16);
    still(&mut rt, "a size chosen with the picker open");
    assert_eq!(picker(&rt), None, "the picker shut");
    assert_eq!(rt.state.appearance.settings.text_size, 16.0);
}

#[test]
fn the_size_sits_under_the_fonts_in_view() {
    let mut rt = testkit::appearance_window("appearance-theme");
    let text = testkit::rect(&rt, "mr-font-text-trigger").expect("the text font's box");
    let code = testkit::rect(&rt, "mr-font-code-trigger").expect("the code font's box");
    let [_, y, _, h] = testkit::rect(&rt, "mr-text-size").expect("the text size");
    // The text font, the code font, then the size.
    assert!(
        code[1] >= text[1] + text[3],
        "the code font under the text font: {code:?} {text:?}"
    );
    assert!(
        y >= code[1] + code[3],
        "the size under the fonts: {y} {code:?}"
    );
    assert!(y > 0.0 && y + h < HEIGHT, "in view: {y} {h}");
    let labels: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.path.contains("/mr-text-size/"))
        .filter_map(|e| e.text)
        .collect();
    assert_eq!(labels, ["12", "13", "14", "15", "16"]);
    assert!(texts_of(&rt, "mr-text-size-line").contains(&"Text size".to_owned()));
    // At 16 it is in view too, unscrolled.
    rt.update(|window, _| Appearance::set_text_size(window, 16.0));
    rt.settle_all();
    testkit::step(&mut rt);
    assert_eq!(rt.state.appearance.settings.text_size, 16.0);
    let [_, y, _, h] = testkit::rect(&rt, "mr-text-size").expect("the text size");
    assert!(y > 0.0 && y + h < HEIGHT, "in view at 16: {y} {h}");
}

#[test]
fn the_fonts_sit_under_the_themes_above_the_colours() {
    let mut rt = testkit::appearance_window("appearance");
    assert!(shown(&rt));
    testkit::step(&mut rt);
    let colours = testkit::rect(&rt, "mr-colors-heading").expect("the colours' heading");
    let list = testkit::rect(&rt, "mr-appearance-list").expect("the themes");
    for key in ["mr-font-text-trigger", "mr-font-code-trigger"] {
        let [_, y, _, h] = testkit::rect(&rt, key).unwrap_or_else(|| panic!("no {key}"));
        assert!(y > 0.0 && y + h < HEIGHT, "{key} in the window: {y} {h}");
        assert!(
            y + h <= colours[1],
            "{key} above the colours: {y} {colours:?}"
        );
        assert!(
            y >= list[1] + list[3],
            "{key} under the themes: {y} {list:?}"
        );
    }
}

#[test]
fn the_lists_of_each_window_are_its_own() {
    // A tile's picker list in the main window and the screen's list in the window are each
    // drawn in their own window.
    let mut pair = testkit::pair("appearance");
    pair.main(|rt| {
        testkit::shown_view_mut(rt).open_picker = Some(Picker::Mode);
        rt.invalidate();
        testkit::step(rt);
        let list = testkit::mode_key(rt, "content");
        assert!(testkit::drawn(rt, &list), "the tile's list");
        assert!(!testkit::drawn(rt, "mr-appearance-light-content"));
    });
    pair.window(|rt| {
        click(rt, "mr-appearance-light-trigger");
        assert!(
            testkit::drawn(rt, "mr-appearance-light-content"),
            "the screen's"
        );
        assert!(!rt.elements().iter().any(|e| e.path.contains("mr-mode-")));
    });
}

/// Asserts that the window's root fills `size` and its rows and controls end where the window's
/// width puts them, and that no element of the screen lies outside the window's width.
fn fits(rt: &Runtime<AppearanceWindow>, size: (f32, f32)) {
    let root = testkit::rect(rt, ROOT).expect("the root");
    assert_eq!(root, [0.0, 0.0, size.0, size.1], "fills {size:?}");
    let end = size.0 - PAD;
    for key in [
        "mr-appearance-mode-line",
        "mr-appearance-light-line",
        "mr-appearance-dark-line",
        "mr-font-text-line",
        "mr-text-size-line",
        "mr-appearance-mode",
        "mr-appearance-light-trigger",
        "mr-font-text-trigger",
        "mr-font-code-trigger",
        "mr-text-size",
        "mr-theme-row-harbour",
        "mr-color-accent",
    ] {
        let [x, _, w, _] = testkit::rect(rt, key).unwrap_or_else(|| panic!("no {key}"));
        assert!(
            (x + w - end).abs() < 0.5,
            "{key} ends at {} in {size:?}",
            x + w
        );
    }
    for e in rt.elements().into_iter().filter(|e| !e.exiting) {
        let [x, _, w, _] = e.rect;
        let inside = x >= -0.5 && x + w <= size.0 + 0.5;
        assert!(inside, "{} {:?} outside {size:?}", e.path, e.rect);
    }
}

#[test]
fn the_rows_follow_the_window_as_it_is_resized() {
    let mut rt = testkit::appearance_window("appearance-theme");
    fits(&rt, appearance_window::SIZE);
    for size in [
        (640.0, 900.0),
        appearance_window::MIN_SIZE,
        appearance_window::SIZE,
    ] {
        rt.set_viewport(size, 1.0);
        // The controls take their width from the root's laid-out width: a frame later at most.
        rt.frame(1.0 / 60.0);
        rt.frame(1.0 / 60.0);
        still(&mut rt, &format!("a resize to {size:?}"));
        fits(&rt, size);
    }
}

#[test]
fn a_font_list_lies_inside_its_popover_at_every_width() {
    for size in [
        appearance_window::MIN_SIZE,
        appearance_window::SIZE,
        (640.0, 900.0),
    ] {
        let mut rt = testkit::appearance_window_sized("appearance", size);
        scroll_to(&mut rt, &trigger(CODE), size.1);
        open_list(&mut rt, CODE);
        let [x, _, w, _] = testkit::rect(&rt, "mr-font-code-content").expect("the popover");
        let box_width = testkit::rect(&rt, "mr-font-code-trigger").expect("the box")[2];
        let end = size.0 - PAD;
        assert!(
            (testkit::rect(&rt, "mr-font-code-trigger").unwrap()[0] + box_width - end).abs() < 0.5,
            "the box keeps the width the window gives it in {size:?}"
        );
        for e in rt.elements().into_iter().filter(|e| !e.exiting) {
            if !e.path.contains("mr-font-code-content/") {
                continue;
            }
            let [ex, _, ew, _] = e.rect;
            assert!(
                ex >= x - 0.5 && ex + ew <= x + w + 0.5,
                "{} {:?} outside the popover {x} {w} in {size:?}",
                e.path,
                e.rect
            );
        }
    }
}
