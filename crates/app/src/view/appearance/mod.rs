//! The Appearance screen, which fills the Appearance window (`crate::appearance_window`),
//! opened with the main window's "Appearance" at the sidebar's foot or Ctrl+comma. First what
//! the windows show and which theme is in use, while they differ; then the mode and the theme
//! of each side; then the themes, the built-in ones and the user's, with the buttons for the
//! one chosen, which the main window wears while the screen is open ([`Appearance::look`]),
//! and Import under them; then the font of text and the font of code, each chosen from a list
//! of the fonts the computer has, and the text size ([`fonts`]), which hold whatever theme is
//! chosen; then the chosen theme's colours
//! ([`colors::rows`]), each of a user's theme with a colour picker under its swatch
//! ([`picker::picker`]). Every change lands at once in both windows ([`instant`]). The screen
//! itself is always drawn in the window's own look, which no theme, font or size reaches; only
//! what shows the chosen theme reads its colours ([`Looks`]).

mod colors;
mod picker;

use std::collections::HashMap;

use mr_core::theme::{Base, BuiltIn, Mode};
use rune::{
    Cx, El, FileDialogOptions, FileDialogResult, Key, KeyEvent, ScrollSpec, Spring, TextEdit,
    Transition, Tx, col, el, row, text, text_input,
};
use rune_kit::{
    Button, ButtonVariant, Combobox, ComboboxOption, ControlSize, Dialog, Kit, SegmentedControl,
    Select, SelectAppearance,
};

use crate::appearance::fonts::Fonts;
use crate::appearance::{Appearance, Choice, Font, Host, Screen, Stored};
use crate::appearance_window::{self, AppearanceWindow};
use crate::glue::{self, Ui};
use crate::theme::{self, Look};

/// The key of the screen's root, which fills the window.
pub const ROOT: &str = "mr-appearance";

/// How wide the words before a control at the top are.
const LABEL_WIDTH: f32 = 96.0;

/// The narrowest a control at the top is made, whatever the window's width.
const MIN_CONTROL: f32 = 160.0;

/// The room around the screen's content.
const PAD: f32 = 16.0;

/// The room between a control at the top and its words.
const GAP: f32 = 12.0;

/// The widest a font list is: the widest the kit draws a popover.
const LIST_WIDTH: f32 = 320.0;

/// How far under the screen's top an element it is asked to bring into view goes.
const REVEAL_AT: f32 = 48.0;

/// The text sizes, in points, in the order the control shows them: those `TEXT_SIZES` holds.
const SIZES: [(f32, &str); 5] = [
    (12.0, "12"),
    (13.0, "13"),
    (14.0, "14"),
    (15.0, "15"),
    (16.0, "16"),
];

/// The mode's choices, in the order the control shows them.
const MODES: [(Mode, &str); 3] = [
    (Mode::System, "System"),
    (Mode::Light, "Light"),
    (Mode::Dark, "Dark"),
];

/// Ctrl+comma (Cmd+comma on macOS): in the main window it opens the Appearance window, or
/// brings it to the front; in the Appearance window it closes it.
pub fn is_open_key(ev: &KeyEvent) -> bool {
    let m = ev.mods;
    ev.is_command(',') && !m.shift && !m.alt && !(cfg!(target_os = "macos") && m.ctrl)
}

/// The sidebar foot's "Appearance", before "Quit" and drawn as it is: opens the Appearance
/// window, or brings it to the front ([`open`]).
pub fn button(kit: &Kit) -> El {
    Button::new("Appearance")
        .variant(ButtonVariant::GhostMuted)
        .control_size(ControlSize::Small)
        .help("Appearance (Ctrl+,)")
        .on_press_tx(open)
        .build(kit)
        .key("mr-appearance-open")
}

/// The main window's "Appearance" and Ctrl+comma: when the screen is not open yet it opens, with
/// the theme the window wears on the side shown chosen ([`Appearance::open_screen`]) and the
/// font lists shut; then the Appearance window shows, made if it is not yet, draws the screen
/// and is asked to come to the front (`WindowHandle::open`: no second request for focus; on
/// Wayland a window already shown may only be marked urgent). The first time in a run, the
/// window reads the fonts the computer has ([`appearance_window::read_fonts`]). The main window
/// takes its new look at once, as it does for every change the screen makes to it.
///
/// A window shown again after being shut counts as having the keyboard: on Wayland it is a new
/// window that Rune still holds focused when it was shut with the keyboard, so no focus change
/// may come for it; one that does come changes nothing. A window already open is left as its
/// own focus changes say.
pub fn open(ui: &mut Ui, tx: &mut Tx) {
    tx.instant();
    let shown_again = ui.appearance.screen.is_none();
    if shown_again {
        Appearance::open_screen(ui, ui.system_dark.get());
        ui.appearance_window
            .send(appearance_window::shut_font_lists);
    }
    ui.appearance_window.read_fonts();
    ui.redraw_appearance_window();
    ui.appearance_window.open();
    if shown_again {
        glue::appearance_focus_changed(ui, true);
    }
}

