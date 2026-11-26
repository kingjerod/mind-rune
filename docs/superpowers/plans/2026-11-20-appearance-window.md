# The Appearance Window and a List of Fonts: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The Appearance screen is a window of its own that can be moved beside the main window, which stays whole and shows every change at once; and each font box is a list of the fonts on the computer.

**Architecture:** The app gains a second window through Rune's `App::window`, with a state type of its own, `Panel`. The appearance data (`Appearance`) and the settings file (`Prefs`) are one set of values that moves, turn by turn, into the state of whichever window is handling an event (`App::turn_scope`), so both windows read and change the same data and no copy is kept. After a change, a window wakes the other through its `AppHandle`. The appearance functions stop naming `Ui` and take a small trait both states implement. The font list is read once a run on a background thread with `fontique`, the font library Rune itself uses, and shown with the kit's `Combobox`.

**Tech Stack:** Rust 1.99.1 (edition 2024), `rune`, `rune-kit`, `rune-theme-opencode` at the pinned revision; `fontique 0.12`, already in `Cargo.lock` as Rune's own dependency, becomes a direct dependency of the app. No package is added.

**Spec:** `docs/superpowers/specs/2026-11-20-themes-design.md`, with its section "Changed after the first look", which this plan adds in Task 5. Jerod's words are below. A research report made for this plan is on disk and not in git: `.superpowers/sdd/plan-10-research/window-and-fonts.md` (how Rune's second window, shared state, fonts, tests and screenshots work, with file and line). Point each implementer at the sections its task names.

## What Jerod asked for

After the first look at the real window, 2026-11-20: "Clicking a font box should give a drop down of system fonts to choose from. The whole theme side panel covers the right side panel that shows the context, it should be a new window that pops up that can be moved around so you could put it to the side of the main window to see the changes."

What was put to them and approved ("Yes, build them"): "Appearance" and Ctrl+comma open a separate window you can move and resize; the main window stays whole, with the context panel visible, and shows each change at once; the Appearance window itself always uses the built-in colours, the default font and size 13, so an unreadable theme or font can never make the editor unreadable; each font box becomes a list of the fonts on the computer that filters as you type, with "Default" at the top, and both boxes list all fonts.

## Decisions in this plan that Jerod has not seen

1. **The window is hidden when closed, not destroyed**: its scroll place and the theme chosen in its list are kept for the run. It is 440 by 720 points at first, at least 380 by 420, and can be resized; on a tiling window manager it asks to float.
2. **Ctrl+comma or "Appearance" in the main window opens the window, or brings it to the front when it is open.** In the Appearance window, Escape (after the inner things) and Ctrl+comma close it, Ctrl+Q quits the app as it does in the main window, and Ctrl+Shift+0 is the way back as in the main window.
3. **Closing the main window closes the Appearance window too.** So does leaving the main screen.
4. **The window has no title line and no close button of its own**: the window's title bar has both. The line "Showing {name}. In use: {name}." is its first line.
5. **The swatches, the colour texts and "Hard to read" show the chosen theme's colours**, while everything else in the window is in the built-in colours.
6. **The font list is read once a run, when the window first opens**, on a background thread. Until it is there, a box lists "Default" and the font in use. A font whose name holds a comma or a quote, or is longer than 60 characters, is left out: the settings could not keep its name.
7. **The line "A font this computer does not have is replaced by the default." goes**: the list offers only fonts the computer has. A font named in a hand-edited settings file that the computer lacks is shown as chosen and drawn in the default.
8. **The demo's scenes change**: the Appearance window has `appearance`, `appearance-theme` and `appearance-picker`; the main window has `theme-harbour` (the main window wearing Harbour) and `theme-large` (the same at 16) in place of its four Appearance scenes.
9. **The place of the window on the desktop is not remembered between runs.**

## What rests on what was never seen

1. Whether the desktop focuses and raises the Appearance window when it opens, and again on a second Ctrl+comma (on Wayland the compositor decides), and where it puts the window.
2. Whether the main window redraws in the very frame after a change in the other window. Rune delivers the wake through the event loop; only a real run shows the delay.
3. How long reading the fonts takes on Jerod's machine, and how a list of some thousand fonts scrolls.
4. Whether any text of the Appearance window still follows the chosen font (a kit part that takes its font from the shared slots). Task 3 has a test for what a test can see.

