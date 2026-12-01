# Themes for MindRune

A theme sets the colours of MindRune's main window. It is one small JSON file. This page is for
you if you make themes, or if you build a site where people share them. It says what a theme
file may hold, what each colour paints, and what the app does with a file it is given.

Themes are chosen and changed in the Appearance window, a window of its own beside the main
one. That window always keeps the built-in look of the side, Slate when dark and Light when
light, with the built-in fonts and size, so no theme can make it hard to read.

A JSON Schema of the format is kept beside this page: [`theme.schema.json`](theme.schema.json).

## The built-in themes

The app comes with three themes. They are listed first, marked "Built in", and cannot be
renamed, deleted or have their colours changed.

- **Slate**: a soft blue-grey, the theme worn when dark until you choose another.
- **Dark**: the plain dark grey. It can be chosen for the dark side.
- **Light**: the theme worn when light until you choose another.

To make a theme from Slate's colours, clone Slate in the Appearance window: the clone holds
every colour of Slate's, on the dark base. Slate sets every colour but the typed text, which
follows Text, so a changed Text in the clone changes the typed text too.

## A theme file

A theme holds only what differs from the built-in theme it starts from. Here is a whole file:

```json
{
  "format": 1,
  "name": "Harbour",
  "author": "alex",
  "base": "dark",
  "colors": {
    "window.background": "#0f1720",
    "foreground": "#d8e1ea",
    "button.background": "#3d7fd9",
    "status.readyBackground": "#2f6fdb",
    "status.needsInputBackground": "#c8362f"
  }
}
```

The file is one JSON object. Every field may be left out. The fields are:

- `format`: the version of the format the file was written for, a whole number. Today it is 1.
  It stays 1 for as long as changes only add keys. A whole number of 0 or more is read in any
  JSON spelling: `2` and `2.0` are both 2, and one too large for the app is read as the largest
  there is, so the file counts as newer. A file without it is read as format 1, and so is one
  with anything else (a string, a negative number, a fraction). Whatever the file holds there,
  the app writes it back as it was: the value is kept, its spelling may not be (`2.00` is
  written `2.0`, see "Written back as it was" below).
- `name`: what the list of themes shows. At most 60 characters are kept. Control characters
  and hidden characters (direction marks, invisible spaces) are taken out, and the name is made
  one line. A file without a name, or with one that is not text or is empty once cleaned,
  takes the name of its file, without `.json`; a name that is not text or is empty is written
  back as it was, until the theme is renamed in the Appearance window or imported (see below).
- `author`: who made the theme. It is shown beside the name, in quieter text. It is kept to 60
  characters in the same way. An author that is not text, or is empty once cleaned, is not
  shown, and is written back as it was.
- `base`: `"dark"` or `"light"`. This is the built-in theme that gives every colour the file
  leaves out: plain Dark or Light. Slate is not a base, so a key left out of a file on the dark
  base takes plain Dark's colour, not Slate's. The base also decides on which side the theme
  is offered: a theme on the dark base can be the theme worn when dark, and one on the light
  base the theme worn when light. A file without a `base`, or with any other value, is on the
  light base when its `window.background` is pale, and on the dark base otherwise. Pale means
  a relative luminance above 0.179, the point where black writing reads better on it than
  white. Any other value is written back as it was, since a later version may know it, until
  the window colour is changed or taken out in the Appearance window: then the app writes the
  base the theme has had since it was read, `"dark"` or `"light"`, so the theme stays on its
  side. A file with no `base` at all has the base worked out so written into it.
- `colors`: the colours, each under its key from the table below. Anything that is not an
  object here counts as no colours, and is written back as it was until a colour is set on the
  Appearance window. Then the app writes an object that holds that colour: the value that was
  not an object cannot be kept beside it, and is gone.

## Colours

A colour is written in one of four shapes, a `#` followed by hex digits:

| Shape | Example | Meaning |
|---|---|---|
| `#RGB` | `#0f8` | each digit doubled: `#00ff88` |
| `#RGBA` | `#0f8c` | the same, with an alpha digit |
| `#RRGGBB` | `#3d7fd9` | red, green and blue |
| `#RRGGBBAA` | `#3d7fd980` | the same, with an alpha: `00` is clear, `ff` is solid |

Upper and lower case are both read. Nothing else is a colour: no names like `red`, no `rgb()`,
no space before or after. When the app sets a colour it writes `#rrggbb` in lower case, or
`#rrggbbaa` when the colour is not solid. A colour the app did not change is written back as it
was.

