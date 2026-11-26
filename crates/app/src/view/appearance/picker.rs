//! The colour picker of a row of the Appearance screen's colours, opened from the row's swatch
//! for a user's theme: under the swatch, a field of the hue's colours, white to the hue from
//! left to right and to black from top to bottom, with a ring where the colour is; under it a
//! bar of the hues with a mark at the hue; and the colour as text. A press or a drag in the
//! field or on the bar sets the colour at once, always solid, whatever the theme held for it (a
//! see-through colour is typed in the row's field); nothing of it springs or fades. It takes
//! the keyboard as it opens, and a scroll of the screen shuts it. The toolkit has no colour
//! picker and no slider: the field is two gradients laid over each other and the bar one, so
//! it is cheap to build on every frame. Rune blends in sRGB, as CSS does, so the gradients' few
//! stops give the colours of the hue, saturation and value.

use std::f32::consts::FRAC_PI_2;

use mr_core::theme::color::{Hsv, Rgba};
use mr_core::theme::keys::Key;
use rune::{
    Align, Color, Cx, Drag, El, Key as KeyName, KeyEvent, Side, Transition, Tx, col, el, text,
};
use rune_kit::{Kit, popover};

use super::{Looks, ROOT, begin, instant};
use crate::appearance::Appearance;
use crate::appearance_window::AppearanceWindow;
use crate::theme;

/// The size of the field, width by height.
pub const FIELD: (f32, f32) = (220.0, 140.0);

/// How high the bar of the hues is; it is as wide as the field.
const BAR: f32 = 16.0;

/// The size of the ring in the field, a side.
const RING: f32 = 12.0;

/// How wide the mark on the bar is; it stands out of the bar by this much above and below.
const MARK: f32 = 4.0;

/// How far under its swatch the picker is: clear of the swatch's row.
const GAP: f32 = 6.0;

/// How far inside the window Rune keeps an anchored overlay.
const MARGIN: f32 = 8.0;

/// The room around the picker's parts and between them.
const PAD: f32 = 12.0;
const SPACE: f32 = 8.0;

/// How high the picker is, drawn in `kit`: its field, its bar and its line of text, with the room
/// around and between them.
fn height(kit: &Kit) -> f32 {
    let mono = kit.ty.mono;
    let line = if mono.line_height > 0.0 {
        mono.line_height
    } else {
        1.25 * mono.size
    };
    2.0 * PAD + FIELD.1 + SPACE + BAR + SPACE + line
}

/// How far one press of an arrow key moves the saturation or the value in the field; with Shift
/// held ten times as far.
const STEP: f32 = 0.01;

/// How far one press of Left or Right moves the hue on the bar, in degrees; with Shift held ten
/// times as far.
const HUE_STEP: f32 = 1.0;

/// Opens the picker of `key`, as a press on its swatch does, or shuts it when it is open on
/// `key`. What the screen has going on ends first, as for its other actions.
pub(super) fn toggle(window: &mut AppearanceWindow, tx: &mut Tx, key: Key) {
    let open = window
        .appearance
        .screen
        .as_ref()
        .is_some_and(|screen| screen.picker == Some(key));
    begin(window, tx);
    if !open {
        Appearance::open_picker(window, key);
        // The keyboard goes with it: the arrow keys move the colour at once. As it shuts the
        // keyboard goes back to the swatch (`focus_return` in `picker`).
        tx.focus("mr-picker-field", tx.focus_visible());
    }
}

/// While the picker is open, at the top left of the screen's content, which moves only when
/// the screen is scrolled: an empty element that hears where it is laid out. Where it is first
/// is kept; once it moves the picker shuts at once, rather than be left over rows it does not
/// belong to. A line that comes or goes above the rows moves them, not the content's top: the
/// picker moves with its swatch.
/// It is keyed by the picker's element, so each opening, also a switch from another swatch, is
/// a new element whose first report Rune gives again, and the first scroll after it shuts it.
pub(super) fn watch(key: Key) -> El {
    el().key(format!("mr-picker-watch-{}", key.id()))
        .absolute(0.0, 0.0)
        .size(0.0, 0.0)
        .on_layout_tx(
            |window: &mut AppearanceWindow, [x, y, _, _]: [f32; 4], tx: &mut Tx| {
                instant(window, tx);
                let Some(screen) = &mut window.appearance.screen else {
                    return;
                };
                match screen.picker_at {
                    None => screen.picker_at = Some([x, y]),
                    Some([was_x, was_y]) if (was_x - x).abs() > 0.5 || (was_y - y).abs() > 0.5 => {
                        window.appearance.close_picker();
                    }
                    Some(_) => {}
                }
            },
        )
}