## Global Constraints

- Everything in `.superpowers/sdd/2026-11-20-themes/constraints.md` binds this plan, with one change: `fontique = "0.12"` is added to `crates/app/Cargo.toml`, and `Cargo.lock` gains only that one line in `mindrune`'s dependency list. No package and no feature is added.
- **Nothing the main window draws changes** when the Appearance window was never opened: with no theme chosen and the size at 13, every colour and every number is as before this plan.
- **Nothing in the Appearance window springs or fades.** Every handler is instant; kit parts whose own handlers give no `Tx` are made instant as the screen does today (`Transition::none()`).
- **The Appearance window is always readable**: built-in colours of the system's side, the bundled fonts by name (`Inter`, `IBM Plex Mono`), text size 13, whatever theme, font or size is chosen.
- **One set of appearance data.** No copy of the themes or the settings is kept for the second window. A change made in either window is the change the other draws.
- A theme file is still a stranger's input; a font's name from the system is a stranger's text too: shown as plain text, never used as a path.
- No test and no agent touches the real settings folder, starts the app outside the snapshot test's demo runs, or opens a real window.
- Every key this app gives an element starts with `mr-`.
- Each task ends with the three checks green: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Commit by path, with the trailer `Co-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>`.

## Review Focus

1. **A change in one window that the other never draws**: a colour picked while the main window is idle; Ctrl+Shift+0 pressed in the main window while the Appearance window shows a theme. Expected: the other window is right in its next frame. (Tests in Tasks 2 and 3.)
2. **The data in the wrong place at the wrong time**: a message from the backend, the tray or a second launch arriving while the Appearance window has just handled an event; a write that is due while neither window has an event. Expected: every reader finds the real data, never an empty stand-in, and the delayed write still happens. (Tests in Task 2.)
3. **The windows' lives out of step**: the main window closed, quit or leaving the main screen with the Appearance window open; the Appearance window closed with a colour or a name being typed; opening it twice. Expected: nothing typed is lost that leaving a field would keep, the main window wears the themes in use again, nothing is left open. (Tests in Task 3.)
4. **An unreadable font or theme with the Appearance window open**. Expected: every text of the Appearance window is as readable as with the defaults. (Test in Task 3.)
5. **A font list that is odd**: no fonts found, the reading thread failing, a name of 500 characters, names with a comma, a quote, a line break or a direction mark, two names that differ only in case, three thousand names. Expected: the boxes still work with "Default" and the font in use; odd names are left out or shown as plain text; nothing panics. (Tests in Task 6.)

---

## File Structure

```
crates/app/src/appearance/mod.rs        modify  functions take a host, not Ui; a stand-in value; the fonts' typing state goes
crates/app/src/appearance/shared.rs     create  the slot the data rests in between turns; entering and leaving a turn
crates/app/src/appearance/fonts.rs      create  the list of the computer's fonts: read, cleaned, ordered
crates/app/src/panel.rs                 create  Panel, the Appearance window's state; its app; its keys
crates/app/src/view/appearance/*.rs     modify  the screen is drawn for Panel, in the window's own look
crates/app/src/view/mod.rs, shell.rs    modify  the main window draws no screen; its button opens the window
crates/app/src/main.rs, glue.rs         modify  the second window; opening, closing, waking
crates/app/src/demo.rs, testkit.rs      modify  scenes for each window; test windows for Panel and for the pair
crates/app/tests/snapshots.rs           modify  the Appearance window's scenes, by --window
docs/…                                  modify  the design, the format's page where it names the screen, the notes
```

---

### Task 1: The appearance functions take a host, not the main window's state

A refactor with nothing to see. Read the research report's section 6.

**Files:**
- Modify: `crates/app/src/appearance/mod.rs`, `crates/app/src/glue.rs`, and the callers the compiler names.

**Interfaces:**
- Produces:

```rust
// appearance/mod.rs
/// A state that holds the appearance data for the turn: the main window's, the Appearance window's.
pub trait Host {
    fn parts(&mut self) -> (&mut Appearance, &mut Prefs);
    fn appearance(&self) -> &Appearance;
}
impl Host for Ui { .. }
```