In the Appearance window, every colour picked with the picker is solid (alpha `ff`), whatever
the theme held for that key. To make a colour see-through, type its eight digits (`#rrggbbaa`)
in its row; picking afterwards makes it solid again.

The alpha of `window.background`, `tile.background` and `menu.background` themselves is not
used: those three are always drawn solid. A key that follows one of them takes its colour with
the alpha, so `"window.background": "#0f172080"` with no `code.background` makes code blocks
half see-through, and `input.background` takes the alpha of `tile.background` the same way.
`menu.background` is drawn solid even when it follows a see-through window.

## The keys

The app knows 32 keys. They are listed here in the order the Appearance window shows them,
which is also the order the app writes them in. "Shown as" is the row's name in that window.

The last column says what a key takes when the file leaves it out. "The built-in theme" means
the colour of the file's base in the version of the app in use. "Follows" means: when the file
sets the other key, or a key that one follows, this key takes that colour too. When the file
sets none of them, the key has the built-in theme's colour. For a file on the dark base that is
plain Dark's colour, not Slate's.

| Key | Shown as | What it colours | When left out |
|---|---|---|---|
| `window.background` | Window | The ground of the window: the strip along the top, under the sidebar, and round the panel the tiles sit on | the built-in theme |
| `foreground` | Text | Most writing and icons: titles, replies, labels | the built-in theme |
| `descriptionForeground` | Quieter text | Quieter writing and icons: times, hints, details, the words in an empty field | the built-in theme |
| `border` | Lines and edges | Lines between parts, and the edges of tiles, boxes and fields | the built-in theme |
| `accent` | Accent | The outline of the focused tile, where a dragged tile will land, links, the tint of selected text, chosen options in a question, a switch that is on (see below) | the built-in theme |
| `focusBorder` | Keyboard focus | The ring round what the keyboard is on, and the outline of the message field while it has the keyboard | follows `accent` |
| `errorForeground` | Errors | Errors, "Deny", a usage line from 90 percent, the tint of removed lines in a change | the built-in theme |
| `warningForeground` | Warnings | Warnings, a usage line from 75 percent | the built-in theme |
| `successForeground` | Ticks and gains | Ticks in a task list, counts of added lines, the tint of added lines in a change | the built-in theme |
| `tile.background` | Tiles and boxes | The tiles and the panel they sit on, the boxes in them, and fields (see below) | the built-in theme |
| `menu.background` | Menus and dialogs | Menus, the lists of pickers and dialogs, and more of the window (see below) | follows `window.background` |
| `userMessage.background` | Your messages | The bubble behind each message you sent | the built-in theme |
| `userMessage.foreground` | Text of your messages | The writing in that bubble | follows `foreground` |
| `input.background` | Message box | The field you type a message in | follows `tile.background` |
| `input.foreground` | Text you type | The writing and the caret in that field | follows `foreground` |
| `button.background` | Strong button | The button to press first ("Allow once", the first choice) and the send button | follows `foreground` |
| `button.foreground` | Text on the strong button | The writing on those buttons, and the send button's arrow | the built-in theme |
| `button.secondaryBackground` | Plainer buttons | The other buttons with a fill, such as "Always allow", the other choices, "Deny", "Cancel", "Check again", "Jump to latest", "Restart" and the quit question's "Quit" | the built-in theme |
| `status.readyBackground` | Ready | The title bar and the sidebar row of a session that is ready, and the tray icon's dot | the built-in theme |
| `status.readyForeground` | Text on ready | The writing on that title bar and row | the built-in theme |
| `status.needsInputBackground` | Needs input | The title bar, the sidebar row and the outline of the tile of a session that needs you, the edge of a request that waits for you, and the tray icon's dot | the built-in theme |
| `status.needsInputForeground` | Text on needs input | The writing on that title bar and row | the built-in theme |
| `code.background` | Code blocks | Code blocks in replies, and the boxes of a tool's output or a file's content | follows `window.background` |
| `code.foreground` | Code | The writing in those blocks and boxes | follows `foreground` |
| `syntax.keyword` | Keywords | Keywords in code | the built-in theme |
| `syntax.string` | Strings | Strings in code | the built-in theme |
| `syntax.number` | Numbers | Numbers in code | the built-in theme |
| `syntax.comment` | Comments | Comments in code | the built-in theme |
| `syntax.type` | Types | Names of types in code | the built-in theme |
| `syntax.function` | Functions | Names of functions in code | the built-in theme |
| `syntax.property` | Properties | Names of fields and properties in code | the built-in theme |
| `syntax.punctuation` | Punctuation | Brackets, commas and other punctuation in code | the built-in theme |

