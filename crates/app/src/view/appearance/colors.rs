//! The colours of the theme chosen in the Appearance screen, under the themes: for each group
//! of elements a theme can colour its heading, then a row for each of its elements with what the
//! window draws for it now, set or not, and for a user's theme the field its colour is typed in,
//! the swatch that opens its colour picker ([`picker`]) and a button that takes the colour out.

use mr_core::theme::Theme;
use mr_core::theme::color::Rgba;
use mr_core::theme::keys::{Group, Key};
use rune::{El, Key as KeyName, KeyEvent, TextEdit, Tx, col, el, row, text, text_input};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};

use super::{Looks, begin, instant, name_of, picker};
use crate::appearance::{Appearance, Choice};
use crate::appearance_window::AppearanceWindow;
use crate::theme;

/// The contrast under which writing is marked "Hard to read".
const HARD_TO_READ: f32 = 3.0;

/// How wide the colour's text is drawn in `kit`: room for `#rrggbbaa`.
fn hex_width(kit: &Kit) -> f32 {
    theme::grown(kit, 84.0)
}

/// The size of a swatch, a side.
const SWATCH: f32 = 20.0;

/// The colours of the theme chosen in the screen, drawn in the window's own look, each colour
/// read from the chosen theme's ([`Looks`]): a heading, what is to be known of the theme, and
/// the groups with their rows. Nothing is read from a file, and each colour is read from the
/// look once.
pub fn rows(window: &AppearanceWindow, looks: Looks) -> El {
    let appearance = &window.appearance;
    let Some(screen) = &appearance.screen else {
        return el();
    };
    let kit: &Kit = looks.own;
    let c = &kit.c;
    let theme = appearance.theme(&screen.selected);
    let name = name_of(appearance, &screen.selected);
    let typing = screen.typing.as_ref();
    let mut said = Vec::new();
    match theme {
        None => said.push(format!(
            "{name} is built in. Clone it to change its colours."
        )),
        Some(theme) => {
            if theme.newer() {
                said.push(
                    "This theme was made for a newer version. What this version knows is shown."
                        .to_owned(),
                );
            }
            let n = theme.skipped();
            if n > 0 {
                said.push(if n == 1 {
                    "1 value in this theme's file could not be read and takes its default."
                        .to_owned()
                } else {
                    format!(
                        "{n} values in this theme's file could not be read and take their defaults."
                    )
                });
            }
        }
    }
    let lines = said.into_iter().enumerate().map(|(i, words)| {
        text(words)
            .key(format!("mr-colors-said-{i}"))
            .font(kit.ty.small)
            .color(c.text_muted)
            .wrap()
            .w_full()
    });
    let mut colors = col()
        .key("mr-colors")
        .w_full()
        .gap(4.0)
        .child(
            text(format!("Colours of {name}"))
                .key("mr-colors-heading")
                .role("heading")
                .font(kit.ty.small_medium)
                .color(c.text_muted),
        )
        .children(lines);
    for (i, &group) in Group::ALL.iter().enumerate() {
        colors = colors.child(
            text(group.label())
                .key(format!("mr-colors-group-{i}"))
                .role("heading")
                .font(kit.ty.small_medium)
                .color(c.text_muted)
                .pt(8.0),
        );
        for &key in Key::ALL.iter().filter(|key| key.group() == group) {
            let typed = typing.filter(|(at, _)| *at == key).map(|(_, edit)| edit);
            let picking = screen.picker == Some(key);
            colors = colors.child(color_row(key, theme, typed, picking, looks));
        }
    }
    let lost = typing.is_some_and(|(_, edit)| !edit.focused);
    colors.children(lost.then(typing_lost))
}