/// The two looks the screen is drawn in. Everything is drawn in the window's own, `own`, which
/// can always be read ([`appearance_window::own_look`]); what shows the chosen theme reads
/// `chosen`, the look the main window wears: the swatches, the values of the colours' texts,
/// the colour the picker shows and "Hard to read".
#[derive(Clone, Copy)]
pub struct Looks<'a> {
    pub own: &'a Look,
    pub chosen: &'a Look,
}

/// What every handler of the screen does first: what it changes lands at once, nothing slides
/// or fades, and the main window is woken to draw it in its next frame
/// ([`appearance_window::Link::wake`]), which comes after the handler has ended.
fn instant(window: &AppearanceWindow, tx: &mut Tx) {
    tx.instant();
    window.main.wake();
}

/// The way back (Ctrl+Shift+0) in the Appearance window: what it does in the main window with
/// the screen open ([`Appearance::back_to_built_in`]), at once, and the main window is woken to
/// wear it.
pub fn way_back(window: &mut AppearanceWindow, tx: &mut Tx) {
    instant(window, tx);
    Appearance::back_to_built_in(window, window.system_dark.get());
}

/// Shuts the screen as closing its window does, in either window's state: a name and a colour
/// being typed are kept, as leaving their field keeps them, what waits is written, and the main
/// window wears the themes in use again, at once. False, doing nothing, when it is
/// shut already: what each way of closing does after this runs once.
pub fn shut(host: &mut impl Host, tx: &mut Tx) -> bool {
    if host.appearance().screen.is_none() {
        return false;
    }
    tx.instant();
    Appearance::close_screen(host);
    true
}

/// Escape while the screen is open: a colour being typed is put back as it was, else the colour
/// picker shuts, keeping what it set, else a name being typed is dropped, else the window
/// closes ([`close`]). An open list and the question about deleting take their own Escape
/// first, and so do the fields when they have the keyboard. False when Escape is not taken here.
pub fn escape(window: &mut AppearanceWindow, tx: &mut Tx) -> bool {
    let Some(screen) = &window.appearance.screen else {
        return false;
    };
    instant(window, tx);
    if screen.typing.is_some() {
        Appearance::end_typing(window, false);
    } else if screen.picker.is_some() {
        window.appearance.close_picker();
    } else if screen.renaming.is_some() {
        Appearance::end_rename(window, false);
    } else {
        close(window, tx);
    }
    true
}

/// Shuts the screen as closing the window does ([`appearance_window::closing`]), and the window
/// hides. The `on_close` that the window's close runs then finds nothing to close: the work is
/// done once.
pub fn close(window: &mut AppearanceWindow, tx: &mut Tx) {
    appearance_window::closing(window, tx);
    tx.close_window();
}

/// The screen: the window's root, keyed [`ROOT`], filling the window, its content scrolling and
/// its rows as wide as the window, and while a font list is open its watch ([`lists_watch`]);
/// then its pickers' lists, the question about deleting and the colour picker into `layer`,
/// over it. With the screen shut, the root alone. It is drawn in
/// the window's own look, but for what shows the chosen theme ([`Looks`]). It reads no file:
/// the folder is read as the screen opens.
pub fn screen(
    window: &AppearanceWindow,
    cx: &mut Cx<AppearanceWindow>,
    looks: Looks,
    layer: &mut Vec<El>,
) -> El {
    let kit: &Kit = looks.own;
    let c = &kit.c;
    let root = el()
        .key(ROOT)
        .w_full()
        .h_full()
        .fill(c.layer_01)
        // Takes the presses on its plain parts, so they reach nothing under it; one shuts the
        // colour picker.
        .on_press_tx(|window: &mut AppearanceWindow, tx: &mut Tx| {
            instant(window, tx);
            window.appearance.close_picker();
        })
        // After the press handler, which would make it a button.
        .role("group")
        .label("Appearance");
    let appearance = &window.appearance;
    let Some(screen) = &appearance.screen else {
        return root;
    };
    let width = cx
        .layout_size(ROOT)
        .map_or(appearance_window::SIZE.0, |[w, _]| w);
    let control = (width - 2.0 * PAD - LABEL_WIDTH - GAP).max(MIN_CONTROL);
    let dark = appearance.settings.dark_now(cx.system_dark());
    let names = Names::of(appearance);
    let mut lists = Vec::new();
    let mut font_lists = Vec::new();
    let light = side(
        appearance,
        screen,
        &names,
        Base::Light,
        control,
        kit,
        &mut lists,
    );
    let dark_side = side(
        appearance,
        screen,
        &names,
        Base::Dark,
        control,
        kit,
        &mut lists,
    );
    let top = col()
        .key("mr-appearance-top")
        .w_full()
        .gap(8.0)
        .child(labelled(
            "mr-appearance-mode-line",
            "Mode",
            mode(appearance, control, kit),
            kit,
        ))
        .child(light)
        .child(dark_side);
    let content = col()
        .w_full()
        .gap(20.0)
        .padding(PAD)
        .children(head(appearance, screen, dark, kit))
        .child(top)
        .child(themes(appearance, screen, &names, kit))
        .child(fonts(window, control, kit, &mut font_lists))
        .child(colors::rows(window, looks))
        .children(screen.reveal.clone().map(reveal))
        // Once the screen is where it was asked to be, a scroll shuts the colour picker.
        .children(
            screen
                .picker
                .filter(|_| screen.reveal.is_none())
                .map(picker::watch),
        );
    let scroll = col()
        .key("mr-appearance-scroll")
        .w_full()
        .h_full()
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(content);
    let mut question = Vec::new();
    delete_question(appearance, screen, kit, &mut question);
    // The kit's lists and question shut without a `Tx` on a press outside them and on Escape:
    // they go at once all the same.
    let at_once = |overlay: El| overlay.transition(Transition::none());
    layer.extend(lists.into_iter().chain(question).map(at_once));
    // The font lists open, filter, light a row and shut without a `Tx` too: everything in them
    // comes, goes and changes colour at once all the same.
    let held = |overlay: El| at_once(overlay).instant_changes().motion(Spring::NONE);
    layer.extend(font_lists.into_iter().map(held));
    picker::picker(window, cx, looks, layer);
    root.child(scroll).children(lists_watch(window))
}

