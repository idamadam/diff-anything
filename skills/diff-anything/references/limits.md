# Finer limits

`SKILL.md` has the limits that change what you do. Read these before
promising a result on something unusual: a restructured page, long prose, a
rename, a drawing, a Mac with no browser, a page shown inside another tool.

- **A replacement is a guess at intent.** One short piece of text gone and
  one arrived, same kind of element under the same parent, is reported as
  one copy change (`replaced: true`): "Customers" → "Stories". Whether that
  was a rename or two unrelated edits, the tool cannot know. If the new one
  also sits somewhere else, that move is not reported.
- **What counts as a consequence is a judgement.** A move or resize with no
  cause of its own is set apart and not marked. Authored sizes are read from
  the page's style rules, last matching rule wins, which ignores
  specificity. Where a page's style rules cannot be read (a stylesheet from
  another origin), sizes are reported as measured and nothing is set apart
  on size alone.
- **Tuned on app interfaces.** Long documents of prose are less tested. An
  element's own text is read up to 20,000 characters and compared up to 2,000
  words; beyond that, changes are missed without warning.
- **A one-line thing that moved to where a similar thing was removed** is
  read as the old thing reworded, and the moved thing "removed" from where it
  was. Two one-line things that swapped places are read as each reworded. A
  thing with two or more pieces of text in it (a name and a time) is followed
  to its new place in both cases. Say what happened in a note where it is
  not.
- **A part is named by the item it is on** when its own words were reworded
  or are also on its twins: "Multi-currency status", not "At risk". That
  needs the item to be one of several alike, and to have words of its own
  that did not change.
- **In a drawing, a move is a move.** Nothing in an `<svg>` pushes anything
  else, so every part that shifted is reported, unless more than a quarter
  of the drawing's parts slid while keeping their order: then it was laid
  out again, and the slides are set apart. A part that changed its place in
  the order is always reported. Sizes are measured in pixels on the page, not
  read from the drawing's own numbers. A drawing of more than 600 parts is
  one picture, as an icon is.
- **Names are guessed** from the tag, the class names and the words on the
  element. The noun after the words comes from the tag or the class
  (`class="card"` gives "… card"); a class it does not know gives "bar" or
  "section". Hashed or utility class names give "Box" or the element's words,
  and a thing with no words is named by its item ("Q4 bar", "In “Weekly
  digest”"), or failing that "One element" or "5 places in …". Give a note
  a `title` when the guess is poor.
- **A shadow is told by its first layer:** how far down it falls, its blur
  and its strength ("12 / 32, 35%"). A change to its colour or to another
  layer says "Shadow changed".
- **Some changes are seen and not named.** Where the tool can tell that
  something changed and has no value for it, the annotation says only that
  ("Typography changed"), and its entry in `details` has `unnamed: true`.
  Look at the two versions and say what it is in a note.
- **Word marks on a filled button are hard to see.** The underline is drawn
  over the button's own colour.
- **A dense piece gets a fan of close lines.** With about ten or more
  annotations the column is taller than the piece. The lines do not cross,
  but they run close together and are slow to follow. Group with a notes
  file, compare a smaller part, or split it into two or three pictures.
- **A line can pass through a part that has nothing painted on it.** The way
  in is judged by what is drawn: words, fills, borders, images and other
  annotated places. An empty row or gap between the thing and the edge does
  not stop the line.
- **The two browsers can differ slightly.** A value can differ by a rounding
  step (`25.2px` against `25.200001px`), and one can report a "Moved" change
  the other does not, numbered last. `engine` in the data says which one read
  the page.
- **The macOS fallback needs a logged-in desktop session** and uses a part of
  macOS that Apple has marked as deprecated. If it stops working, the script
  says so, and your own browser tool still works (`references/by-hand.md`).
- **Inside a Claude artifact, a Confluence page or anywhere that sandboxes
  frames** the page is untested. Try it before relying on it there.
