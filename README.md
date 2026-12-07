# MindRune <img src="assets/icon/mindrune-128.png" alt="The MindRune icon" width="40">

MindRune is a desktop window for [Claude Code](https://claude.com/claude-code) that puts a wide screen to use. Several sessions sit side by side in one window, each as wide as you like, and you can see at a glance which are working, which are waiting for you and which have finished.

It is written in Rust on the [Rune](https://github.com/anomalyco/rune) toolkit. It is an unofficial client: it does not talk to a model itself. It starts the `claude` program you already have, and Claude Code does all the agent work.

![Four sessions in one window: two full height, and two stacked in the third column. One has finished, one needs an answer and one is working.](docs/images/four-slate.png)

## See it at work

Sessions opened into tiles from the sidebar, moved between projects by dragging, and a new group made and named.

[![Sessions opened into tiles, dragged between groups in the sidebar, and a new group named.](docs/images/demo.gif)](docs/images/demo.mp4)

## Why

On an ultrawide monitor a single narrow conversation column leaves most of the screen empty. And with several sessions running in different projects, a lot of time goes into switching between them only to check whether one is done or needs an answer. MindRune is built to remove both.

- The width of a conversation is your choice, never a fixed narrow column.
- Several sessions are visible and usable at once, tiled side by side.
- The window always shows which sessions are working, which need you and which have finished.
- The model in use is visible wherever you type, and the usage limits are always visible as plain text.
- Everything else behaves the way a Claude Code user expects.

## Features

### Many sessions, side by side

Sessions open in tiles across the window, with up to two stacked in a column. Drag a tile by its title bar to move it, drag a session from the sidebar to open it where you drop it, and drag the edges between tiles to give each the width it needs.

![Three sessions side by side: one finished conversation, one turn finished out of sight, and one waiting for permission.](docs/images/tiles.png)

### See at a glance who needs you

A session that is ready turns its tile's title bar and its sidebar row green. One that needs you, for a permission or a question, turns them orange. Both stay until you act on it. A working session shows a small spinner in its row.

On Linux, a desktop notification tells you when a session is ready or needs you while you are in another app, and the tray icon shows a green or orange dot.

### A sidebar that keeps your projects in order

Sessions are listed under their folders, read from Claude Code's own session history, so the ones you started in a terminal are there too. Groups can be renamed, folded, hidden, and made of your own. A session moves to another group by dragging it there or from its menu.

A group moves up only when you send a message in it. Moving a session never reshuffles the list.

Deleting a session or a group puts it in a Deleted view for a week, where it can be recovered. After that it is removed for good: its transcript and its own folders go from Claude Code's folder too, so it is gone from `claude --resume`. The prompts typed in a terminal stay in Claude Code's own prompt history, which MindRune never changes.

### Answer Claude in the window

Permission requests and Claude's questions are answered in the tile, with buttons. When Claude's turn ends with a decision for you, it offers up to three choices as buttons, and a click sends that answer at once.

While Claude works through a task list, a checklist above the message box ticks off each step as it is done.

![A session working through a checklist of tasks.](docs/images/tasks.png)

### A panel for the focused session

The panel beside a session shows what fills its context, the files it changed, and a switch for Remote Control.

![A session with the panel open on its context and its four changed files.](docs/images/panel.png)

### Models, effort and usage in plain sight

Each tile has pickers for the model, the effort level and the permission mode, right under the message box. The sidebar shows how much of the current session limit and the weekly limit you have used, and when each resets.

### Attachments

Paste, pick or drop images, and add files by path. A press on a picture opens it large.

### Keeps running in the background

Closing the window does not end the app. A tray icon keeps it running, so sessions carry on while the window is closed. Quit with Ctrl+Q or from the tray icon's menu.

### Themes and fonts

Light, dark or following the system, with three built-in themes: Slate, worn when dark out of the box, plain Dark and Light.

<p>
  <img src="docs/images/four-dark.png" alt="The four sessions in the plain Dark theme." width="49%">
  <img src="docs/images/four-light.png" alt="The four sessions in the Light theme." width="49%">
</p>

Any built-in theme can be cloned and its colours changed in the Appearance window (Ctrl+comma). It is a window of its own, so you can put it beside the main window and watch each change land there. It always keeps the built-in look, Slate when dark, so it stays readable whatever you choose.

The text font and the code font are chosen from the fonts your computer has, and the text size from 12 to 16. A theme is a small JSON file that can be exported, imported and shared, and keeps working in later versions. [docs/themes.md](docs/themes.md) describes the format for people who make themes.

## Running it

You need Claude Code installed and signed in, and the Rust toolchain named in `rust-toolchain.toml`. Linux comes first; other systems are not yet looked at.

```bash
cargo run --release -p mindrune
```

Closing the window does not end the app. Quit with Ctrl+Q, from the tray icon's menu, or with:

```bash
cargo run --release -p mindrune -- --quit
```

On a Linux desktop, `scripts/install-desktop-entry.sh` adds MindRune and its icon to the launcher.

### Trying it without Claude Code

The demo opens the window with made-up sessions, and never starts Claude Code:

```bash
cargo run -p mindrune -- --demo
```

Or open the window of the screenshots above. Every session in its sidebar opens, and its groups can be renamed and its sessions moved between them. None of that is saved:

```bash
cargo run --release -p mindrune -- --demo --scene readme-four --size 1800x900
```

`scripts/readme-screenshots.sh` takes the screenshots again from the demo.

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