/// While the screen is to bring the element keyed `key` into view ([`Screen::reveal`]): an empty
/// element that, once it is laid out, scrolls the screen so that element's top is
/// [`REVEAL_AT`] under the screen's top, or as near as the screen's ends allow, at once.
fn reveal(key: String) -> El {
    el().key("mr-appearance-reveal")
        .absolute(0.0, 0.0)
        .size(0.0, 0.0)
        .on_layout_tx(move |window: &mut AppearanceWindow, _, tx: &mut Tx| {
            instant(window, tx);
            tx.scroll_key_to(key.clone(), REVEAL_AT);
            if let Some(screen) = &mut window.appearance.screen {
                screen.reveal = None;
            }
        })
}

/// The screen's first line, while the theme the windows show is not the one in use on the side
/// shown: which one they show, and which is in use.
fn head(appearance: &Appearance, screen: &Screen, dark: bool, kit: &Kit) -> Option<El> {
    let in_use = appearance.in_use(dark);
    if screen.selected == in_use {
        return None;
    }
    let shown = name_of(appearance, &screen.selected);
    let used = name_of(appearance, &in_use);
    let showing = text(format!("Showing {shown}. In use: {used}."))
        .key("mr-appearance-showing")
        .font(kit.ty.ui)
        .color(kit.c.text_muted)
        .wrap()
        .w_full();
    Some(col().key("mr-appearance-head").w_full().child(showing))
}

/// A line of the top, keyed `key`: `words`, muted, then `control`.
fn labelled(key: &str, words: &str, control: El, kit: &Kit) -> El {
    row()
        .key(key.to_string())
        .w_full()
        .gap(GAP)
        .items_center()
        .child(
            text(words.to_string())
                .font(kit.ty.ui)
                .color(kit.c.text_muted)
                .w(LABEL_WIDTH),
        )
        .child(control)
}

/// The mode: the system's side, or always light, or always dark.
fn mode(appearance: &Appearance, control: f32, kit: &Kit) -> El {
    let labels = MODES.map(|(_, label)| label);
    let at = MODES
        .iter()
        .position(|(mode, _)| *mode == appearance.settings.mode);
    SegmentedControl::new(&labels, at)
        .label("Mode")
        .width(Some(control))
        .on_pick(|window: &mut AppearanceWindow, i: usize, tx: &mut Tx| {
            if let Some(&(mode, _)) = MODES.get(i) {
                pick_mode(window, tx, mode);
            }
        })
        .build(kit)
        .key("mr-appearance-mode")
}

/// Sets the mode. When it changes the side shown, the list chooses the theme the main window
/// wears on that side, so it takes it at once; else the list keeps its choice.
fn pick_mode(window: &mut AppearanceWindow, tx: &mut Tx, mode: Mode) {
    begin(window, tx);
    let settings = &window.appearance.settings;
    if settings.mode == mode {
        return;
    }
    let system_dark = window.system_dark.get();
    let was_dark = settings.dark_now(system_dark);
    Appearance::set_mode(window, mode);
    let appearance = &window.appearance;
    let dark = appearance.settings.dark_now(system_dark);
    if dark != was_dark {
        let worn = appearance.worn(dark);
        choose_quietly(window, tx, worn);
    }
}

