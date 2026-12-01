# Slate as a Built-in Theme Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Slate becomes a third built-in theme beside Dark and Light, and the one the dark side wears out of the box.

**Architecture:** `mr-core` gains `BuiltIn { Slate, Dark, Light }`, with Slate's colours compiled in from `crates/core/themes/slate.json`, and `slate` joins the reserved file stems. In the app, `Choice::BuiltIn` names a `BuiltIn` instead of a `Base`. An empty dark setting means Slate, and plain Dark is saved as `dark`. The built-in look of the dark side (`theme::kit(true)`, `theme::bundled(true)`) becomes Slate's colours over plain Dark's kit.

**Tech Stack:** Rust workspace (`mr-core` in crates/core, `mindrune` in crates/app), Rune toolkit, serde_json.

**Spec:** `docs/superpowers/specs/2026-11-30-slate-built-in-design.md`

## Global Constraints

- The theme file format does not change: `base` still means "missing keys take plain Dark's (or Light's) colours".
- A user's theme with `"base": "dark"` looks exactly as before.
- No file is written into the themes folder that the user did not make.
- Nothing animates when the theme changes.
- Settings keep their shape (`{"mode", "light", "dark", "text_font", "code_font", "text_size"}`), and an older build reading the new settings falls back to its own Dark.
- No test touches the real settings folder or `~/.claude`. No test starts the real `claude`, opens a real window, sends a notification or runs with `--ignored`.
- Commits are short and end with `Co-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>`. Commit by path; another session may share the checkout.
- Checks before each commit: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace --no-fail-fast`.

## Review Focus

1. A `slate.json` already in the user's themes folder (made before this change), with the settings naming `slate` for the dark side. Expected: the file is not read, the setting is dropped on reading, and the dark side wears the built-in Slate. Test in Task 1 (settings) and Task 2 (in use).
2. A setting naming a built-in on the wrong side (`"light": "dark"`, `"dark": "light"`, `"dark": "slate"`). Expected: dropped, so the side wears its default. Test in Task 1.
3. Importing or cloning a theme named "Slate". Expected: it gets the stem `slate-theme` and is listed as its own row, never replacing the built-in. Test in Task 2.
4. The way back while plain Dark is chosen in the open screen and is the setting. Expected: the screen chooses Slate and the setting is cleared. Test in Task 2.
5. Deleting the user's dark theme that the screen shows. Expected: the screen chooses Slate, not plain Dark. Test in Task 2.

---

### Task 1: The built-in themes and their settings in mr-core

**Files:**
- Create: `crates/core/src/theme/built_in.rs`
- Modify: `crates/core/src/theme/mod.rs` (module and re-export)
- Modify: `crates/core/src/theme/settings.rs` (`is_file_stem`, `file_stem`, `Settings::from_value`, docs on `light`/`dark`)
- Uses: `crates/core/themes/slate.json` (already in place; untracked, commit it with this task)

**Interfaces:**
- Produces, re-exported from `mr_core::theme`:
  - `#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub enum BuiltIn { Slate, Dark, Light }`
  - `BuiltIn::ALL: [BuiltIn; 3]` in the order Slate, Dark, Light
  - `fn base(self) -> Base` (Slate and Dark are `Base::Dark`)
  - `fn name(self) -> &'static str` ("Slate", "Dark", "Light")
  - `fn id(self) -> &'static str` ("slate", "dark", "light")
  - `fn default_for(base: Base) -> BuiltIn` (Dark gives Slate, Light gives Light)
  - `fn theme(self) -> Theme`: Slate's is parsed from the bundled JSON with stem `"slate"`; Dark and Light are `Theme::new(name, base)`
  - `fn resolved(self) -> &'static Resolved`: Slate's colours, parsed once and kept (`LazyLock`); Dark and Light give one kept `Resolved::default()`
  - `pub const RESERVED_STEMS: [&str; 3] = ["dark", "light", "slate"]` in settings.rs, re-exported