/// The row of `key`: its label, "Hard to read" when its writing is too close to what it is
/// written on, then for a key `theme` sets "Reset", its swatch, which opens the colour picker,
/// `picking` while it is open, and its colour as text, or the field it is typed in while
/// `typed`. Without a theme, a built-in one's, nothing changes. The row is drawn in the
/// window's own look, "Hard to read" with it; the swatch, the colour's value and whether
/// "Hard to read" shows are the chosen theme's.
fn color_row(
    key: Key,
    theme: Option<&Theme>,
    typed: Option<&TextEdit>,
    picking: bool,
    looks: Looks,
) -> El {
    let kit: &Kit = looks.own;
    let c = &kit.c;
    let id = key.id();
    let chosen = looks.chosen;
    let drawn = theme::drawn(chosen, key);
    // A ground the theme makes see-through is seen over the tile it lies in: `contrast` takes
    // the ground as opaque.
    let hard = key.written_on().is_some_and(|on| {
        let tile = theme::drawn(chosen, Key::TileBackground);
        let ground = theme::drawn(chosen, on).over(tile);
        drawn.contrast(ground) < HARD_TO_READ
    });
    let hard = hard.then(|| {
        text("Hard to read")
            .key("mr-color-hard")
            .font(kit.ty.small)
            .color(c.warning.fg)
    });
    let reset = theme.and_then(|theme| theme.get(key)).map(|_| {
        Button::new("Reset")
            .variant(ButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .help("Back to the default")
            .on_press_tx(move |window: &mut AppearanceWindow, tx: &mut Tx| {
                begin(window, tx);
                set(window, key, None);
            })
            .build(kit)
            .key(format!("mr-color-{id}-reset"))
    });
    let swatch = el()
        .key(format!("mr-color-{id}-swatch"))
        .size(SWATCH, SWATCH)
        .radius(kit.radius.sm)
        .fill(theme::color(drawn))
        .border(1.0, c.border_base);
    // A user's opens the colour picker under it, or shuts it.
    let swatch = match theme {
        Some(_) => swatch
            .focusable(true)
            .label(format!("Pick the colour of {}", key.label()))
            .expanded(picking)
            .on_press_tx(move |window: &mut AppearanceWindow, tx: &mut Tx| {
                picker::toggle(window, tx, key)
            }),
        None => swatch,
    };
    let hex_key = format!("mr-color-{id}-hex");
    let hex = match typed {
        Some(edit) => hex_field(edit, kit).key(hex_key),
        None => {
            let shown = drawn.to_hex();
            let hex = text(shown.clone())
                .key(hex_key)
                .font(kit.ty.mono)
                .color(c.text_base)
                .w(hex_width(kit));
            if theme.is_some() {
                hex.focusable(true)
                    .role("button")
                    .label(format!("{} {shown}", key.label()))
                    .on_press_tx(move |window: &mut AppearanceWindow, tx: &mut Tx| {
                        begin(window, tx);
                        Appearance::begin_typing(window, key, &shown);
                    })
            } else {
                hex
            }
        }
    };
    row()
        .key(format!("mr-color-{id}"))
        .w_full()
        .h(theme::grown(kit, 28.0))
        .gap(8.0)
        .center_y()
        .child(
            text(key.label())
                .key("mr-color-label")
                .font(kit.ty.ui)
                .color(c.text_base)
                .truncate()
                .shrink()
                .min_w(0.0),
        )
        .children(hard)
        .child(el().grow(1.0))
        .children(reset)
        .child(swatch)
        .child(hex)
}

/// The field a colour is typed in: each edit that makes a long colour of the text (`#rrggbb`,
/// `#rrggbbaa`) gives the theme that colour at once; Return ends the typing, the text deciding,
/// and Escape puts the theme back as it was.
fn hex_field(edit: &TextEdit, kit: &Kit) -> El {
    let c = &kit.c;
    text_input(edit, kit.ty.mono)
        .single_line()
        .label("Colour")
        .focus_selected(true)
        .w(hex_width(kit))
        .color(c.text_base)
        .caret(c.text_base, kit.selection())
        .on_edit(|window: &mut AppearanceWindow| window.appearance.color_edit())
        .on_input_change(|window: &mut AppearanceWindow, tx: &mut Tx| {
            instant(window, tx);
            Appearance::typed(window);
        })
        .on_submit(|window: &mut AppearanceWindow, tx: &mut Tx| {
            instant(window, tx);
            Appearance::end_typing(window, true);
        })
        .on_input_key(
            |window: &mut AppearanceWindow, ev: &KeyEvent, tx: &mut Tx| {
                if ev.key != KeyName::Escape {
                    return false;
                }
                instant(window, tx);
                Appearance::end_typing(window, false);
                true
            },
        )
}

/// While a colour is typed in a field that has lost the keyboard (a press elsewhere, Tab): an
/// empty element that ends the typing once it is laid out, keeping what was typed. Rune has no
/// focus-change callback, but it keeps the field's `TextEdit::focused` up to date, and the view
/// runs again when it changes.
fn typing_lost() -> El {
    el().key("mr-color-typing-lost")
        .absolute(0.0, 0.0)
        .size(0.0, 0.0)
        .on_layout_tx(|window: &mut AppearanceWindow, _, tx: &mut Tx| {
            instant(window, tx);
            Appearance::end_typing(window, true);
        })
}

/// Sets the colour of `key` in the theme chosen in the screen, a user's; None takes it out.
fn set(window: &mut AppearanceWindow, key: Key, colour: Option<Rgba>) {
    let Some(screen) = &window.appearance.screen else {
        return;
    };
    if let Choice::User(stem) = screen.selected.clone() {
        Appearance::set_color(window, &stem, key, colour);
    }
}

#[cfg(test)]
mod tests;