/// "When light" or "When dark", by `base`: the picker of the theme in use on that side, of the
/// built-in themes of that base (Slate then Dark, or Light) and the user's themes of that base,
/// `control` wide. Its list goes into `lists`.
fn side(
    appearance: &Appearance,
    screen: &Screen,
    names: &Names,
    base: Base,
    control: f32,
    kit: &Kit,
    lists: &mut Vec<El>,
) -> El {
    let (words, key) = match base {
        Base::Light => ("When light", "mr-appearance-light"),
        Base::Dark => ("When dark", "mr-appearance-dark"),
    };
    let mut offered: Vec<(Choice, String)> = BuiltIn::ALL
        .into_iter()
        .filter(|built_in| built_in.base() == base)
        .map(|built_in| (Choice::BuiltIn(built_in), built_in.name().to_owned()))
        .collect();
    for stored in &appearance.themes {
        if stored.theme.base() == base {
            offered.push((Choice::User(stored.stem.clone()), names.label(stored)));
        }
    }
    let labels: Vec<&str> = offered.iter().map(|(_, label)| label.as_str()).collect();
    let in_use = appearance.in_use(base == Base::Dark);
    let current = offered
        .iter()
        .find(|(choice, _)| *choice == in_use)
        .map(|(_, label)| label.as_str());
    let select = Select::new(key, &labels)
        .label(words)
        .appearance(SelectAppearance::Field)
        .width(control)
        .current(current)
        .open(screen.side_list == Some(base))
        .on_close(close_list)
        .on_choose(
            move |window: &mut AppearanceWindow, label: &str, tx: &mut Tx| {
                begin(window, tx);
                close_list(window);
                let chosen = offered.iter().find(|(_, offered)| offered == label);
                if let Some((choice, _)) = chosen {
                    Appearance::use_theme(window, choice);
                }
            },
        )
        .build(kit, lists)
        // Its list shuts without a `Tx` on Escape and a press outside: the field's colour
        // changes at once all the same.
        .motion(Spring::NONE)
        // The field's press, as the kit's `on_toggle` would give it, with a `Tx`.
        .on_press_tx(move |window: &mut AppearanceWindow, tx: &mut Tx| {
            begin(window, tx);
            if let Some(screen) = &mut window.appearance.screen {
                let open = screen.side_list == Some(base);
                screen.side_list = (!open).then_some(base);
            }
        });
    labelled(&format!("{key}-line"), words, select, kit)
}

/// Shuts the open picker's list.
fn close_list(window: &mut AppearanceWindow) {
    if let Some(screen) = &mut window.appearance.screen {
        screen.side_list = None;
    }
}

/// "Themes": the built-in ones, then the user's, the chosen one filled; under them the buttons
/// for the chosen one, then Import, then what went wrong.
fn themes(appearance: &Appearance, screen: &Screen, names: &Names, kit: &Kit) -> El {
    let c = &kit.c;
    let used = [appearance.in_use(true), appearance.in_use(false)];
    let mut list = col().key("mr-appearance-themes").w_full().gap(2.0);
    for built_in in BuiltIn::ALL {
        let choice = Choice::BuiltIn(built_in);
        let row = Row {
            key: format!("mr-theme-row-{}", built_in.id()),
            name: built_in.name(),
            quiet: vec!["Built in".to_owned()],
            in_use: used.contains(&choice),
            choice,
        };
        list = list.child(row.build(screen, kit));
    }
    for stored in &appearance.themes {
        let choice = Choice::User(stored.stem.clone());
        let mut quiet: Vec<String> = stored
            .theme
            .author()
            .map(str::to_owned)
            .into_iter()
            .collect();
        if names.shared(stored) {
            quiet.push(format!("{}.json", stored.stem));
        }
        let row = Row {
            key: format!("mr-theme-row-{}", stored.stem),
            name: stored.theme.name(),
            quiet,
            in_use: used.contains(&choice),
            choice,
        };
        list = list.child(row.build(screen, kit));
    }
    let import = Button::new("Import")
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .on_press_tx(import)
        .build(kit)
        .key("mr-theme-import");
    let problem = appearance.problem.as_ref().map(|problem| {
        text(problem.clone())
            .key("mr-appearance-problem")
            .font(kit.ty.small)
            .color(c.danger.fg)
            .wrap()
            .w_full()
    });
    let left_out = (appearance.left_out > 0).then(|| {
        let said = match appearance.left_out {
            1 => "1 more file in the themes folder was not read.".to_owned(),
            n => format!("{n} more files in the themes folder were not read."),
        };
        text(said)
            .key("mr-appearance-left-out")
            .font(kit.ty.small)
            .color(c.danger.fg)
            .wrap()
            .w_full()
    });
    col()
        .key("mr-appearance-list")
        .w_full()
        .gap(8.0)
        .child(
            text("Themes")
                .key("mr-appearance-themes-heading")
                .role("heading")
                .font(kit.ty.small_medium)
                .color(c.text_muted),
        )
        .child(list)
        .child(buttons(appearance, screen, kit))
        .child(row().w_full().child(import))
        .children(problem)
        .children(left_out)
}

/// A row of the themes list.
struct Row<'a> {
    key: String,
    name: &'a str,
    /// What is said after the name in the quieter text.
    quiet: Vec<String>,
    /// It is the theme of a side.
    in_use: bool,
    choice: Choice,
}

