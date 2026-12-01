# Slate as a built-in theme: rulings

These are the decisions made on Jerod's behalf while building
[the plan](2026-11-30-slate-built-in.md) from [the design](../specs/2026-11-30-slate-built-in-design.md).
Each one says what was decided, why, and what it costs if it is wrong.

1. **The delete test.** The plan left the test that deletes a dark theme with an empty body. It
   is written through the real delete flow, and it checks that the screen then shows Slate. Why:
   Review Focus 5 states that outcome. Cost if wrong: a little rework.
2. **Updating older tests.** The plan capped the number of older tests that could be changed by
   hand at about 25, and the real number was about 34. The cap was lifted. Why: every changed
   test had assumed plain Dark was the default, and no assertion was weakened. Cost if wrong:
   test churn, all of it visible in the diff.
3. **Tray dot colours.** Tests that mean "the icon's own green and orange" now check plain
   Dark's look or Light's. The tray dot starting in Slate's green and orange is correct, because
   it follows the theme being worn, as it already did for user themes. Cost if wrong: none to
   behaviour.
4. **The font list at the smallest window size.** The extra built-in row pushes the code-font
   box below the fold in a 380 by 420 window. The test keeps that size and scrolls the box into
   view, as a person would. Cost if wrong: a test helper.
5. **The picker scroll test.** It uses a window 40 points taller, so the accent swatch is
   inside it, and every assertion is kept. Cost if wrong: none.
6. **The final review's model.** It ran on Opus 5.5 at high effort, because Fable 5.2 needed
   usage credits. Opus 5.5 at high effort is the lowest model allowed. Cost if wrong: a less
   capable final reader.
7. **The typed text in Slate.** `input.foreground` was dropped from Slate's file. It was the
   same colour as Text, which it follows anyway. Slate looks exactly the same. The difference:
   in a "Slate copy", the typed text now follows a changed Text colour instead of staying put.
   Cost if wrong: one key to put back.
8. **Small findings left as they are.** The reviewers raised some small points, and these stay
   as they are, following the final reviewer's sorting:
   - There is no test that `RESERVED_STEMS` matches the built-in ids.
   - There is no test of Light's resolved colours.
   - Two message bubble tests compare with the worn look's own field.
   - Some comments say "the built-in theme" where "default" would be more precise.
   - Some coverage is missing:
     - two rows named "Slate" shown together;
     - Slate's looks at other sizes surviving many looks being made;
     - the screen showing Slate's values.
   - Two small helpers repeat a line.
   - The wording "holds only what differs" in themes.md is loose.
   - The plain-dark scene's light snapshot repeats the conversation one.

   Why: each is still true or covered elsewhere. Cost if wrong: small polish later.