- Every function of `appearance/mod.rs` that takes `ui: &mut Ui` or `ui: &Ui` takes `host: &mut impl Host` or `host: &impl Host` instead, with the same name, the same other parameters and the same behaviour. Call sites that pass `ui` or `&mut ui` keep compiling as they are.
- Nothing else moves: the screen is still drawn in the main window by the same view code.

- [ ] **Step 1: Write the failing test** in `appearance/mod.rs`:

```rust
#[test] fn the_appearance_works_for_any_host() {
    /* a small test-only struct holding an Appearance (opened on a tempdir's Prefs) and that Prefs, with Host implemented:
       clone_theme, set_color, rename, set_mode and use_theme through it behave as through a Ui: the theme is in `themes`,
       its file is written after write_all, the settings entry is in the Prefs */
}
```

- [ ] **Step 2: Run it to see it fail.** Run: `cargo test -p mindrune appearance`. Expected: does not compile.
- [ ] **Step 3: Implement.** Mechanical: a parameter's type changes. No function is renamed, reordered or tidied.
- [ ] **Step 4: Run the three checks.** Before the change copy `target/snap/final/` (after `cargo test -p mindrune --test snapshots`) to `target/snap-before-window/`; after it compare every picture byte for byte: none differs.
- [ ] **Step 5: Commit** by path: `refactor(app): the appearance takes a host, not the window's state`.

---

### Task 2: The Appearance window

Read the research report's sections 2, 3, 6, 7 and 8 whole.

**Files:**
- Create: `crates/app/src/panel.rs`, `crates/app/src/appearance/shared.rs`
- Modify: `crates/app/src/main.rs`, `crates/app/src/glue.rs`, `crates/app/src/appearance/mod.rs`, `crates/app/src/view/mod.rs`, `crates/app/src/view/shell.rs`, `crates/app/src/view/appearance/mod.rs`, `colors.rs`, `picker.rs` and their tests, `crates/app/src/testkit.rs`, `crates/app/src/demo.rs`

**Interfaces:**
- Consumes: `Host` (Task 1).
- Produces:

```rust
// panel.rs
pub const KEY: &str = "appearance";                 // the window's key
pub const SIZE: (f32, f32) = (440.0, 720.0);
pub const MIN_SIZE: (f32, f32) = (380.0, 420.0);
pub struct Panel {
    pub appearance: Appearance,                     // the real data during this window's turn, a stand-in between turns
    pub prefs: Prefs,
    pub main: Option<AppHandle<Ui>>,                // to wake the main window; None in tests of the window alone
    pub system_dark: Cell<bool>,
}
impl Host for Panel { .. }
pub fn spec(..) -> WindowSpec<Panel>;               // title "Appearance", SIZE, MIN_SIZE, the bundled fonts, view, on_key, on_close, turn_scope
pub fn view(panel: &Panel, cx: &mut Cx<Panel>) -> El;
pub fn on_key(panel: &mut Panel, ev: &KeyEvent, tx: &mut Tx) -> bool;

// appearance/shared.rs: where the data rests between turns
pub fn enter(host: &mut impl Host);                 // the data comes into this state, when it rests in the slot
pub fn leave(host: &mut impl Host);                 // and goes back
impl Appearance { pub fn stand_in() -> Appearance; }   // what a state holds while the data is elsewhere: no themes, default settings, no folder

// glue.rs: Ui gains
pub panel: Option<(AppHandle<Panel>, WindowHandle)>,    // None in the demo's single-window tests and in headless runs of the main window
// view/appearance/mod.rs
pub fn open(ui: &mut Ui, tx: &mut Tx);              // the main window's button and Ctrl+comma: opens the window, or brings it to the front
```