impl Row<'_> {
    /// The row: its name, or the field its name is typed in while it is renamed, what is said
    /// after the name, and "In use" at its end. A press chooses it; the chosen one is filled as
    /// the sidebar's selected row is.
    fn build(self, screen: &Screen, kit: &Kit) -> El {
        let c = &kit.c;
        let chosen = screen.selected == self.choice;
        let renaming = screen.renaming.as_ref().filter(|_| chosen);
        let name = match renaming {
            Some(edit) => name_field(edit, kit),
            None => text(self.name.to_owned())
                .key("mr-theme-label")
                .font(kit.ty.ui)
                .color(c.text_base)
                .truncate()
                .shrink()
                .min_w(0.0),
        };
        let quiet = (!self.quiet.is_empty()).then(|| {
            text(self.quiet.join(" · "))
                .key("mr-theme-quiet")
                .font(kit.ty.small)
                .color(c.text_muted)
                .truncate()
                .shrink()
                .min_w(0.0)
        });
        let in_use = self.in_use.then(|| {
            text("In use")
                .key("mr-theme-in-use")
                .font(kit.ty.small)
                .color(c.text_muted)
        });
        let mut row = row()
            .key(self.key)
            .w_full()
            .h(theme::grown(kit, 30.0))
            .px(8.0)
            .gap(8.0)
            .center_y()
            .radius(kit.radius.md)
            .child(name)
            .children(quiet)
            .child(el().grow(1.0))
            .children(in_use);
        if renaming.is_none() {
            let choice = self.choice;
            row = kit
                .interactive(row)
                .focusable(true)
                .label(self.name.to_owned())
                .checked(chosen)
                .on_press_tx(move |window: &mut AppearanceWindow, tx: &mut Tx| {
                    choose(window, tx, choice.clone())
                });
        }
        if chosen {
            row = row.fill(c.pressed);
        }
        row
    }
}

/// The field the chosen theme's new name is typed in: Return keeps it, Escape drops it.
fn name_field(edit: &TextEdit, kit: &Kit) -> El {
    let c = &kit.c;
    text_input(edit, kit.ty.ui)
        .single_line()
        .key("mr-theme-name")
        .label("Theme name")
        .focus_selected(true)
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .color(c.text_base)
        .caret(c.text_base, kit.selection())
        .on_edit(|window: &mut AppearanceWindow| window.appearance.name_edit())
        .on_submit(|window: &mut AppearanceWindow, tx: &mut Tx| begin(window, tx))
        .on_input_key(
            |window: &mut AppearanceWindow, ev: &KeyEvent, tx: &mut Tx| {
                if ev.key != Key::Escape {
                    return false;
                }
                instant(window, tx);
                Appearance::end_rename(window, false);
                true
            },
        )
}

/// The buttons for the chosen theme: "Clone"; "Rename" and "Delete" for a user's; "Export"; and
/// "Use this theme", drawn strong, while it is not in use.
fn buttons(appearance: &Appearance, screen: &Screen, kit: &Kit) -> El {
    let selected = &screen.selected;
    let users = matches!(selected, Choice::User(_));
    let in_use = appearance.in_use(appearance.base_of(selected) == Base::Dark) == *selected;
    let button = |words: &str, key: &str, act: fn(&mut AppearanceWindow, &mut Tx)| {
        Button::new(words)
            .control_size(ControlSize::Small)
            .on_press_tx(act)
            .build(kit)
            .key(key.to_string())
    };
    let use_this = (!in_use).then(|| {
        Button::new("Use this theme")
            .variant(ButtonVariant::Contrast)
            .control_size(ControlSize::Small)
            .on_press_tx(use_this)
            .build(kit)
            .key("mr-theme-use")
    });
    row()
        .key("mr-appearance-buttons")
        .w_full()
        .gap(8.0)
        .flex_wrap()
        .child(button("Clone", "mr-theme-clone", clone))
        .children(users.then(|| button("Rename", "mr-theme-rename", rename)))
        .child(button("Export", "mr-theme-export", export))
        .children(users.then(|| button("Delete", "mr-theme-delete", ask_delete)))
        .children(use_this)
}

/// The question whether to delete the chosen theme, while it shows: the kit's dialog, as the
/// question whether to quit is drawn, with "Cancel", which Return presses, and "Delete". Escape,
/// a press outside, its close button and "Cancel" put it away.
fn delete_question(appearance: &Appearance, screen: &Screen, kit: &Kit, layer: &mut Vec<El>) {
    if !screen.delete_ask {
        return;
    }
    let name = name_of(appearance, &screen.selected);
    let said = text("Its file is removed. This cannot be undone.")
        .key("mr-appearance-delete-words")
        .font(kit.ty.ui)
        .color(kit.c.text_muted)
        .wrap()
        .w_full()
        .px(16.0)
        .mt(-8.0)
        .pb(16.0);
    let cancel = Button::new("Cancel")
        .on_press_tx(|window: &mut AppearanceWindow, tx: &mut Tx| {
            instant(window, tx);
            cancel_delete(window);
        })
        .build(kit)
        .key("mr-appearance-delete-cancel")
        .default_button();
    let delete = Button::new("Delete")
        .variant(ButtonVariant::Danger)
        .on_press_tx(delete_chosen)
        .build(kit)
        .key("mr-appearance-delete-yes");
    let buttons = row()
        .key("mr-appearance-delete-buttons")
        .w_full()
        .justify_end()
        .gap(8.0)
        .px(16.0)
        .pb(16.0)
        .child(cancel)
        .child(delete);
    Dialog::new(
        "mr-appearance-delete",
        format!("Delete the theme “{name}”?"),
    )
    .child(said)
    .child(buttons)
    .fit()
    .open(true)
    .on_close(cancel_delete)
    .build(kit, layer);
}

