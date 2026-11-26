# Themes: choosing, changing and sharing how MindRune looks

Design document, 2026-11-20. Status: awaiting Jerod's approval. Nothing is built yet.

## 1. Why this exists

MindRune has a dark and a light look and follows the system's setting. There is no way to pick
one in the app, and nothing can be changed. Jerod wants what a good editor offers: the two
defaults stay as they are, anyone can clone one and change it, and a theme is a JSON file that
can be exported, imported and shared, so that sites where people trade themes become possible.

In Jerod's words: "I just want options to tweak things as I see fit." Somebody might want blue
instead of green for a finished session, or red for one that needs input. Somebody is colour
blind and needs the colours to be different. Somebody hates the default font. And: "It should
always be backwards compatible, so as new features are added, the old themes still work, they
just might be missing a color for a certain element, and it will be given the default color."

## 2. What the editors do, and what is taken from each

Read on 2026-11-20 from the editors' own documentation.

| Editor | What it does | Taken here |
|---|---|---|
| VS Code | A theme file has a `type` (dark or light) and a `colors` object of dotted ids such as `button.background`. A colour the file leaves out comes from the defaults, and a default can point at another colour, so `foreground` is used "only if not overridden by a component". Colours are `#RGB`, `#RGBA`, `#RRGGBB` or `#RRGGBBAA`. The system's light or dark setting can pick between a preferred light and a preferred dark theme. Fonts are user settings, not part of a theme. | The shape of the file, the dotted names (VS Code's own name where an element is the same), the chain of defaults, the colour syntax, fonts kept apart, the light and dark pair. |
| Zed | A theme file carries `name`, `author` and an `appearance`. The setting is `mode: system, light or dark` with one theme named for light and one for dark. Loose theme files in a `themes` folder are loaded. A published JSON schema describes the format. | The setting's three modes, the themes folder, a schema file. |
| JetBrains | `dark: true or false` picks the base that the file customises. Properties an older or newer release does not know are ignored, so one file can serve several releases. | Unknown keys never break a file. |
| Helix | `inherits = "other"` and then only the keys that differ. | A theme file holds only what differs from its base. |
| Sublime | A user's file of the same name is merged over a theme. | Not taken: one way to change a theme (clone it) is enough. |

## 3. Goals, non-goals, anti-goals

**Goals**

- Choose in the app: follow the system, always light, or always dark. Today's behaviour (follow
  the system, with the two built-in themes) is the default.
- The built-in Dark and Light cannot be changed. Either can be cloned, and a clone can be
  renamed, changed and deleted.
- A clone's colours can be changed element by element: the window, the text, the buttons, the
  status colours (ready, needs input), the input box, the user's messages, code.
- The font and its size can be chosen, for text and for code.
- A change shows in the whole window at once. The window is the preview.
- A theme can be exported to a JSON file and imported from one.
- A theme file made today loads in every later version of the app.

**Non-goals** (not in this work; the format leaves room for each)

- A site or a gallery for themes. This work only makes one possible.
- Reading VS Code's or another editor's theme files.
- Changing the app's icon, the roundness of corners, spacing or motion.
- A theme of its own for one session or one project.
- Carrying themes between machines.

**Anti-goals** (it has failed if any of these happens)

- A theme that worked stops loading, or looks broken, after an update of the app.
- A theme leaves the window unreadable with no way back.
- An imported file does anything but set colours: no paths, no addresses fetched, nothing run.
- Switching themes flickers, or changes where things are.

## 4. The theme file

A theme is one JSON object. Only what differs from its base is written.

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

- `format`: the number of the file format, 1. It stays 1 for as long as changes only add keys.
- `name`: what the list of themes shows. A file without one takes its file's name.
- `author`: optional, shown beside the name.
- `base`: `"dark"` or `"light"`, the built-in theme that fills in what the file leaves out.
  A file without one counts as dark when its `window.background` is dark, and as dark when it
  has none.
- `colors`: element ids and colours. A colour is `#RGB`, `#RGBA`, `#RRGGBB` or `#RRGGBBAA`.