/// The picker, while it is open, into `layer`, drawn in the window's own look, the colour it
/// shows the chosen theme's ([`Looks`]): the kit's popover surface under the swatch of its
/// element, or over it when there is no room under it, or, in a window too short for either,
/// beside it, shifted to stay inside the window. It is never cut, nor shrunk: its field has one
/// size. It follows its swatch at once.
pub fn picker(
    window: &AppearanceWindow,
    cx: &Cx<AppearanceWindow>,
    looks: Looks,
    layer: &mut Vec<El>,
) {
    let Some(screen) = &window.appearance.screen else {
        return;
    };
    let Some(key) = screen.picker else {
        return;
    };
    let kit: &Kit = looks.own;
    let picked = screen.picked;
    let shown = theme::drawn(looks.chosen, key);
    let body = col()
        .key("mr-picker")
        .gap(SPACE)
        .padding(PAD)
        .child(field(picked, kit))
        .child(bar(picked, kit))
        .child(
            text(shown.to_hex())
                .key("mr-picker-hex")
                .font(kit.ty.mono)
                .color(kit.c.text_base),
        )
        // Takes the presses on its plain parts, so they reach nothing under it.
        .on_press(|_: &mut AppearanceWindow| {})
        // After the press handler, which would make it a button.
        .role("dialog")
        .label(format!("Colour of {}", key.label()));
    let swatch = format!("mr-color-{}-swatch", key.id());
    let surface = popover::raised(kit, body, kit.radius.md).focus_return(swatch.clone());
    // Rune's plain anchoring flips the picker over its swatch when there is no room under it,
    // and keeps it whole; the kit's popovers shrink to the room instead, which would cut the
    // field. With room on neither side it goes beside the swatch, where it is kept wholly
    // inside the window. The swatch's place is read from the frame before.
    let tall = height(kit);
    let bottom = cx.layout_size(ROOT).map_or(f32::INFINITY, |[_, h]| h);
    let room = cx.window_layout_with(&swatch, move |[_, y, _, h]| {
        let under = y + h + GAP + tall <= bottom - MARGIN;
        let over = y - GAP - tall >= MARGIN;
        under || over
    });
    let (side, align) = match room {
        Some(false) => (Side::Left, Align::Center),
        _ => (Side::Bottom, Align::End),
    };
    layer.push(
        surface
            .anchored(swatch, side, align, GAP)
            .instant_changes()
            .transition(Transition::none()),
    );
}

/// The field: the pure hue under white from the left, under black from the top, with the ring
/// where the colour is. A press or a drag sets the saturation from the pointer's place across it
/// and the value from its place down it, held within it; the arrow keys move them.
fn field(picked: Hsv, kit: &Kit) -> El {
    let (w, h) = FIELD;
    let pure = Rgba::from_hsv(
        Hsv {
            s: 1.0,
            v: 1.0,
            ..picked
        },
        0xff,
    );
    let opaque = Rgba::from_hsv(picked, 0xff);
    // Whichever of white and black stands out more against the colour.
    let white = Rgba([0xff; 4]);
    let black = Rgba([0, 0, 0, 0xff]);
    let ink = if opaque.contrast(white) >= opaque.contrast(black) {
        Color::WHITE
    } else {
        Color::BLACK
    };
    let ring = el()
        .key("mr-picker-ring")
        .absolute(picked.s * w - RING / 2.0, (1.0 - picked.v) * h - RING / 2.0)
        .size(RING, RING)
        .radius(RING / 2.0)
        .border(2.0, ink);
    let shade = el()
        .key("mr-picker-shade")
        .absolute(0.0, 0.0)
        .size(w, h)
        .radius(kit.radius.sm)
        .gradient(Color::BLACK.alpha(0.0), Color::BLACK)
        .border(1.0, kit.c.border_base);
    el().key("mr-picker-field")
        .size(w, h)
        .radius(kit.radius.sm)
        .fill(theme::color(pure))
        .linear_gradient(
            FRAC_PI_2,
            [(0.0, Color::WHITE), (1.0, Color::WHITE.alpha(0.0))],
        )
        .child(shade)
        .child(ring)
        .focusable(true)
        .label("Saturation and brightness")
        .on_drag(
            |window: &mut AppearanceWindow, drag: &mut Drag, tx: &mut Tx| {
                let Some(picked) = moved(window, tx, drag) else {
                    return;
                };
                let s = share(drag.x, drag.w);
                let v = 1.0 - share(drag.y, drag.h);
                Appearance::pick(window, Hsv { s, v, ..picked });
            },
        )
        .on_key(
            |window: &mut AppearanceWindow, ev: &KeyEvent, tx: &mut Tx| {
                let step = if ev.mods.shift { STEP * 10.0 } else { STEP };
                let (s, v) = match ev.key {
                    KeyName::Left => (-step, 0.0),
                    KeyName::Right => (step, 0.0),
                    KeyName::Up => (0.0, step),
                    KeyName::Down => (0.0, -step),
                    _ => return false,
                };
                if !plain(ev) {
                    return false;
                }
                let Some(picked) = showing(window) else {
                    return false;
                };
                instant(window, tx);
                let (s, v) = (picked.s + s, picked.v + v);
                Appearance::pick(window, Hsv { s, v, ..picked });
                true
            },
        )
}