/// What every action of the screen does first: a name and a colour being typed are kept, the
/// colour picker shuts, and the line that said what went wrong goes, unless it says a
/// failed write that is still so. What the action changes lands at once: nothing slides or
/// fades.
fn begin(window: &mut AppearanceWindow, tx: &mut Tx) {
    instant(window, tx);
    Appearance::end_rename(window, true);
    Appearance::end_typing(window, true);
    window.appearance.close_picker();
    window.appearance.clear_problem();
}

/// Chooses `choice` in the list, as a press on its row does.
fn choose(window: &mut AppearanceWindow, tx: &mut Tx, choice: Choice) {
    begin(window, tx);
    choose_quietly(window, tx, choice);
}

/// Chooses `choice` in the list, and nothing else: the main window wears it at once. What was tied
/// to the theme chosen before ends first ([`Appearance::choose`]): a colour being typed is kept,
/// a name being typed is dropped, and the colour picker, the question about deleting and an
/// open list shut.
fn choose_quietly(window: &mut AppearanceWindow, tx: &mut Tx, choice: Choice) {
    instant(window, tx);
    Appearance::choose(window, choice, false);
}

/// The theme chosen in the list, while the screen is open.
fn chosen(window: &AppearanceWindow) -> Option<Choice> {
    let screen = window.appearance.screen.as_ref()?;
    Some(screen.selected.clone())
}

/// "Clone": a copy of the chosen theme, chosen in its place.
fn clone(window: &mut AppearanceWindow, tx: &mut Tx) {
    begin(window, tx);
    let Some(of) = chosen(window) else {
        return;
    };
    let copy = Appearance::clone_theme(window, &of);
    choose_quietly(window, tx, copy);
}

/// "Rename": the chosen theme's name becomes a field, its whole name selected.
fn rename(window: &mut AppearanceWindow, tx: &mut Tx) {
    begin(window, tx);
    let Some(choice) = chosen(window) else {
        return;
    };
    let Some(theme) = window.appearance.theme(&choice) else {
        return;
    };
    let mut edit = TextEdit::new(theme.name());
    edit.anchor = 0;
    edit.focused = true;
    if let Some(screen) = &mut window.appearance.screen {
        screen.renaming = Some(edit);
    }
}

/// "Delete": asks first.
fn ask_delete(window: &mut AppearanceWindow, tx: &mut Tx) {
    begin(window, tx);
    if let Some(screen) = &mut window.appearance.screen {
        screen.delete_ask = true;
    }
}

/// Puts the question about deleting away; nothing is deleted.
fn cancel_delete(window: &mut AppearanceWindow) {
    if let Some(screen) = &mut window.appearance.screen {
        screen.delete_ask = false;
    }
}

/// "Delete" in the question: the chosen theme goes, its file with it, and the default built-in
/// theme of its base is chosen, Slate for a dark one. When its file cannot be removed it stays
/// chosen, and the line says why.
fn delete_chosen(window: &mut AppearanceWindow, tx: &mut Tx) {
    cancel_delete(window);
    begin(window, tx);
    let Some(choice) = chosen(window) else {
        return;
    };
    let Choice::User(stem) = &choice else {
        return;
    };
    let base = window.appearance.base_of(&choice);
    Appearance::delete(window, stem);
    if window.appearance.theme(&choice).is_none() {
        choose_quietly(window, tx, Choice::BuiltIn(BuiltIn::default_for(base)));
    }
}

/// "Use this theme": the chosen theme becomes the theme of its side.
fn use_this(window: &mut AppearanceWindow, tx: &mut Tx) {
    begin(window, tx);
    if let Some(choice) = chosen(window) {
        Appearance::use_theme(window, &choice);
    }
}

/// "Import": the desktop's file dialog, for a theme file to copy into the themes; the theme
/// imported is chosen. When it cannot be, the line says why.
fn import(window: &mut AppearanceWindow, tx: &mut Tx) {
    begin(window, tx);
    let options = FileDialogOptions {
        title: "Import a theme".into(),
        ..FileDialogOptions::default()
    }
    .filter("Theme", &["json"]);
    tx.open_file(
        options,
        |window: &mut AppearanceWindow, result: FileDialogResult, tx: &mut Tx| {
            instant(window, tx);
            let imported = match result {
                Ok(Some(file)) => Appearance::import(window, &file),
                Ok(None) => return,
                Err(error) => Err(dialog_failed(&error)),
            };
            match imported {
                Ok(choice) => choose_quietly(window, tx, choice),
                Err(problem) => window.appearance.problem = Some(problem),
            }
        },
    );
}

