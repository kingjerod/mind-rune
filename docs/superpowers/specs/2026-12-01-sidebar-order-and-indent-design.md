# Sidebar: group order and indent

Jerod, 2026-12-01, while recording the README window: "the projects move around as I move tasks
to them", and "the project names should be slightly bigger and be on the left, with the sessions
more to the right like a bulleted list would be".

## Order (Jerod chose "Only when I send")

Groups were placed by their newest session (plan 3: "nothing moves when a turn ends, only when
the user sends"), so a move carried a session's time into its new group and moved that group.

Now a group's place comes from the messages that count for it. A moved session's last message
goes on counting for the group it was in until it has a newer one, which then counts for the
group it is in. So a move never moves a group; a message does. Rows inside a group are ordered
as before.

- `Groups::counts_for(entry)`, kept per session id (by key until it has one) with the session's
  `last_active_unix` when moved; moving it back where it counts drops the record.
- Kept between runs in `Saved::counted`, so a restart does not reorder.
- A group emptied by a move keeps its place while a moved session counts for it.
- A new group with only moved-in sessions has no time, so it stays first, as an empty group does.

The other choice offered was a fixed order (new groups on top, nothing ever moves).

## Indent (my sketch; Jerod did not object)

- A group's name is one point larger than a session's title, at the medium weight, and follows
  the text size.
- The arrow is at the sidebar's left edge with the name after it.
- Rows and "Show older" sit 28 points in, so a title starts 12 past its group's name. Their
  coloured, selected and shown fills start there too. The Deleted view's headers have no arrow,
  so its rows sit 12 in.
- The indented line is keyed `mr-indent-…` and holds the row keyed `mr-row-…` as before.

Approaches for the indent: padding inside the row (fills stay full width, rejected: the fills
should show the indent), a left margin on the row (rejected: the full-width row then spilled past
the right edge), and a keyed line holding the row (chosen).