The names follow VS Code's where the element is the same.

### What the shared colours also paint

The app draws with a toolkit, and the toolkit uses one colour for several parts. A key that
sets one of those colours changes all of them. What you will see change:

- `menu.background`: menus, the lists of pickers and dialogs; the frame round the message box;
  in replies, the header row of tables, the boxes of diagrams, and the ground that the added
  and removed lines of a change are tinted from; the bar of the picture viewer; a tile's chip
  while it is dragged; a small error line that floats over the window; and the box of the
  sign-in command.
- `tile.background`: the tiles and the panel they sit on; a permission request and a choice
  box; and the ground of diagrams in replies.
- `accent`: besides the outline of the focused tile, the line and outline where a dragged tile
  or row will land, and the wash over a tile while something is dropped on it; links; the tint
  of selected text in fields and replies; the mark of a chosen option in a question; the
  Remote Control switches while they are on; "Remote" in a tile's title bar.
- `errorForeground` and `successForeground` tint the removed and added lines of a change over
  the ground of `menu.background`, so both keys show there.

Tooltips are not part of a theme: they keep the toolkit's own light or dark grey.

No key paints the Appearance window: it keeps the built-in colours of the system's side,
Slate's when dark and Light's when light, whatever theme is chosen. In it, only the swatches,
the colour values beside them, the colour the picker shows and whether a row says "Hard to
read" come from the theme chosen there.

Some colours are not keys. The wash under the pointer, pressed states, shadows and a few of the
quietest greys are worked out by the app from its built-in theme. A later version may make keys
of some of them, under the rules below.

## How the app reads a file

A theme file is read as data and nothing else. Nothing in it is used as a path, opened, fetched
or run. Only three things make the app refuse a file:

- It is larger than 256 KB: "That file is too large to be a theme."
- It is not JSON: "That file is not a theme: it is not JSON."
- It is JSON, but not an object: "That file is not a theme: it is not a JSON object."

Everything else loads:

- A file may start with a UTF-8 byte order mark, as some editors on Windows write one.
- A field of the wrong type takes its default, as if it were not there. The value is kept all
  the same, and written back as it was when the app writes the file again, until the app sets
  that field itself (a rename sets the name, a colour set sets `colors`, and a change of
  `window.background` sets `base`).
- A colour that cannot be read (`"#12"`, `"red"`, a number) is skipped. Its key takes its
  default, and the Appearance window says how many values of the theme's file could not be
  read.
- A key or a field the app does not know is kept and ignored. When the app writes the file
  again, after a change in the Appearance window, it is still there, as it was.
- A file whose `format` is higher than this version's is read all the same. The Appearance
  window says the theme was made for a newer version and shows what this version knows.