/// "Export": the desktop's file dialog, for where to write the chosen theme, named for its file
/// (`slate.json`, `dark.json` and `light.json` for the built-in ones). When it cannot be, the
/// line says why.
fn export(window: &mut AppearanceWindow, tx: &mut Tx) {
    begin(window, tx);
    let Some(of) = chosen(window) else {
        return;
    };
    let stem = match &of {
        Choice::BuiltIn(built_in) => built_in.id(),
        Choice::User(stem) => stem,
    };
    let options = FileDialogOptions {
        title: "Export theme".into(),
        file_name: Some(format!("{stem}.json")),
        ..FileDialogOptions::default()
    };
    tx.save_file(
        options,
        move |window: &mut AppearanceWindow, result: FileDialogResult, tx: &mut Tx| {
            instant(window, tx);
            let exported = match result {
                Ok(Some(file)) => Appearance::export(window, &of, &file),
                Ok(None) => return,
                Err(error) => Err(dialog_failed(&error)),
            };
            if let Err(problem) = exported {
                window.appearance.problem = Some(problem);
            }
        },
    );
}

/// What the line says when the file dialog could not be opened.
fn dialog_failed(error: &impl std::fmt::Display) -> String {
    format!("The file dialog could not be opened: {error}")
}

/// "Text", under the themes and above the colours: the box of the text's font and the box of
/// the code's, each showing its setting, or "Default" for the app's own font, and opening a list
/// of the fonts the computer has ([`font_list`]), which goes into `lists`; then the text size.
/// Fonts and size are the app's, not a theme's: they show the same whatever theme is chosen.
/// An open list ends the rest as it opens ([`lists_watch`]).
fn fonts(window: &AppearanceWindow, control: f32, kit: &Kit, lists: &mut Vec<El>) -> El {
    let c = &kit.c;
    let appearance = &window.appearance;
    col()
        .key("mr-appearance-text")
        .w_full()
        .gap(8.0)
        .child(
            text("Text")
                .key("mr-appearance-text-heading")
                .role("heading")
                .font(kit.ty.small_medium)
                .color(c.text_muted),
        )
        .child(labelled(
            "mr-font-text-line",
            "Text font",
            font_list(window, Font::Text, control, kit, lists),
            kit,
        ))
        .child(labelled(
            "mr-font-code-line",
            "Code font",
            font_list(window, Font::Code, control, kit, lists),
            kit,
        ))
        .child(labelled(
            "mr-text-size-line",
            "Text size",
            text_size(appearance, control, kit),
            kit,
        ))
}

/// While a font list is open: an empty element that, once it is laid out, ends what is going on
/// as every action does ([`begin`]): a name or a colour being typed is kept, the colour picker
/// shuts. So the list opened is the only thing live. The kit opens a list without any of the
/// screen's code. It acts once, as a list opens: it is keyed by which lists are open, so each
/// opening makes a new one, and it sits at the window's corner outside what scrolls, so it is
/// never laid out again where it is. What begins while the list is open, a colour typed after
/// a Tab from its search, goes on.
fn lists_watch(window: &AppearanceWindow) -> Option<El> {
    let open = Font::ALL.map(|font| window.font_list(font).is_open());
    if !open.contains(&true) {
        return None;
    }
    let [text, code] = open.map(u8::from);
    let watch = el()
        .key(format!("mr-font-watch-{text}{code}"))
        .absolute(0.0, 0.0)
        .size(0.0, 0.0)
        // It goes with its list, at once, as everything in the window does.
        .transition(Transition::none())
        .on_layout_tx(|window: &mut AppearanceWindow, _, tx: &mut Tx| begin(window, tx));
    Some(watch)
}

/// The size of the main window's text: one of five whole sizes. Choosing one ends what is typed
/// and shuts the colour picker, as every action does; the main window is in the new size in its
/// next frame, and the Appearance window stays at 13 points.
fn text_size(appearance: &Appearance, control: f32, kit: &Kit) -> El {
    let labels = SIZES.map(|(_, label)| label);
    let at = SIZES
        .iter()
        .position(|(size, _)| *size == appearance.text_size());
    SegmentedControl::new(&labels, at)
        .label("Text size")
        .width(Some(control))
        .on_pick(|window: &mut AppearanceWindow, i: usize, tx: &mut Tx| {
            if let Some(&(size, _)) = SIZES.get(i) {
                begin(window, tx);
                Appearance::set_text_size(window, size);
            }
        })
        .build(kit)
        .key("mr-text-size")
}

#[cfg(test)]
thread_local! {
    /// How many options each build of a font box handed the kit, in order: what a test counts.
    static HANDED: std::cell::RefCell<Vec<(Font, usize)>> = const {
        std::cell::RefCell::new(Vec::new())
    };
}