### 4.1 The promise, and the rules that keep it

**A theme file that the app once read is read by every later version. Every colour it sets
stays exactly as set. What it leaves out takes the default of the version in use.**

That is VS Code's meaning of a default, and Jerod's ("it will be given the default color"). It
has one consequence to know: the built-in Dark and Light may be tuned between versions (a grey
made lighter, as on 2026-11-20), and a clone follows such a change in the keys it does not set.
A clone is its base plus the changes made to it, not a frozen copy of every colour.

1. **A missing key takes its default.** Every key has a default rule, which is one of two: the
   base theme's own colour, or "follows another key". `sideBar.background` follows
   `window.background`; `button.secondaryForeground` follows `foreground`.
2. **A new element follows an old one.** When a later version adds an element, its key's
   default follows the nearest key that already exists wherever that makes sense, so a theme
   made before it stays of a piece: a red theme's new box is red-tinted, not the base's grey.
3. **A key is never removed and never changes its meaning.** When a key must be split or
   renamed, the old name stays readable for good and feeds the new ones.
4. **An unknown key is kept and ignored.** A theme made in a newer version loads in an older
   one, and when the older one saves it, the keys it did not know are still in the file.
5. **A value that cannot be read is skipped, not fatal.** That key takes its default, and the
   theme's row says how many values were skipped. Only a file that is not a JSON object is
   refused.
6. **A higher `format` is still read.** The app reads what it knows and says the theme was
   made for a newer version. A lower one is always read.
7. **Tests hold the promise.** One test keeps a list of every key ever shipped and fails when
   one is gone. Another loads a kept theme file of every released format and checks that each
   colour it sets comes out as set and that every key of the app resolves to a colour.

### 4.2 The elements of the first version

The names follow VS Code's where the element is the same. The table is the proposal; the build
plan fixes the final list after checking each key against what the window really draws, and
each key gets a test that it changes something visible.

