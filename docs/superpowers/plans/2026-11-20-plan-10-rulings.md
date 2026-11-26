# Rulings of the plan 10 run (themes)

Plan: `docs/superpowers/plans/2026-11-20-themes.md`. Jerod approved it on 2026-11-20 ("Yes, build it"), to be built by subagents, each on Opus 5.5 at high effort or better, on its own branch, without pushing. While it ran, the controller decided what the plan left open, so that the run did not wait. Each ruling says what it costs if it was wrong. Nothing here was seen by Jerod before it was built. Several replace something the plan itself said; each says so. The ones that change what you will see or meet most: 5, 9, 12, 13, 14, 16, 19, 20, 21, 25 and 31.

The branch is `plan-10-themes`, cut from `main` at `b92e381`. At `9ffae27`, its last commit of code, `cargo test --workspace` gives 1876 passed, 0 failed, 2 ignored, and `cargo fmt --all --check` and `cargo clippy --workspace --all-targets` are clean. No agent ran the real program or the real window, and none touched Claude Code's folder or the real settings folder: those are Jerod's.

Every one of the thirteen tasks had its own review, and so had one task added along the way (ruling 25). Five of the fourteen had a fix round after their review (the colour picker had two), and five were sent back once before their review, on a concern of their own report. The whole-branch review, on the most capable model, found nothing critical, one Important thing and eleven small ones. One fix wave followed; its re-review found every item addressed and nothing new that is critical or important. What it found is rulings 37 to 39: three small things, put to Jerod, who said "Yes, fix them"; they were fixed and reviewed the same day.

## Before the first task

1. **`mr-core` takes `serde_json` as a normal dependency.** It was a test-only one, and the plan said the crate gains no dependency; a theme cannot keep fields it does not know without it. No package is added. If wrong: one line.
2. **One rule says what a theme's file name may be** (`is_file_stem`: 1 to 40 of `a` to `z`, `0` to `9`, `-`, and neither `dark` nor `light`), used for the settings and for the folder. If wrong: a file named `dark.json` put in the folder by hand is not read. This rule may be loosened later, never tightened.
3. **The demo's two scenes both hold the theme Harbour**, not in use; the plan's tests click it in a scene where the plan had not put it. If wrong: a scene's contents.
4. **Small gaps closed so the tasks fit together:** the screen's state exists from Task 5 with one field; the tray is told the built-in dots until Task 5; a test hook of Task 4 goes in Task 5 and its tests stay; Task 11 also changes the one line that passes the size on; the type is scaled by multiplying first, and is returned unchanged at 13. If wrong: nothing seen.

## The theme file

5. **A theme file may start with a byte order mark.** Some Windows editors add one, and themes are shared. If wrong: nothing.
6. **The order of a file's entries is not kept on writing**: the keys the app knows in its own order, then the others by name. The plan promises that entries are kept, not their order. If wrong: a hand-written file is reordered the first time the app saves it.
7. **A field the app knows but cannot read is written back as it was** (`format`, `name`, `author`, `base`, and `colors` until a colour is set), and a whole number in any spelling is the format (`2.0` is 2). This replaces the plan's Task 1, which wrote such a field anew; a later version's value then survives an older version's edit, as an unreadable colour does. If wrong: files keep odd values the app ignores. Its two side effects are rulings 37 and 38.
8. **A name cut at 60 characters ends on no space**, so it reads back the same. If wrong: nothing.

## The folder and the files

9. **A new theme whose file cannot be written is kept for the run.** A clone or an import with the themes folder unwritable is in the list, chosen, and a line says "The theme could not be saved: …". The plan's fifth review focus asks for this; the first build dropped the theme. Only when a file of the new theme's name is there after all does the action fail, and nothing is overwritten: a new theme's file is always made as a new file. If wrong: a theme you think is saved is lost at quit if the disk stays broken; the line says so.
10. **A failed write is tried again at the theme's next change and when the screen shuts or the app quits**, not on every tick. The line stays for as long as any failed write still waits. If wrong: nothing.
11. **Opening the screen reads the folder again without losing work**: a theme that still waits to be written, or has no file yet, is kept as it is in memory. If wrong: a file removed by hand while its theme waits comes back.
12. **Export is offered for every theme**, the built-in ones too (`dark.json`, `light.json`); the plan's button list named it for your own themes only, but gave the built-in ones' file names. **Export refuses a place inside Claude Code's folder** ("A theme cannot be saved inside Claude Code's folder."), so the app's rule of never writing there has no exception here. If wrong: one button more; a refused export nobody wanted.