/// The box of `font`, `control` wide, showing the font in use or "Default", and its list, which
/// goes into `lists`: "Default" first, then the font in use when the fonts the computer has
/// lack it or are not known yet, then those fonts ([`font_options`]); a search over them on top,
/// which says "Reading the fonts…" while they are read. Choosing one sets it ([`choose_font`]).
fn font_list(
    window: &AppearanceWindow,
    font: Font,
    control: f32,
    kit: &Kit,
    lists: &mut Vec<El>,
) -> El {
    let (key, words) = match font {
        Font::Text => ("mr-font-text", "Text font"),
        Font::Code => ("mr-font-code", "Code font"),
    };
    let in_use = window.appearance.font(font);
    let (search, empty) = match &window.fonts {
        Fonts::Known(_) => ("Search fonts", "No font of that name"),
        Fonts::NotAsked | Fonts::Reading => ("Reading the fonts…", "Reading the fonts…"),
    };
    let options = font_options(window, font);
    #[cfg(test)]
    HANDED.with_borrow_mut(|handed| handed.push((font, options.len())));
    let current = in_use.map(option_id).unwrap_or_default();
    // The box as the kit makes it, `control` wide, while the list under it is no wider than
    // the kit draws a popover: its rows stay on it.
    let field = Select::new::<&str>(format!("{key}-value"), &[])
        .current(Some(in_use.unwrap_or("Default")))
        .label(words)
        .appearance(SelectAppearance::Field)
        .width(control)
        .trigger(kit);
    Combobox::new(
        key,
        window.font_list(font),
        &options,
        move |window: &mut AppearanceWindow| window.font_list_mut(font),
    )
    .label(words)
    .current(Some(&current))
    .trigger(field)
    .search_placeholder(search)
    .empty_message(empty)
    .width(control.min(LIST_WIDTH))
    .on_choose(
        move |window: &mut AppearanceWindow, id: &str, tx: &mut Tx| {
            // The first is "Default": no font.
            let chosen = options.iter().skip(1).find(|option| option.id == id);
            let name = chosen.map(|option| option.label.clone());
            choose_font(window, font, name, tx);
        },
    )
    .build(kit, lists)
}

/// The options of the list of `font`: "Default", then the font in use when the fonts the
/// computer has lack it or are not known yet, then those fonts. While the list is shut, only
/// "Default" and the font in use: the kit reads no other option of a shut box, and the whole
/// list of a few thousand fonts is not made again on every run of the view.
fn font_options(window: &AppearanceWindow, font: Font) -> Vec<ComboboxOption> {
    let in_use = window.appearance.font(font);
    let option = |name: &str| ComboboxOption::new(option_id(name), name);
    let mut options = vec![ComboboxOption::new("", "Default")];
    if !window.font_list(font).is_open() {
        options.extend(in_use.map(option));
        return options;
    }
    let known: &[String] = match &window.fonts {
        Fonts::Known(names) => names,
        Fonts::NotAsked | Fonts::Reading => &[],
    };
    let lacked = in_use.filter(|name| !known.iter().any(|known| known == name));
    options.reserve(known.len() + 1);
    options.extend(lacked.map(option));
    options.extend(known.iter().map(|name| option(name)));
    options
}

/// The id of the option of the font `name` in a font list, which the kit makes part of the key
/// of its row (`{key}-option-{id}`): the name, with each `/`, which would split a key's path,
/// and each `%`, which marks what stands for one, written as `%2F` and `%25`, so no two names
/// have one id.
fn option_id(name: &str) -> String {
    name.replace('%', "%25").replace('/', "%2F")
}

/// `font` becomes `name`, None for "Default", as every action of the screen does a thing
/// ([`begin`]); the other font stays as it is. The settings are written and the fonts are
/// behind every window from the next frame ([`Appearance::set_fonts`]). The font in use chosen
/// again writes nothing.
fn choose_font(window: &mut AppearanceWindow, font: Font, name: Option<String>, tx: &mut Tx) {
    begin(window, tx);
    let mut chosen = Font::ALL.map(|font| window.appearance.font(font).map(str::to_owned));
    chosen[font as usize] = name;
    let [text, code] = chosen;
    Appearance::set_fonts(window, text, code, tx);
}

/// The name of the theme `choice` names, as the screen shows it.
fn name_of(appearance: &Appearance, choice: &Choice) -> String {
    match choice {
        Choice::BuiltIn(built_in) => built_in.name().to_owned(),
        Choice::User(stem) => appearance
            .theme(choice)
            .map_or_else(|| stem.clone(), |theme| theme.name().to_owned()),
    }
}

/// How many themes have each name, in any case, the built-in ones with them: counted once for
/// each frame, so the screen stays cheap with many themes.
struct Names(HashMap<String, usize>);

impl Names {
    fn of(appearance: &Appearance) -> Names {
        let mut counts = HashMap::new();
        let built_in = BuiltIn::ALL
            .into_iter()
            .map(|built_in| -> &str { built_in.name() });
        let users = appearance.themes.iter().map(|stored| stored.theme.name());
        for name in built_in.chain(users) {
            *counts.entry(name.to_lowercase()).or_insert(0) += 1;
        }
        Names(counts)
    }

    /// Whether another theme has the name of `stored`.
    fn shared(&self, stored: &Stored) -> bool {
        let name = stored.theme.name().to_lowercase();
        self.0.get(&name).is_some_and(|&n| n > 1)
    }

    /// The name of `stored` in a picker: with its file's name after it when another theme has
    /// that name, so no two are the same.
    fn label(&self, stored: &Stored) -> String {
        let name = stored.theme.name();
        if self.shared(stored) {
            format!("{name} ({}.json)", stored.stem)
        } else {
            name.to_owned()
        }
    }
}

#[cfg(test)]
mod tests;