| Group | Keys | Default |
|---|---|---|
| Base | `window.background`, `foreground`, `descriptionForeground` (quieter text), `border`, `focusBorder`, `accent` | the base theme |
| | `errorForeground`, `warningForeground`, `successForeground` | the base theme |
| | `selection.background` | follows `accent` |
| Sidebar | `sideBar.background` | follows `window.background` |
| | `sideBar.foreground` | follows `foreground` |
| | `list.hoverBackground`, `list.activeSelectionBackground` | the base theme |
| Tiles | `tile.background` (a session's tile, and boxes in it) | the base theme |
| | `menu.background`, `dialog.background` | follow `tile.background` |
| Messages | `userMessage.background` | the base theme |
| | `userMessage.foreground` | follows `foreground` |
| Input box | `input.background`, `input.border` | the base theme |
| | `input.foreground` | follows `foreground` |
| | `input.placeholderForeground` | follows `descriptionForeground` |
| Buttons | `button.background`, `button.foreground` (the strong button) | the base theme |
| | `button.secondaryBackground` (the plainer buttons) | the base theme |
| | `button.secondaryForeground` | follows `foreground` |
| | `button.dangerForeground` ("Deny") | follows `errorForeground` |
| Status | `status.readyBackground`, `status.readyForeground` | the base theme (green, light writing) |
| | `status.needsInputBackground`, `status.needsInputForeground` | the base theme (orange, dark writing) |
| | (the dot on the tray icon takes the two status backgrounds of the theme in use) | |
| Code | `code.background`, `code.foreground` | the base theme |
| | `syntax.keyword`, `syntax.string`, `syntax.number`, `syntax.comment`, `syntax.type`, `syntax.function`, `syntax.property`, `syntax.punctuation` | the base theme |
| | `diff.insertedForeground` | follows `successForeground` |
| | `diff.removedForeground` | follows `errorForeground` |

Colours the window derives today (the wash under the pointer, pressed states, shadows, the
quietest greys) stay derived, from the theme's own colours. Each can become a key later under
rule 2.

## 5. Fonts

The font and its size are settings of the app, not part of a theme file. They hold whatever
theme is chosen. This is VS Code's and Zed's way, and the reason is practical: a font is
something a machine has or lacks, and a size is about one person's eyes, so neither travels
well in a shared file. The colour of text is a colour, and is in the theme (`foreground`).

- **Text font** and **code font**: a family's name. A family the machine does not have falls
  back to the default, and the setting says so. (See "Changed after the first look": a font is
  chosen from a list of the computer's fonts.)
- **Text size**: one number, 13 by default, within a range the window is tested at. The
  window's other sizes of text (small labels, code) keep their proportion to it. The toolkit
  is not changed for this, and some of its own parts have fixed heights (a menu's rows are 28
  points), so the range is what those hold: proposed 11 to 16, measured in the plan.

A later version can let a theme file suggest fonts in an optional block. Rule 4 means such a
file still loads in this version.

## 6. Choosing a theme

Kept in the app's settings, in the shape Zed uses:

- **Mode**: follow the system (the default), always light, or always dark.
- **Light theme** and **dark theme**: which theme each mode uses. The defaults are the two
  built-in ones. A theme is offered for the side its `base` names.

When a chosen theme's file is gone or cannot be read, its side falls back to the built-in one.

## 7. Where themes live

- Each theme of the user's is one file in a `themes` folder beside the app's settings file
  (`~/.config/mindrune/themes` on Linux). The app reads the folder at start and when the
  Appearance screen opens, so a file put there by hand shows up too.
- **Import** asks for a file, reads and checks it, and writes a copy into the folder. A name
  already taken gets a number after it. Nothing is overwritten.
- **Export** asks where to save and writes the file, in the same shape, with only the keys
  that differ from the base.
- The app writes a theme's file whole, through a temporary file and a rename, as its settings
  are written.

## 8. The Appearance screen

Opened from a button at the sidebar's foot, beside "Quit". It is a panel over the right side
of the window. The rest of the window is not dimmed, so it shows every change at once. (See
"Changed after the first look": the screen is a window of its own.)

While the screen is open, the window wears the theme chosen in the list, whatever the mode:
choosing a Light clone while the system is dark shows the window light. A line says which
theme is being shown and which is in use, with "Use this theme" to make it the theme of its
side. Closing the screen puts the window back in the themes in use.

- **At the top:** the mode (system, light, dark), and the theme used in light and in dark.
- **Themes, on the left:** Dark and Light, marked as built in, then the user's own. For a
  theme: Clone, and for one of the user's: Rename, Export, Delete (asked first). Import is
  under the list.
- **The chosen theme's colours, on the right:** grouped as in 4.2. Each row names the element
  in plain words ("Plainer buttons"), with a swatch and its colour as text. A changed value
  has a mark that sets it back to its default. A built-in theme shows its colours but they
  cannot be changed: its rows say "Clone to change".
- **Changing a colour:** type or paste a hex value, or open a small picker under the swatch.
  The toolkit has no colour picker, so one is built here: a field of colour with sliders, and
  the hex value beside it.
- **Text:** the two fonts and the size, under the themes.
- A change is saved as it is made. There is no Save button and no Cancel: the mark on each row
  and Delete are the way back.

**A way back from an unreadable theme.** Three things together: the screen warns on a row
whose writing is too close to what it is written on; a shortcut sets the mode's theme back to
the built-in one; and starting with `--default-theme` does the same.

## 9. Safety of a file from somewhere else

A theme file from a site is a stranger's input. It is read as data only.

- A file larger than a small limit (proposed: 256 KB) is refused before it is parsed.
- Only the fields named in section 4 are used. Names and authors are held to a length and to
  plain text, as the choice box's text is.
- A colour is one of the four hex shapes or it is skipped. Nothing in a file is a path, an
  address or a command, and nothing in it is ever opened, fetched or run.
- A file's name in the folder is made by the app from the theme's name, from safe characters
  only, and never leaves the folder.

## 10. What is decided, and what is left to the builder

**Decided by Jerod:** built-in themes plus clones; a settings screen with a picker; JSON
import and export; like VS Code and the other editors; old themes always keep working, with
defaults for what they lack; colours for buttons, the window, text and the status marks; font
and size can be chosen.

**My calls, for Jerod to check:**

1. Fonts and size are app settings, not part of a theme file (section 5).
2. One way to customise: clone a theme. No separate layer of overrides over a theme.
3. Themes are files in a folder, not entries in the settings file (section 7).
4. A change saves at once, with no Save or Cancel (section 8).
5. The first version's elements are the table in 4.2, and the rest stays derived.
6. The way back from an unreadable theme is a warning, a shortcut and a launch option.
7. A page in `docs/` describes the format for people who make themes or sites, and a JSON
   schema file is kept beside it.
8. A clone follows its base in what it does not set, so a tuned default reaches it (4.1).
   Export writes only the keys a theme sets.
9. The screen is a side panel that does not dim the window, and the window wears the theme
   chosen in the list while it is open (section 8). (See "Changed after the first look": the
   screen is a window of its own.)
10. The toolkit is not changed for text size; the range is what its fixed parts hold.
11. The dot on the tray icon follows the theme's status colours.

**Left to the builder:** how each key maps onto what the toolkit draws; the exact default
rule of each key; the picker's layout; how the list of the machine's fonts is offered, if the
system can give one; the shortcut; how the settings are stored; the order of the work.

**Known to be the hard part:** text size. Many heights in the window are fixed numbers that
assume today's size (22 of them were counted). Each has to follow the size before a size can
be offered. The plan puts this last and in tasks of its own, so that themes, the screen and
import and export do not wait on it.

## Changed after the first look (2026-11-20)

Jerod looked at the real window on 2026-11-20 and reported three things. The plan
`docs/superpowers/plans/2026-11-20-appearance-window.md` and one fix before it changed the
design as follows. Where this section and the sections above differ, this section holds.

**The colour picker.** Jerod's words: "The color picker seems to be applying something else to
it." Full white picked on "Lines and edges" came out as `#ffffff0d`, a dark grey: the pick kept
the transparency of the colour the row showed, and the built-in "Lines and edges" is white at
5 percent. Now every colour picked is solid, whatever the theme held for that key: a theme
the first picker left with `#ffffff0d` gives `#ffffff` for full white too. The app cannot tell
a transparency the user typed from one an old version or a stranger's file wrote. To make a
colour see-through, its eight digits are typed in its row; picking afterwards makes it solid
again.

**The screen is a window of its own.** Jerod's words: "The whole theme side panel covers the
right side panel that shows the context, it should be a new window that pops up that can be
moved around so you could put it to the side of the main window to see the changes." Now
"Appearance" and Ctrl+comma open the Appearance window, or bring it to the front when it is
open. It can be moved and resized, and it opens at 440 by 720 points. The main window stays
whole, its right panel visible, and wears the theme chosen in the list, changing with every
change. The Appearance window itself is always drawn in the built-in colours of the system's
side, the bundled fonts and size 13, whatever is chosen, so an unreadable theme or font can
never make it unreadable. Only the swatches, the colour values, the colour the picker shows
and whether a row says "Hard to read" come from the chosen theme. It has no title line and no
close button of its own: the window's title bar has them. Escape, Ctrl+comma and the title bar
close it; closing the main window closes it too. Ctrl+Shift+0 and Ctrl+Q work in it as in
the main window. Its place on the desktop is not remembered between runs.

**Fonts from a list.** Jerod's words: "Clicking a font box should give a drop down of system
fonts to choose from." Now "Text font" and "Code font" are each a list: "Default" first, then
the fonts the computer has, with a search field on top that narrows the list as one types.
Both lists hold all fonts. The fonts are read once a run, on another thread, when the
Appearance window first opens. A font whose name the settings could not keep as it is, or that
starts with a dot, is left out. A font named in the settings that the computer lacks is still
shown as chosen. The typed font fields and the line that said a missing font is replaced by the
default are gone.