## The way back

13. **`--default-theme` works while a copy is already running.** The second launch tells the running copy, which wears the built-in themes for the rest of its run; settings and files are untouched. The plan was silent, and the option is most wanted exactly when an unreadable window is up. It reaches an open Appearance screen too. "Use this theme", or a choice in "When light" or "When dark", ends that state for the run. If wrong: your theme is back only after a restart or a choice on the screen.
14. **With the screen open, Ctrl+Shift+0 acts on the theme chosen there**: the list's choice becomes the built-in theme of its base, and that side's setting is cleared only when it names the chosen theme. With the screen shut it acts on the side shown, as the plan says. The plan's rule would have cleared a good theme of the other side. If wrong: a rule in two halves.
15. **The way back does not touch the fonts or the size.** The approved design's way back names themes only. The whole-branch reviewer would have `--default-theme` also wear the bundled fonts and size 13 for that run. Left for Jerod: question 1 in the notes. If wrong: someone who types a font that cannot be read must clear its field blind or edit the settings file.

## The Appearance screen

16. **The Text part sits under the themes list, above the colours.** The plan's Task 10 put it under the colours; the approved design says "under the themes", and fonts hold for every theme. The line about a missing font sits directly under the two font fields, the size under it. If wrong: one block to move.
17. **Nothing on the screen springs or fades.** The toolkit animates every change unless told not to; every change on the screen is now at once. If wrong: a look.
18. **A theme's row is keyed `mr-theme-row-{stem}`**, not the plan's `mr-theme-{stem}`: a theme named "Clone" would have shared the Clone button's key. If wrong: nothing seen.
19. **Escape ends the innermost thing first**: a hex being typed, a font being typed, the picker, a name being typed, the delete question, an open folder menu, then the screen. A change of the list's choice ends everything tied to the old one. Leaving the main screen shuts the Appearance screen. If wrong: one Escape more or less.
20. **Lists of the rest of the window draw over the screen, not under it**; a change of mode that keeps the shown side keeps the list's choice. If wrong: nothing.
21. **The screen's words for one and for many**: "1 value in this theme's file could not be read and takes its default.", "1 more file in the themes folder was not read." The plan wrote "{n} values" to the letter, which read wrong for one. If wrong: wording.

## Colours

22. **While a colour is typed, only a complete colour changes the theme** (`#rrggbb`, `#rrggbbaa`). The plan's sentence and its own test disagreed; typing `#123456` painted two wrong colours on the way. When the typing ends, the text as it stands decides: a short colour is taken then; a text that is no colour puts back what was there. If wrong: a short colour shows only after Return.
23. **Escape and Ctrl+Shift+0 put the whole theme back as it was when the typing began, and leave its file alone.** A theme is not written while its colour is being typed. Before, a value the app could not read was deleted by an Escape. If wrong: a typed colour is saved only once the field is left.
24. **"Hard to read" lays a see-through ground over the tile's colour before it measures** (the built-in bubble is see-through and would be marked otherwise). **"Reset" sits before the swatch**, so swatches and colours stay in one column. Both differ from the plan's letter. If wrong: a look.

## The picker and the looks

25. **A look that nothing wears is freed.** This replaces the plan's decision 12 ("every look the window has worn stays in memory until the app quits"). A drag in the picker makes about 60 looks a second, and the app runs in the background for days. It was built as a task of its own, with tests that count the looks left after a drag. If wrong: a refactor of about 30 places that Jerod did not ask for.
26. **The picker shuts when the screen is scrolled, and only then.** A line appearing above the rows does not shut it; the first build shut it under the pointer when a save failed. With no room under its swatch it opens above it, with room on neither side beside it, and it is never cut. Opening it puts the keyboard in its field. If wrong: the picker shuts on a stray turn of the wheel.
27. **The picker is built from the toolkit's popover pieces**, not its `Popover`, whose entrance is a spring; it keeps the toolkit's shadow, as the screen's lists do. If wrong: a look; question 6 in the notes.

