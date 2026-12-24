# Limits

Read this when something came out wrong, or before promising a result on something
unusual: a restructured page, long prose, a rename, a drawing, a Mac with no
browser, a page shown inside another tool.

## The main ones

- **It sees boxes with words on them.** It matches a box in the before to
  one in the after by its words and where it sits, and names it by its
  words. A thing that is its own box with its name on it can be followed;
  a thing with no words, or whose only words changed, cannot.
- **It reports every difference, meant or not.** Two versions made the same
  way differ only where the thing changed.
- **In a drawing it needs words to go by.** An `<svg>` is read part by part
  when most of its shapes have a label drawn on them or in a `<g>` of their
  own with them. One whose shapes are not labelled that way (a chart whose
  bars and numbers are all loose in the `<svg>`), one with no text, and any
  `<canvas>`, comes back as one "redrawn" with no detail.

- **It compares renderings, so both sides must render.** Local
  stylesheets, fonts and images a page links to are put in for you, so give it
  the page as it is. Scripts it links to are not. Scripts written in it run.
- **Same width on both sides.** A different width is a layout change
  everywhere.
- **Elements are matched by tag, classes, text and position.** A side that
  was restructured comes out as removals and additions, not as changes.
- **One state per side.** Hover, focus, open menus and animation frames are
  whatever the page shows when recorded.
- **Hidden things are not compared:** `display: none`, zero opacity, anything
  under 3 pixels, the contents of `<canvas>` beyond "it changed".
- **2,500 elements per side.** Past that, `truncated` is true in the data.
- **A whole page is shown small.** A small change on it cannot be seen in
  the picture, only read in its annotation. Compare the changed region.
- **`compare.sh` is tested in Chrome on a Mac and on Linux, and in macOS's own
  WebKit.** Pages of your own, and putting in the files a page
  links to, are tested in Chrome on Linux only. Safari itself,
  Firefox, Edge, Brave and Windows are untested. Look at the picture before
  relying on it.

## Finer ones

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