**Written back as it was**, on this page, means the same JSON value, not the same bytes. A
string, `true`, `false` and `null` are written back unchanged, and a list or an object with what
it holds by the same rule (an object's entries in the order of their names). A number keeps its
value but not always its spelling: `2.00` and `2e0` are written `2.0`, and `1E2` is written
`100.0`. A number with more digits than the app holds, such as a whole number above 2^64, is
written as the nearest one it holds.

The Appearance window also marks a row "Hard to read" when its writing has a contrast below 3
to 1 with what it is written on (the contrast ratio of the WCAG). Nothing is refused for it.

## The promise

A theme file that the app once read is read by every later version, and every colour it sets
stays as set. What it leaves out takes the default of the version in use.

The rules that keep the promise, as they touch you:

1. **An old file keeps working.** A key the file leaves out takes its default, so a file made
   today still loads when the app has more keys.
2. **A new key follows an old one.** When a later version adds a key, its default follows the
   nearest key that exists already, where that makes sense. A theme made before it stays of a
   piece: a red theme's new part is red, not the base's grey.
3. **A key is never removed and never given another meaning.** When a key has to be split or
   renamed, its old name is still read, for good, and feeds the new keys.
4. **A key the app does not know is kept and ignored.** A theme made for a newer version loads
   in an older one, and the older one does not drop what it did not understand.
5. **`format` only says which version wrote the file.** A higher number is still read; a lower
   one is always read. The app writes back the `format` the file had, with its value kept
   though its spelling may not be (`2.0` stays `2.0`, `2.00` is written `2.0`), and never
   lowers it.

One thing follows from rule 1. The built-in themes may be tuned between versions. A theme sets
only some keys, so in the keys it leaves out it follows such a change. A theme is its base plus
its changes, not a frozen copy of every colour.

## Where themes live

Each theme of yours is one file in a folder named `themes`, beside the app's settings file:

| System | Folder |
|---|---|
| Linux | `$XDG_CONFIG_HOME/mindrune/themes`, or `~/.config/mindrune/themes` when `XDG_CONFIG_HOME` is not set or is not an absolute path |
| macOS | `~/Library/Application Support/mindrune/themes` |
| Windows | `%APPDATA%\mindrune\themes` |

MindRune is built and tried on Linux first. The other two are where the toolkit it is built on
keeps an app's settings on those systems.

The folder is made the first time the app writes a theme into it. The app reads it when it
starts and each time the Appearance window opens, so a file you put there by hand shows up the
next time you open the window. A file is read only when:

- its name is `{name}.json`, where `{name}` is 1 to 40 characters of `a` to `z`, `0` to `9`
  and `-` (so `harbour.json` and `sea-glass-2.json`, but not `Harbour.json` or `sea glass.json`);
- its name is not `slate.json`, `dark.json` or `light.json`, which belong to the built-in
  themes;
- it is a file, or a link to one, of at most 256 KB.

Anything else in the folder is left alone. A file in the folder that the app cannot read as a
theme (too large, not JSON, not an object) is passed over, and nothing in the window says so.
The three sentences of refusal above are shown only when you import a file. The files are
taken in the order of their names, and at most 200 are read. When there are more, the
Appearance window says how many were not read.

A theme's file keeps its name. Renaming a theme in the Appearance window changes the `name` in
the file, not the file's own name.

## Importing and exporting

**Import**, under the list of themes, asks for a file and reads it by the rules above. If it is
a theme, the app writes a copy into the themes folder, with a file name made from the theme's
name: lower case, every run of other characters made one `-`, cut to 40 characters, `theme`
when nothing is left, and `-theme` after a name that comes out as `slate`, `dark` or `light`.
A name that is taken gets `-2`, `-3` and so on after it. Nothing in the folder is written over,
and the file you chose is not touched. A file without a `name`, or with one that is not text
or is empty, takes the name of the file it came from, or, when that has nothing plain in it
either, the name of its new file without `.json` (such as `theme`). The copy holds the name
shown as its `name`, so the theme keeps it.

**Export** asks where to save the chosen theme and writes it there as the app would write its
file now: the same shape as above, the name cleaned, a `base` added when the file had none,
changes not yet saved included, only the colours the theme sets, and every field or key the
app does not know, and every value it cannot read, kept as it was. It works for the built-in
themes too, as a file named after the theme, such as `slate.json`. Dark's and Light's name a
base and set no colour; Slate's names the dark base and sets every colour but the typed text,
which follows Text. A theme cannot be saved inside Claude Code's own folder.

The app writes a file as pretty JSON with two spaces. The known fields come first, in the
order of the example. In `colors`, the known keys come in the order of the table, then the
others in the order of their names. Unknown fields come last.

## Fonts and text size are not part of a theme

The text font, the code font and the text size (12 to 16 points) are settings of the app, set
in the Appearance window, where each font is chosen from a list of the fonts the computer has.
They hold whatever theme is worn, and they reach the main window only. A font is something one
computer has and another lacks, and a size is about one person's eyes, so neither travels well
in a shared file. A theme file never sets them. If a file has a field such as `fonts`, it is
kept and ignored, as any unknown field is.

## If a theme cannot be read on screen

The Appearance window can always be read, whatever theme is chosen. Two ways bring the main
window back to the default built-in themes, Slate when dark and Light when light:

- **Ctrl+Shift+0**, in either window, puts the side the main window shows now back on its
  default built-in theme, and keeps that in the settings. With the Appearance window open, it
  acts on the theme chosen there: the list chooses the default built-in theme of that theme's
  base, Slate for a dark theme (plain Dark included) and Light for a light one, and the
  setting of that base's side is cleared only when it names the theme chosen. No other side's
  setting is touched. A colour being typed is put back as it was, and a name being typed is
  dropped.
- Starting the app with **`--default-theme`** wears Slate and Light for that run. The
  settings and the theme files are not changed. When MindRune is already running, the running
  app does the same for the rest of its run, and an open Appearance window chooses the
  default built-in theme of the chosen theme's base, as Ctrl+Shift+0 does, without touching
  the settings.

Neither touches the theme's file.