## Fonts and size

28. **At 13, the third and fourth Markdown heading stay smaller than the body, as today** (13 points against 14). "Nothing changes at 13" wins over the plan's "a heading is never smaller than the body", which holds at the other sizes. If wrong: the rule in the plan does not hold at the default size, where it never held.
29. **The Appearance screen follows the text size too**, and so does the Markdown diagram font. If wrong: nothing.
30. **A size in memory is held as the settings file holds it** (a whole number from 12 to 16), so nothing odd in memory makes a look of its own. If wrong: nothing.
31. **The plan's test line `lines_for(..) >= 1`** could never fail and built a tile that cannot exist. It was replaced by a real check of a 280-point tile with a choice box at each size; the conversation keeps 62.5, 56.5, 50.5, 44.5 and 40 points at 12 to 16. If wrong: nothing.

## The docs, and the tray

32. **`menu.background` stays on the toolkit's shared colour** and the page says all it paints: menus, lists and dialogs, but also the frame round the message box, the Appearance screen, the header row of tables and the boxes of diagrams in replies. The plan's table fixed the mapping. Whether the app's own uses should follow the window instead is question 7 in the notes. If wrong: a maker of themes is surprised until Jerod decides.
33. **The tray's dot is remade when only its colours changed**, after the same hold as a change of marker. If wrong: one icon write more for each change of theme.

## Left on purpose

34. **The points the reviews marked "can wait"** are left, the larger ones named in the notes under "Known and left": the tray dot's colours while a theme is previewed and while the window is hidden in System mode; a 201st theme; a file put by hand under the name of a theme that has no file yet; the folder's listing not being capped before its 200 are read; `appearance/mod.rs` and the screen's file having grown large.
35. **Tests the reviews asked for and did not get**: a font being typed and then a way back; the latest of several failed writes; the every-key test reading only the first place a key lands; the themed keyboard focus ring.
36. **Seven things are Jerod's to answer**, under "Decided and left for your word" in the notes.

## Found by the last re-review, and fixed at Jerod's word

The run allows one fix wave, so these three were first left and put to Jerod. On 2026-11-20 Jerod said "Yes, fix them". Each is fixed (`27b3c7d` to `9ffae27`) and the fix was reviewed: all three addressed, nothing new that is critical or important. Each line says what was found and what is so now.

37. **A theme whose `base` cannot be read can change sides once.** A side effect of ruling 7. With `"base": "Dark"` (a capital letter) or a base a later version knows, the app guesses from the window colour at each reading. After you change or reset that theme's window colour, the next opening of the screen may guess the other base, and a theme in use moves from "When dark" to "When light". Nothing is lost. Fixed: a theme keeps the base it was read with; when the app changes or resets the window colour of such a theme, it writes that base into the file. Any other change leaves the unreadable value as it was. One thing known: setting the window to the very colour it has also counts as a change, so the unreadable value is replaced then too; the theme never changes sides.
38. **An imported file whose `name` cannot be read shows its source file's name in the run of the import, and its file name in the folder afterwards** ("My Cool Theme", then "my-cool-theme"). A side effect of ruling 7. Fixed: an import writes the name it shows into the theme's file, and a theme with nothing plain in its name or its source file's name is named as its file in the folder (`theme`), never empty.
39. **The page says a kept `format` is written "exactly as it was"**; `2.00` is written `2.0`. The value is the same. Fixed: the page and the schema say a kept number keeps its value, not always its spelling, and a test holds it.

## After Jerod's first look: the Appearance window and the font list

After looking at the real window on 2026-11-20, Jerod reported three things: a colour picked came out see-through, the Appearance screen covered the right panel and should be "a new window that pops up that can be moved around", and a font box should offer "a drop down of system fonts". They said "Yes, build them" to the fixes put to them. The picker fix is `a7c7df3`; the window and the fonts were built from `docs/superpowers/plans/2026-11-20-appearance-window.md` in five tasks, each reviewed, then a whole review on the most capable model, one fix wave and its re-review. At `424f03f` `cargo test --workspace` gives 1922 passed, 0 failed, 2 ignored, with format and lints clean. No agent opened a real window.