- [ ] **Step 1: Write the failing tests** (in `built_in.rs` and in settings.rs's tests)

```rust
#[test]
fn slate_is_read_whole_from_its_bundled_file() {
    let slate = BuiltIn::Slate.theme();
    assert_eq!(slate.name(), "Slate");
    assert_eq!(slate.base(), Base::Dark);
    assert!(!slate.newer());
    assert_eq!(slate.skipped(), 0);
    for &key in Key::ALL {
        assert!(slate.get(key).is_some(), "{key:?}");
    }
    assert_eq!(BuiltIn::Slate.resolved(), &slate.resolved());
    assert_eq!(
        slate.get(Key::WindowBackground),
        Some(Rgba::parse("#1a212c").unwrap())
    );
}

#[test]
fn the_built_in_themes_in_order_with_their_bases_and_names() {
    let seen: Vec<_> = BuiltIn::ALL
        .iter()
        .map(|b| (b.id(), b.name(), b.base()))
        .collect();
    assert_eq!(seen, [
        ("slate", "Slate", Base::Dark),
        ("dark", "Dark", Base::Dark),
        ("light", "Light", Base::Light),
    ]);
    assert_eq!(BuiltIn::default_for(Base::Dark), BuiltIn::Slate);
    assert_eq!(BuiltIn::default_for(Base::Light), BuiltIn::Light);
    assert_eq!(BuiltIn::Dark.resolved(), &Resolved::default());
    assert_eq!(BuiltIn::Dark.theme(), Theme::new("Dark", Base::Dark));
}

#[test]
fn slate_is_a_stem_no_theme_file_can_have() {
    assert!(!is_file_stem("slate"));
    assert!(is_file_stem("slate-2"));
    assert_eq!(file_stem("Slate", |_| false), "slate-theme");
    assert_eq!(file_stem("Dark", |_| false), "dark-theme");
}

#[test]
fn the_dark_side_may_name_plain_dark_and_nothing_else_built_in() {
    let read = |v: serde_json::Value| Settings::from_value(&v);
    assert_eq!(read(json!({"dark": "dark"})).dark.as_deref(), Some("dark"));
    for dropped in ["slate", "light"] {
        assert_eq!(read(json!({"dark": dropped})).dark, None, "{dropped}");
    }
    for dropped in ["dark", "light", "slate"] {
        assert_eq!(read(json!({"light": dropped})).light, None, "{dropped}");
    }
    let plain_dark = read(json!({"dark": "dark"}));
    assert_eq!(Settings::from_value(&plain_dark.to_value()), plain_dark);
}
```

`Rgba::parse` is in `crates/core/src/theme/color.rs`.

- [ ] **Step 2: Run the tests and check that they fail**

Run: `cargo test -p mr-core built_in` and `cargo test -p mr-core settings`
Expected: these fail to compile (`BuiltIn` not found) or fail on `slate`.

- [ ] **Step 3: Implement**

`built_in.rs` holds the enum and `include_bytes!("../../themes/slate.json")`. A bundled file that fails to parse is a build-time mistake. The test above catches it, so `expect` is fine there. In settings.rs:
- `is_file_stem` refuses every stem in `RESERVED_STEMS`.
- `file_stem` appends `-theme` to any of them.
- `from_value` keeps the dark field when it is a file stem or exactly `"dark"`, and the light field only when it is a file stem.

Update the field docs: `dark` None is the built-in Slate, `Some("dark")` is plain Dark; `light` None is Light.

- [ ] **Step 4: Run the tests and check that they pass**

Run: `cargo test -p mr-core`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add crates/core/themes/slate.json crates/core/src/theme/built_in.rs crates/core/src/theme/mod.rs crates/core/src/theme/settings.rs
git commit -m "feat(core): Slate, Dark and Light as built-in themes

Co-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>"
```

---

### Task 2: The app chooses among three built-in themes, Slate by default

**Files:**
- Modify: `crates/app/src/appearance/mod.rs` (`Choice`, `worn`, `in_use`, `base_of`, `look`, `use_theme`, `back_to_built_in`, `wear_built_in_now`, `clone_theme`, `export`, `typed_stem`; remove the private `built_in(base)`)
- Modify: `crates/app/src/theme/mod.rs` and `crates/app/src/theme/apply.rs` (`kit`, `bundled`)
- Modify: `crates/app/src/view/appearance/mod.rs` (theme list, "When dark"/"When light" lists, delete, export, `name_of`, names counted; replace `built_in_name`/`built_in_id` with `BuiltIn::name`/`id`)
- Modify: tests across `crates/app/src` that pinned plain Dark as the window's colours (see Step 5)
- Test: `crates/app/src/appearance/mod.rs` tests module, `crates/app/src/view/appearance/tests.rs`, `crates/app/src/theme/mod.rs` tests

**Interfaces:**
- Consumes: Task 1's `BuiltIn` (`ALL`, `base`, `name`, `id`, `default_for`, `theme`, `resolved`).
- Produces:
  - `pub enum Choice { BuiltIn(BuiltIn), User(String) }`
  - `theme::kit(dark: bool) -> &'static Look`: the look of `BuiltIn::default_for(side)` at `TEXT_SIZE` (Slate's when dark)
  - `theme::bundled(dark: bool) -> Look`: the same built-in, in bundled fonts at 13 points
  - `apply::bundled` takes the `Resolved` to lay over the base's kit, as `apply::themed` does

