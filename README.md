# MindRune

<img src="assets/icon/mindrune-128.png" alt="The MindRune icon" width="96">

MindRune is a desktop window for [Claude Code](https://claude.com/claude-code) that puts a wide screen to use. Several sessions sit side by side in one window, each as wide as you like, and you can see at a glance which are working, which are waiting for you and which have finished.

It is written in Rust on the [Rune](https://github.com/anomalyco/rune) toolkit. It is an unofficial client: it does not talk to a model itself. It starts the `claude` program you already have, and Claude Code does all the agent work.

## Why

On an ultrawide monitor a single narrow conversation column leaves most of the screen empty. And with several sessions running in different projects, a lot of time goes into switching between them only to check whether one is done or needs an answer. MindRune is built to remove both.

## Goals

- The width of a conversation is your choice, never a fixed narrow column.
- Several sessions are visible and usable at once, tiled side by side.
- The window always shows which sessions are working, which need you and which have finished.
- The model in use is visible wherever you type.
- The usage limits are always visible as plain text.
- Everything else behaves the way a Claude Code user expects.

## What it does today

- Sessions in tiles, side by side, with up to two stacked in a column.
- A sidebar of sessions grouped by folder, read from Claude Code's own session history.
- Permission requests and questions answered in the window.
- Pickers for the model, the effort level and the permission mode.
- A panel for the focused session: its context, its file changes and a Remote Control switch.
- Attachments: images pasted, picked or dropped, and files by path. A press on a picture opens it large.
- The app keeps running when its window is closed, with a tray icon, so sessions carry on in the background.
- Deleting a session or a group: it waits a week in a Deleted view, where it can be recovered, and is then removed for good: its transcript and its own folders are removed from Claude Code's folder too, so it is gone from `claude --resume`. The prompts typed in a terminal stay in Claude Code's own prompt history, which MindRune never changes.
- Colours: a session that is ready turns its tile's title bar and its row green, and one that needs you turns them orange, until you act on it.
- On Linux, a desktop notification when a session is ready or needs you while you are in another app (the Appearance window is not another app), and a green or orange dot on the tray icon.
- Themes: light, dark or following the system, three built-in themes: Slate (worn when dark out of the box), plain Dark and Light; and a clone of any built-in theme with its colours changed in the Appearance window (Ctrl+comma). It is a window of its own, so you can put it beside the main window and watch each change land there, and it always keeps the built-in look, Slate when dark, so it stays readable whatever you choose.
- The text font and the code font are chosen from a list of the fonts your computer has, and the text size from 12 to 16.
- A theme is a small JSON file that can be exported, imported and shared, and keeps working in later versions. [docs/themes.md](docs/themes.md) describes the format for people who make themes.

Screenshots will follow.

## Running it

You need Claude Code installed and signed in, and the Rust toolchain named in `rust-toolchain.toml`. Linux comes first; other systems are not yet looked at.

```bash
cargo run --release -p mindrune
```

Closing the window does not end the app. Quit with Ctrl+Q, from the tray icon's menu, or with:

```bash
cargo run --release -p mindrune -- --quit
```

To look at the window without Claude Code, with made-up sessions:

```bash
cargo run -p mindrune -- --demo
```

On a Linux desktop, `scripts/install-desktop-entry.sh` adds MindRune and its icon to the launcher.

## How it is built

The window never speaks to Claude Code directly. It talks to an agent through a small seam, so the two can change apart:

| Crate | What it is |
| --- | --- |
| `crates/agent` | The seam between a window and an agent, with a fake agent for tests |
| `crates/claude` | The adapter that runs Claude Code and reads its session history |
| `crates/core` | The app's state and rules, with no window |
| `crates/app` | The window, on Rune |
| `crates/probe` | A tool that records the protocol for test fixtures |

The design and the plans it was built from are in `docs/`.

## License

MIT. See [LICENSE](LICENSE).
