# Slate, a built-in theme and the dark default

A short design. Jerod asked on 2026-11-30 for "another default theme. Maybe something more
dark/neutral but some color, with some blues". Its colours were tried on three drafts; Jerod
picked "Slate B": a soft blue-grey window, near-white text, your messages in a pale white-blue
bubble with navy text, blue strong buttons, green and orange kept for Ready and Needs you. The
colours are in `crates/core/themes/slate.json` on branch `theme-slate`.

## What Jerod decided

- Slate ships with the app as a built-in theme.
- Slate is what the dark side wears out of the box ("Yes, new default").
- Plain Dark stays a built-in theme anyone can pick ("Keep Dark").
- Approach A below ("A: three built-ins").

## Goals

- The built-in themes are Slate, Dark and Light. Each is listed with "Built in", can be cloned
  and exported, and cannot be renamed, deleted or have its colours changed.
- With nothing chosen for the dark side, the window wears Slate.
- Picking Dark for the dark side is kept across launches.
- Settings files written before this change keep working, and settings written after it still
  work in the app as it is today (older builds).

## Non-goals

- No light counterpart of Slate. Light stays as it is.
- No change to the theme file format.
- No way for themes in the folder to become built-in.

## Anti-goals

- A user's own theme with `"base": "dark"` must not change its look. `base` keeps meaning
  "missing keys take plain Dark's colours", as docs/themes.md promises theme makers.
- No file is written into the themes folder that the user did not make.
- Nothing animates when the theme changes.

## Approaches

- **A. Three built-in themes (picked).** "Built in" becomes a short list, not one per side.
  Slate's colours are compiled into the app from its JSON file. The settings keep their shape:
  an empty dark side means Slate, and plain Dark is saved as the name `dark`, which can never be
  a theme file's name. Slate behaves exactly as Dark and Light do, adds no files, and keeps old
  settings working.
- **B. Write `slate.json` into the themes folder on first launch, protected.** Rejected: it
  writes files the user did not ask for, can be edited or removed by hand, and would not pick up
  colour changes in later versions.
- **C. Slate as a user theme flagged "built in".** Rejected: every place that renames, deletes
  or changes a colour would have to check the flag, and it mixes built-in and user themes that
  the code keeps apart today.

## How it behaves (decided)

- **Choosing.** `Choice::BuiltIn` names one of three built-in themes, not a base. Each has a
  name ("Slate", "Dark", "Light"), an id (`slate`, `dark`, `light`) and a base (Slate and Dark
  are dark).
- **Settings.** The dark side's setting: empty means Slate, and choosing Slate saves it empty;
  `dark` means plain Dark; any other name is a user theme's stem as today. The light side: empty or `light` means Light. A name that
  names nothing loaded still falls back to the side's default, which is now Slate on the dark
  side. Older builds read `dark` as a stem nothing has, so they fall back to their own Dark.
- **Reserved names.** `slate` joins `dark` and `light` as a stem a theme file can never have.
  A `slate.json` in the folder is not read, as `dark.json` is not today, and a theme named
  "Slate" that is imported or cloned gets another stem, as a "Dark" one does now.
- **The list.** Built-in rows first, in the order Slate, Dark, Light, each with "Built in". The
  "When dark" field offers Slate and Dark, then the user's dark themes; "When light" offers
  Light, then the user's light themes.
- **Clone and export.** Cloning Slate makes a user theme with all of Slate's colours (every
  colour but the typed text, which follows Text) and `"base": "dark"`, named "Slate copy".
  Exporting Slate writes the same colours. Clone and export of Dark and Light stay as they are.
- **The way back.** Ctrl+Shift+0 and `--default-theme` put the dark side on Slate, the light
  side on Light. With the Appearance window open, the way back from a dark theme chooses Slate.
- **The Appearance window.** It keeps wearing the built-in look, now Slate when dark (Jerod did
  not object; my call, so the two windows match out of the box).
- **Existing users.** Anyone whose dark side is empty today, which includes anyone who picked
  plain Dark before this change, wears Slate after it. The settings cannot tell the two apart;
  accepted.

## Left to the builder

- The Rust shape of the three built-ins (an enum with `base()`, `name()`, `id()` is the obvious
  fit) and where Slate's JSON is compiled in. Its file moves out of the demo's way, e.g. to
  `crates/core/themes/slate.json` as now, read with `include_bytes!` and parsed once.
- How the main window's look is made for Slate: plain Dark's kit with Slate's colours laid
  over, as a user theme's are today.
- The demo: `--theme dark` shows the default dark look, Slate. The Slate demo scenes added while
  trying colours (`slate-*`, `theme-slate`, `appearance-slate`) are removed; one scene showing
  plain Dark chosen is added so the dark snapshots still cover it.
- docs/themes.md: the intro, "base", the way back and the built-in list are brought up to date.