/// The bar of the hues, red to red again from left to right, with the mark at the hue. A press
/// or a drag sets the hue from the pointer's place across it; Left and Right move it.
fn bar(picked: Hsv, kit: &Kit) -> El {
    let (w, _) = FIELD;
    let stops: Vec<(f32, Color)> = (0..=6u8)
        .map(|sixth| {
            let hue = Rgba::from_hsv(
                Hsv {
                    h: f32::from(sixth) * 60.0,
                    s: 1.0,
                    v: 1.0,
                },
                0xff,
            );
            (f32::from(sixth) / 6.0, theme::color(hue))
        })
        .collect();
    let mark = el()
        .key("mr-picker-mark")
        .absolute(picked.h / 360.0 * w - MARK / 2.0, -MARK / 2.0)
        .size(MARK, BAR + MARK)
        .radius(MARK / 2.0)
        .fill(Color::WHITE)
        .border(1.0, Color::BLACK);
    el().key("mr-picker-hue")
        .size(w, BAR)
        .radius(kit.radius.sm)
        .linear_gradient(FRAC_PI_2, stops)
        .child(mark)
        .label("Hue")
        .on_drag(
            |window: &mut AppearanceWindow, drag: &mut Drag, tx: &mut Tx| {
                let Some(picked) = moved(window, tx, drag) else {
                    return;
                };
                let h = share(drag.x, drag.w) * 360.0;
                Appearance::pick(window, Hsv { h, ..picked });
            },
        )
        .on_step(|window: &mut AppearanceWindow, steps: i32, tx: &mut Tx| {
            turn(window, tx, steps as f32 * HUE_STEP);
        })
        // Rune's slider keys leave Shift to the app: with it, Left and Right move ten times as
        // far.
        .on_key(
            |window: &mut AppearanceWindow, ev: &KeyEvent, tx: &mut Tx| {
                let by = match ev.key {
                    KeyName::Left => -HUE_STEP * 10.0,
                    KeyName::Right => HUE_STEP * 10.0,
                    _ => return false,
                };
                if !ev.mods.shift || !plain(ev) {
                    return false;
                }
                turn(window, tx, by)
            },
        )
}

/// Moves the hue of the open picker by `by` degrees, held within 0 and 360. False when the
/// picker is shut.
fn turn(window: &mut AppearanceWindow, tx: &mut Tx, by: f32) -> bool {
    let Some(picked) = showing(window) else {
        return false;
    };
    instant(window, tx);
    let h = picked.h + by;
    Appearance::pick(window, Hsv { h, ..picked });
    true
}

/// What the open picker shows, for a press or a move of a drag in it, which lands at once; none
/// for its release, which leaves the colour where the last move put it, and when it is shut.
fn moved(window: &AppearanceWindow, tx: &mut Tx, drag: &Drag) -> Option<Hsv> {
    if drag.phase == rune::Phase::Up {
        return None;
    }
    instant(window, tx);
    showing(window)
}

/// The colour the open picker shows.
fn showing(window: &AppearanceWindow) -> Option<Hsv> {
    let screen = window.appearance.screen.as_ref()?;
    screen.picker.map(|_| screen.picked)
}

/// Where `at` is along `length`, from 0 to 1, held within it.
fn share(at: f32, length: f32) -> f32 {
    if length > 0.0 {
        (at / length).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// An arrow key held with no modifier but Shift.
fn plain(ev: &KeyEvent) -> bool {
    let m = ev.mods;
    !m.ctrl && !m.alt && !m.cmd
}

#[cfg(test)]
mod tests;