W1. **The window is Rune's settings-style window** (`App::window`): closing it hides it, and it never keeps the app running alone. A window opened the other way is destroyed on close and is not drawn in headless runs. If wrong: nothing seen.
W2. **The window was built before the font list**, so the list was built once, in its final place. Jerod was told.
W3. **The font list is the kit's searchable list**: a click on a box opens a list with a search field at its top; you do not type in the box itself. If wrong: the app's own field and list are to be built. Question for Jerod in the notes.
W4. **A task's review read its diff while the next task was built.** If wrong: a fix lands a task later.
W5. **The window's state is named `AppearanceWindow`**, not the plan's `Panel`, which already meant the right panel. If wrong: a rename.
W6. **Opening asks the desktop once to show and activate the window**, not a second time for focus; on Wayland a second request only marks the window urgent. If wrong: on some desktop a second Ctrl+comma may not raise it.
W7. **Ctrl+Q in the Appearance window brings the main window forward when it has a question to ask.** If wrong: nothing.
W8. **One task's fix round was done by the next task's implementer**, who was working in the same files. If wrong: nothing seen.
W9. **The font list's scroll bar fades at rest**, as the system has it set; the kit offers no switch. It is the one thing in the window that fades. If wrong: a look.
W10. **Reopening the window starts on the theme in use**, not on the theme last chosen in its list, and the scroll place is not kept. This replaces the plan's decision 1. The main window goes back to the themes in use when the window closes; keeping the old choice would put it back into a preview nobody asked for. If wrong: the list's choice is not remembered across a close.
W11. **While the fonts are being read, the list's search field says "Reading the fonts…"**, so a plain click shows it. If wrong: wording.
W12. **Every colour picked in the picker is solid**, whatever the theme held. This replaces the rule of `a7c7df3` and what Jerod was told after their look ("the picker only keeps transparency you set yourself"): the app cannot tell a transparency you typed from one the old picker or a stranger's file wrote, and Jerod's own clone already held the see-through value on the row they reported. Transparency is set by typing eight digits. If wrong: someone who typed a see-through colour and then picks must type the last two digits again.
W13. **The app counts as active while either of its windows has the keyboard**, so tuning colours beside the main window brings no notifications. If wrong: nothing.
W14. **Small points from the reviews:** the main window's own tidying no longer shuts the Appearance window's question or lists; a shut font list is given only "Default" and the font in use, so a few thousand fonts cost nothing while the list is shut; a list opening ends other typing once, not on every layout; a chosen font's name is quoted in the family list, so a font named like a generic family ("FangSong") is that font. If wrong: nothing seen.

## Found by the last re-review and left for Jerod

W15. **On Wayland, a reopened Appearance window does not report that it has the keyboard.** Rune destroys a hidden window on Wayland and keeps its belief that the window had the keyboard, and it reports a change only. So from the second opening in a run, while you work in the Appearance window, the app counts you as away: a session that finishes or needs you notifies you, and a finished turn in the focused tile leaves it ready. Clicking out of the Appearance window and back ends it. X11 is not affected. Jerod's desktop runs Wayland. The fix in the app: when the window opens again, count it as having the keyboard, which is what Rune believes, so Rune reports the next real change. Its cost: if the desktop does not give the reopened window the keyboard, the app counts it as focused until you click into it and out once, so a notification while you are away could be held back. Put to Jerod.

W16. **Fixed on Jerod's word ("Yes, fix it", 2026-11-23): the Appearance window shown again after being shut counts as having the keyboard.** When the main window's "Appearance" or Ctrl+comma shows the window after it was shut, the app counts it as having the keyboard. On Wayland that is what Rune believes when the window was shut with the keyboard, so the next real change is reported. A focus change that does come changes nothing. A press while the window is already open changes nothing either: on Wayland Rune can then only mark the window urgent, so it may never get the keyboard (found by the fix's review). The cost stays as W15 says: if the desktop does not give the window the keyboard, the app counts it focused until you click into it and out once. Tests: `the_appearance_window_opened_again_holds_the_keyboard_without_a_focus_change`, `the_appearance_window_brought_forward_while_open_is_left_as_its_focus_says`, `the_appearance_window_opened_and_never_focused_counts_as_holding_the_keyboard`.