**Behaviour to build (from the spec):**
- **`in_use(dark)`:**
  - Dark side `Some("dark")` gives `BuiltIn(Dark)`.
  - A loaded user stem of that side's base gives `User`.
  - Anything else gives `BuiltIn(BuiltIn::default_for(base))`.
- **`worn`** with `--default-theme` gives the default of the side.
- **`look`:** the colours are `b.resolved()` for `BuiltIn(b)` and the theme's for `User`. The kept look is reused while the base, the built-in or user theme, and the size are the same.
- **`use_theme(BuiltIn(b))`** saves `None` when `b` is its side's default, otherwise `Some(b.id())`. Today that means only Dark saves `"dark"`.
- **`back_to_built_in`:**
  - Screen shut: clears the shown side, as today.
  - Screen open: chooses `default_for(base)`, and clears the side's setting when it names the chosen theme. That covers `"dark"` for `BuiltIn(Dark)` and the stem for `User`.
- **`wear_built_in_now`** chooses `default_for(base)`.
- **Clone and export** of `BuiltIn(b)` use `b.theme()`. Cloning Slate gives "Slate copy" with all of Slate's colours.
- **The theme list:**
  - Rows come from `BuiltIn::ALL` in order, keyed `mr-theme-row-{id}`, each with "Built in".
  - "When dark" offers Slate, Dark, then the user's dark themes. "When light" offers Light, then the user's light themes.
  - After deleting a user theme the screen showed, the screen chooses `default_for(base)`.
  - The export file is named `{id}.json`.
  - The built-in names are counted with the user's, so a user theme named "Slate" is told apart as a "Dark" one is today.

- [ ] **Step 1: Write the failing tests** (in the appearance tests module, built the way its neighbours build an `Appearance` over a temporary prefs folder)

```rust
#[test]
fn a_fresh_start_wears_slate_when_dark_and_light_when_light() {
    // empty settings
    assert_eq!(appearance.in_use(true), Choice::BuiltIn(BuiltIn::Slate));
    assert_eq!(appearance.in_use(false), Choice::BuiltIn(BuiltIn::Light));
}

#[test]
fn plain_dark_chosen_is_kept_as_dark_and_slate_as_nothing() {
    Appearance::use_theme(host, &Choice::BuiltIn(BuiltIn::Dark));
    assert_eq!(settings.dark.as_deref(), Some("dark"));
    assert_eq!(appearance.in_use(true), Choice::BuiltIn(BuiltIn::Dark));
    // read back from the prefs file: the same
    Appearance::use_theme(host, &Choice::BuiltIn(BuiltIn::Slate));
    assert_eq!(settings.dark, None);
}

#[test]
fn a_slate_file_and_setting_from_before_give_the_built_in_slate() {
    // themes folder holds slate.json (base dark, another window colour); prefs say {"dark": "slate"}
    assert!(appearance.themes.iter().all(|s| s.stem != "slate"));
    assert_eq!(appearance.in_use(true), Choice::BuiltIn(BuiltIn::Slate));
}

#[test]
fn a_users_dark_theme_still_starts_from_plain_dark() {
    // a user theme with base dark and no colours, in use on the dark side
    let worn = appearance.look(true);
    let plain = theme::look(Base::Dark, &Resolved::default(), appearance.text_size());
    assert_eq!(worn.kit.c.page, plain.kit.c.page);
    assert_ne!(worn.kit.c.page, theme::kit(true).kit.c.page);
}

#[test]
fn the_way_back_from_plain_dark_chooses_slate_and_clears_the_setting() {
    // dark side "dark", screen open on BuiltIn(Dark)
    Appearance::back_to_built_in(host, true);
    assert_eq!(screen.selected, Choice::BuiltIn(BuiltIn::Slate));
    assert_eq!(settings.dark, None);
}

#[test]
fn default_theme_wears_slate_when_dark() {
    appearance.wear_built_in();
    assert_eq!(appearance.worn(true), Choice::BuiltIn(BuiltIn::Slate));
}

#[test]
fn slate_cloned_is_a_whole_copy_and_exported_the_same() {
    let copy = Appearance::clone_theme(host, &Choice::BuiltIn(BuiltIn::Slate));
    let theme = appearance.theme(&copy).unwrap();
    assert_eq!(theme.name(), "Slate copy");
    assert_eq!(theme.resolved(), *BuiltIn::Slate.resolved());
    // export of BuiltIn(Slate) to a temp file parses to Slate's colours
}

#[test]
fn a_theme_named_slate_comes_in_beside_the_built_in_one() {
    // import a file named anything whose name is "Slate"
    assert_eq!(imported, Choice::User("slate-theme".into()));
}

#[test]
fn deleting_the_shown_dark_theme_chooses_slate() { /* view tests: delete flow */ }
```