Exact behaviour:
- **The window.** `main.rs` adds it with `App::window` before `run`, for every run that has a main window, the demo's included; its app is `windowless`, so nothing is made until it is first opened. Both apps get `turn_scope(shared::enter, shared::leave)`.
- **The data.** One thread-local slot holds the `Appearance` and the `Prefs` between turns. `enter` swaps them into the state whose turn begins; `leave` swaps them back and leaves the stand-ins in the state. At start the main window's state holds the real data and the slot is empty; the first `leave` fills it. `enter` on an empty slot does nothing. A bare test `Runtime` never calls either, so a test's state keeps the real data it was built with.
- **The screen leaves the main window.** `view::view` pushes no screen; `on_key` no longer hands Escape to the screen; `overlay_open` no longer counts the delete question. The sidebar's "Appearance" button and Ctrl+comma call `view::appearance::open`: it runs what `open_screen` does today (what waits is written, the folder is read again, the theme in use on the shown side is chosen) when the screen is not open yet, then `open()` and `focus()` on the window's handles. In a state without `panel` (tests), only the first half runs.
- **The screen is drawn for `Panel`.** Every function of `view/appearance/` that took `ui: &Ui`, `cx: &mut Cx<Ui>` or a handler over `Ui` takes `Panel`. The window's root element is keyed `mr-appearance` and fills the window; its contents scroll; rows stretch with the window's width. The title "Appearance" and the close button go; the "Showing … In use …" line is first.
- **After a change the main window is woken.** Every handler of the screen that changes the appearance ends by waking the main window: `panel.main` gets `update_if(|_, tx| { tx.instant(); true })`. One function does it, called from the one place every handler passes (`begin`, or the end of each handler: say which). The delayed write (`write_due`) stays the main window's: its `poll` runs it as today.
- **Closing.** The window's `on_close` (the window manager's button) runs `close_screen` (a typing ends as leaving the field does, what waits is written, the main window wears the themes in use again) and wakes the main window. Rune then hides the window.
- **The look in this task** is the look the main window wears (`appearance.look(dark)`), as the panel had it; Task 3 gives the window its own.
- **Keys in this task:** the window's `on_key` handles Escape as the screen did (the inner things first, then the window closes: `close_screen` and `hide`), and Ctrl+comma (closes it). Task 3 adds the others.
- **Tests' windows.** `testkit` gains `panel(scene) -> Runtime<Panel>` (the window alone, on its own demo data: scenes `appearance`, `appearance-theme`, `appearance-picker` hold what the main window's scenes of those names held) and `pair(scene) -> Pair` holding a `Runtime<Ui>` and a `Runtime<Panel>` with one set of data, with a method for each side that moves the data in, runs the closure or the frame, and moves it out, as `turn_scope` does in the real app. The helpers that click, type and step take either runtime.
- **The existing tests of the screen** (`view/appearance/tests.rs`, `colors/tests.rs`, `picker/tests.rs`) run on `testkit::panel`. A test that asserted something of the main window (a bubble's fill, a tile's bar, the root's fill) asserts it on a `pair`, after the main side's next frame. No assertion is dropped: for each test that changes, the report says what it asserts now. Tests of `appearance/mod.rs` on a `Ui` stay as they are.
- **Scenes.** The main window's `demo::SCENES` lose `appearance`, `appearance-theme`, `appearance-picker` and `appearance-large` and gain `theme-harbour` (the main window wearing Harbour, as it does while the Appearance window shows Harbour) and `theme-large` (the same at 16). The window's own scenes are in `panel::SCENES`. `crates/app/tests/snapshots.rs` is brought in step so the suite passes: the main list takes the two new scenes; the window's three are added in Task 5.

- [ ] **Step 1: Write the failing tests.**

```rust
// appearance/shared.rs
#[test] fn the_data_moves_into_the_state_whose_turn_it_is_and_back() {
    /* a Ui with a theme; leave(ui): ui holds the stand-in (no themes); enter(panel): the panel holds the theme;
       set_color through the panel; leave(panel); enter(ui): the Ui holds the changed colour. enter on an empty slot changes nothing */
}
#[test] fn a_state_that_never_left_keeps_its_data() { /* a Ui that was never left: enter(ui) twice changes nothing */ }
// panel.rs / view/appearance/tests.rs, on testkit::pair("appearance-theme")
#[test] fn a_change_in_the_window_is_drawn_by_the_main_window() {       // Review Focus 1
    /* type #aa3300 for userMessage.background in the window: after the main side's next frame its bubble is filled #aa3300;
       and the main side was asked to wake (the pair counts the wakes a handler asked for) */
}
#[test] fn the_main_window_draws_no_screen_and_keeps_its_right_panel() {
    /* main side of the pair, the right panel open: no element keyed mr-appearance in the main window; the right panel's elements are drawn at their usual place */
}
#[test] fn the_button_and_ctrl_comma_open_the_window_once() {
    /* a click on mr-appearance-open in the main side: the screen's state is there, the theme in use is chosen, one opening was asked;
       Ctrl+comma again: no second screen state, the choice is kept, a focus was asked */
}
#[test] fn closing_the_window_puts_the_themes_in_use_back() {
    /* the window shows Harbour (not in use), a name being typed: on_close: the name is kept as leaving the field keeps it,
       the main side's next frame wears theme::kit(true), nothing waits unwritten */
}
#[test] fn a_message_for_the_main_window_finds_the_data() {             // Review Focus 2
    /* after a turn of the window's side, an update for the main side (as the backend's, the tray's or a second launch's arrives)
       reads appearance.themes and finds Harbour; a write_due in the main side's poll writes a colour changed in the window */
}
```

- [ ] **Step 2: Run them to see them fail.** Run: `cargo test -p mindrune appearance` and `cargo test -p mindrune panel`. Expected: do not compile.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the three checks**, then `cargo test -p mindrune --test snapshots`: every picture of a scene that both lists hold is byte for byte as in `target/snap-before-window/`.
- [ ] **Step 5: Commit** by path: `feat(app): Appearance is a window of its own`.

---

### Task 3: The window's own look, its keys and the two windows' lives

Read the research report's sections 4, 5, 9 and 11.

**Files:**
- Modify: `crates/app/src/panel.rs`, `crates/app/src/view/appearance/mod.rs`, `colors.rs`, `picker.rs`, `crates/app/src/glue.rs`, `crates/app/src/view/mod.rs`, `crates/app/src/main.rs`

**Interfaces:**
- Consumes: Task 2.
- Produces:

```rust
// panel.rs
pub fn own_look(dark: bool) -> &'static Look;       // the built-in look at 13 with every text style naming the bundled fonts
```

Exact behaviour:
- **The window's look.** The window draws in `own_look(cx.system_dark())`: the built-in look of the system's side at size 13, with every text style of its kit, its Markdown and its tooltips naming `Inter` or `IBM Plex Mono` directly, so the fonts chosen in the settings do not reach it. Every text field of the window (a name, a hex, the lists' search fields) is given such a style too. The swatches, the colour texts, the picker's field and "Hard to read" read the chosen theme's look (`appearance.look(dark)`), which the screen's functions are handed beside the window's own.
- **Keys.** The window's `on_key`: Escape (the inner things first, then the window closes); Ctrl+comma (closes it); Ctrl+Shift+0 (what it does in the main window with the screen open, then wakes the main window); Ctrl+Q (asks the main window to quit as its own Ctrl+Q does, through `panel.main`). Nothing else of the main window's shortcuts acts here.
- **The main window's changes reach the window.** Ctrl+Shift+0 in the main window, and a second launch's `--default-theme`, wake the Appearance window when it is open, so its list and line are right in its next frame.
- **Closing the main window** (it hides to the tray) closes the Appearance window first, as its own close does. **Leaving the main screen** closes it too (where `poll` shut the screen before). **Quitting** from either window writes what waits once.
- **The window asks to float** on tiling window managers (`App::float_on_open`), and opens at `SIZE` with `MIN_SIZE`.
- **The picker** asks the Appearance window for its size, not the main window's root.

- [ ] **Step 1: Write the failing tests.**

```rust
#[test] fn the_window_is_readable_whatever_is_chosen() {                // Review Focus 4
    /* testkit::panel("appearance-theme"): note the rectangle of every text element. Then, holding rune::text::with_families
       for families no bundled style names (the mono family as the sans slot), choose a theme whose text and tile are one colour
       and size 16: every text element's rectangle is as noted, the root's fill is theme::kit(dark).c's, and a label's colour is the built-in text colour */
}
#[test] fn the_swatches_show_the_chosen_theme_not_the_windows_look() { /* mr-color-status.readyBackground-swatch is filled #2f6fdb; the row's label is in the built-in text colour */ }
#[test] fn the_way_back_from_either_window_reaches_both() {             // Review Focus 1
    /* pair on an unreadable theme in use, the window open on it: Ctrl+Shift+0 in the main side: the window's next frame has the built-in
       theme chosen; again from the window's side with another theme: the main side's next frame wears the built-in look */
}
#[test] fn closing_or_leaving_the_main_window_closes_the_appearance_window() {   // Review Focus 3
    /* pair, the window open with a hex being typed: glue::closing on the main side: the screen state is gone, the typed colour is kept
       as leaving the field keeps it, a close of the window was asked; the same when the app leaves the main screen */
}
#[test] fn ctrl_q_in_the_window_asks_the_main_window_to_quit() { /* the pair counts the request sent to the main side; nothing quits in the window's own turn */ }
#[test] fn the_picker_stays_inside_the_appearance_window() { /* at 380 by 420: the picker opened on a low swatch is wholly inside the window */ }
```

- [ ] **Step 2: Run them to see them fail.** Run: `cargo test -p mindrune panel`. Expected: fail or do not compile.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the three checks.**
- [ ] **Step 5: Commit** by path: `feat(app): the Appearance window is always readable and follows the main window`.

---

### Task 4: The list of the computer's fonts

Read the research report's sections 12 to 14.

**Files:**
- Create: `crates/app/src/appearance/fonts.rs`
- Modify: `crates/app/Cargo.toml`, `crates/app/src/appearance/mod.rs`, `crates/app/src/panel.rs`, `crates/app/src/view/appearance/mod.rs` and its tests

**Interfaces:**
- Consumes: Tasks 2 and 3.
- Produces:

```rust
// appearance/fonts.rs
pub const MAX_FONTS: usize = 5000;
pub fn cleaned(names: impl IntoIterator<Item = String>) -> Vec<String>;   // what the list shows, from what the system gave
pub fn read() -> Vec<String>;                                             // the system's families, cleaned; empty when none can be read
pub enum Fonts { NotAsked, Reading, Known(Vec<String>) }                  // Panel holds one
```

Exact behaviour:
- `cleaned`: a name is kept when `mr_core::theme::settings::font_name` gives it back unchanged (so it is plain text, has no comma or quote, and is at most 60 characters) and it does not start with a dot; names equal without regard to case are one (the first is kept); the list is ordered without regard to case; at most `MAX_FONTS` are kept.
- `read`: a `fontique::Collection` of the system's fonts; one name for each family (`family_ids` and `family_name`, not `family_names`, which holds every alias); then `cleaned`. Any failure gives an empty list. It never runs on the window's thread.
- **When it is read.** The first time the Appearance window opens in a run, a thread runs `read` and hands the list to the window through its `AppHandle` (`Fonts::Reading`, then `Known`). It is read once a run. In the demo and in tests nothing is read: the scenes give a short made-up list (`Atkinson Hyperlegible`, `Fira Sans`, `JetBrains Mono`, `Noto Sans`).
- **The two boxes.** "Text font" and "Code font" are each a kit `Combobox` (keys `mr-font-text`, `mr-font-code`), in place of the typed fields. Its options: "Default" first, then the fonts; while the list is not known, "Default" and the font in use. The box shows the font in use, or "Default". Choosing an option sets that font (`set_fonts`) and wakes the main window; "Default" clears it. A font in use that is not in the list is still shown as chosen, and stays an option. The search field's placeholder is "Search fonts"; with nothing found the list says "No font of that name"; while reading, "Reading the fonts…".
- The list opens and closes at once, and so does everything in it (`Transition::none()` on what the kit pushes, as the screen's other lists).
- **What goes.** The typed font fields, their typing state and its place in Escape's order (`font_edit`, `end_fonts`, `fonts_laid_out`, `font_lost` and what only they use); the line "A font this computer does not have is replaced by the default."; the tests of typing a font, replaced by tests of choosing one.
- The fonts chosen reach every window through `tx.set_font_families`, as today; the Appearance window does not follow them (Task 3).

- [ ] **Step 1: Write the failing tests.**

```rust
// appearance/fonts.rs
#[test] fn the_list_is_plain_ordered_and_bounded() {                    // Review Focus 5
    let given = ["Noto Sans", "noto sans", ".Hidden", "A, B", "It's", "Zed\u{202e}", "a\nb", &"x".repeat(500), "Fira Sans", ""];
    assert_eq!(cleaned(given.map(String::from)), ["Fira Sans", "Noto Sans"]);
    /* 6000 distinct names give MAX_FONTS; an empty input gives an empty list */
}
// window tests on testkit::panel / pair
#[test] fn a_font_is_chosen_from_the_list_and_reaches_the_main_window() {
    /* open mr-font-text: "Default" is first, then the four scene fonts in order; type "fira" in its search: one option; choose it:
       settings.text_font == Some("Fira Sans"), the runtime's families start with "Fira Sans, Inter", the main side was woken;
       choose "Default": None and "Inter" */
}
#[test] fn the_boxes_work_before_the_list_is_known_and_when_it_is_empty() {   // Review Focus 5
    /* Fonts::Reading: options are "Default" and the font in use, and the empty message is "Reading the fonts…";
       Fonts::Known(vec![]): "Default" and the font in use; nothing panics on opening, typing and Escape */
}
#[test] fn a_font_in_use_that_the_list_lacks_is_still_shown() { /* settings.code_font = "Gone Mono": the box reads "Gone Mono" and it is an option */ }
#[test] fn the_font_lists_do_not_move() { /* still() after opening a box, typing in its search and choosing */ }
#[test] fn three_thousand_fonts_open_and_filter() { /* Known with 3000 made-up names: the box opens, a typed query narrows it, the last option can be reached with End */ }
```

- [ ] **Step 2: Run them to see them fail.** Run: `cargo test -p mindrune fonts`. Expected: does not compile.
- [ ] **Step 3: Implement.** `Cargo.lock` gains one line and no package: check `git diff Cargo.lock`.
- [ ] **Step 4: Run the three checks.**
- [ ] **Step 5: Commit** by path: `feat(app): a font is chosen from the fonts the computer has`.

---

### Task 5: Screenshots, the design, the page and the notes

**Files:**
- Modify: `crates/app/tests/snapshots.rs`, `docs/superpowers/specs/2026-11-20-themes-design.md`, `docs/themes.md`, `docs/notes-for-later-plans.md`, `README.md`

- `snapshots.rs`: the Appearance window's scenes (`appearance`, `appearance-theme`, `appearance-picker`) are taken with `--window appearance`, dark and light, `appearance-picker` settled as before; the main window's `theme-harbour` and `theme-large` are in the main list. The pictures of the scenes the main list held before this plan are byte for byte as in `target/snap-before-window/`.
- The design gains a section at its end, "Changed after the first look (2026-11-20)": Jerod's words; the Appearance screen is a window of its own, always in the built-in look; a font is chosen from a list of the computer's fonts; a colour picked is solid. Section 8's sentences that say "side panel" get a pointer to it, not a rewrite.
- `docs/themes.md`: wherever it speaks of the Appearance screen as part of the window, of typing a font's name, or of the way back, it says what is so now.
- `docs/notes-for-later-plans.md`, in the plan 10 section: "After Jerod's first look" tells the three reports and what was built; "What to try in the window" is brought in step (the window opens beside the main one and can be moved; the right panel stays visible; a colour picked on "Lines and edges" is solid; a font is chosen from the list; the window stays readable with an unreadable theme and an odd font; closing the main window closes it); the questions answered by this plan are marked answered (the screen lying over the tiles; the font fields' look; the way back from an unreadable font; a font being typed at quit); this plan's nine decisions and its four things never seen are listed.
- Look at the six pictures of the Appearance window and the four of the two new main scenes with the Read tool: nothing is cut or overlapping; the window's text is in the built-in colours in both settings; the swatches show Harbour's colours.

- [ ] **Step 1: Add the scenes to the list and run** `cargo test -p mindrune --test snapshots`.
- [ ] **Step 2: Write the docs.**
- [ ] **Step 3: Run the three checks.**
- [ ] **Step 4: Commit** by path: `docs: Appearance as a window, and the list of fonts`.