In `crates/app/src/view/appearance/tests.rs`:
- `the_theme_list_starts_with_slate_dark_and_light`: the row keys in order begin `mr-theme-row-slate`, `mr-theme-row-dark`, `mr-theme-row-light`, and each holds "Built in".
- `when_dark_offers_slate_then_dark`: the labels of the open "When dark" list begin "Slate", "Dark".
- `the_built_in_slate_has_no_rename_or_delete`: with Slate chosen, no `mr-theme-rename` and no delete button is drawn.

In `crates/app/src/theme/mod.rs` tests: `the_dark_built_in_look_is_slates`. `kit(true)` and `bundled(true)` draw the window in `#1a212c`, and `kit(false)` is unchanged from `look(Base::Light, &Resolved::default(), TEXT_SIZE)`.

Fill in each `// …` with the setup the neighbouring tests already use. The assertions above are the requirement.

- [ ] **Step 2: Run the tests and check that they fail**

Run: `cargo test -p mindrune appearance` and `cargo test -p mindrune theme`
Expected: compile errors on `Choice::BuiltIn(BuiltIn::…)` or failures on Slate.

- [ ] **Step 3: Implement the model and the looks** (appearance/mod.rs, theme/mod.rs, apply.rs) as described above.

- [ ] **Step 4: Implement the screen** (view/appearance/mod.rs) as described above.

- [ ] **Step 5: Run the whole suite, and fix the tests that pinned plain Dark**

Run: `cargo test --workspace --no-fail-fast`
Expected: every failure is a test that took plain Dark's colours to be the dark window's.
- A test that compares with `theme::kit(true)` already follows the change.
- A test that wrote a plain Dark colour literally should now take it from `theme::kit(true)`, or from Slate's file when it means Slate.
- A test about plain Dark itself chooses `BuiltIn(Dark)`.

List each changed test in the report, with one line on why. Do not weaken an assertion to make it pass.

- [ ] **Step 6: Run the checks**

Run: `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast`
Expected: clean, and all pass.

- [ ] **Step 7: Commit**

```bash
git add <the files changed>
git commit -m "feat(app): Slate is the dark side's built-in theme, Dark kept

Co-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>"
```

---

### Task 3: Demo, snapshots and the theme docs

**Files:**
- Modify: `crates/app/src/demo.rs` (a scene with plain Dark chosen)
- Modify: `crates/app/tests/snapshots.rs` (the new scene in `SCENES`, and the comment above it)
- Modify: `docs/themes.md`
- Modify: `README.md` if it names the built-in themes

**Interfaces:**
- Consumes: Task 2's `Choice::BuiltIn(BuiltIn::Dark)` and `Appearance::use_theme`.

- [ ] **Step 1: Add the scene** `plain-dark` to the demo's `SCENES`. It shows the "conversation" scene with the dark side set to plain Dark, the way the `theme-harbour` scene sets a user theme.

- [ ] **Step 2: Add `("plain-dark", None)` to `SCENES` in `crates/app/tests/snapshots.rs`**, after `("theme-large", None)`, and say in the list's comment that it shows plain Dark chosen.

- [ ] **Step 3: Check the scenes render**

Run: `cargo test -p mindrune --test snapshots`
Expected: pass. Then look at `target/snap/final/plain-dark-dark.png` and `target/snap/final/conversation-dark.png`. The first must show plain Dark's grey window, the second Slate's blue-grey one. Say in the report what you saw.

- [ ] **Step 4: Update `docs/themes.md`**
- The intro: the Appearance window keeps the built-in look of the side, Slate when dark.
- `base`: still plain Dark's or Light's colours for keys left out, not Slate's.
- A short list of the built-in themes: Slate (the dark default), Dark, Light. Clone Slate to start from its colours.
- The way back: Slate on the dark side.
- `slate.json` joins `dark.json` and `light.json` as names not read from the folder.

- [ ] **Step 5: Run the checks** (as in Global Constraints)
Expected: clean, and all pass.

- [ ] **Step 6: Commit**

```bash
git add crates/app/src/demo.rs crates/app/tests/snapshots.rs docs/themes.md
git commit -m "docs: Slate in the theme guide, a demo scene for plain Dark

Co-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>"
```
