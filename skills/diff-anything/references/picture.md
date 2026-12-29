# The picture: how it is laid out and what the marks mean

Read this when the layout chosen surprises you, or when someone asks what a
mark on the picture means.

**How the picture is laid out.** Before and after always sit next to each
other, so the eye compares straight across: a change in size, spacing or
order shows as the two sides no longer lining up. The annotations are always
at reading size. The only thing that varies is where they go.

- A piece up to about 680 wide: annotations in a column to the right of the
  after, each level with its place where there is room. Past about 430 wide
  the two sides are shown smaller than life, down to half size.
- A piece up to about 1,000 wide with eight annotations or fewer, where every
  line can run straight out to the right, such as a page of settings:
  annotations beside it too, in a picture up to 1,240 wide.
- A whole page, or any other wide piece, drawn by `annotate.sh`, with up to 12 notes:
  annotations beside it too, in a picture up to 1,800 wide. Each line runs
  level from its note to the thing, or takes one soft 45 degree turn where two
  things are too close together. What was removed is annotated above or below the before.
- Any other wide piece, such as a calendar or a floor plan: the pair as large as fits, with annotations in a row above
  and a row below each side, up to three in a row. A change inside something
  that is already annotated joins that annotation. Any that still do not fit
  are listed under the picture in the same format, without a line.
- Something removed is annotated on the before side, where it was. Nothing
  else is annotated there, so an annotation on the before side always means
  "this is gone".
- Each annotation has a thin line to a dot. The line goes in to the thing
  itself when it can run there straight from the edge of the picture over
  nothing but the ground the thing sits on. When something beside it is in the
  way, the line leaves from a dot just under or over the thing and runs past.
  Where that is not clear either, it stops at a dot just outside the
  picture, level with the thing (or straight above or below it, on a wide
  piece). All the lines on one side slope the same way, so none cross.
  Where the annotations are much taller than the piece the lines are steep,
  and each turns a little further out than the last so they stay apart.
- An annotation beside the picture that is only about shape or spacing
  (padding, gap, margin, corners, the size of something small) has a small
  close-up next to it: before on the left, after on the right, enlarged by
  the same amount and lined up on the same edge. There is none on a wider piece,
  on an annotation you wrote, or where there are more than twelve
  annotations, unless a note asks for it with `closeUp`. One that is asked
  for can be of any change. Something long, like a button, is shown before
  above after. Changed words are struck and underlined in it as in the
  picture. On a wide piece it goes under the words.
- Colours are shown as swatches with their codes, or as swatches alone where there
  is no room: beside a close-up, after a long name, or in a narrow annotation
  above or below the picture. The exact values are always in the data. A fill and a border that
  changed from the same colour to the same colour are said once.
- What the change broke has an annotation of its own, or a line in the one
  about that thing: “Now wraps to 2 lines”, “Dropped to a line of its own”,
  “Its words are cut short now”, “Now 4 taller than the box beside it”, “Hard to read: contrast 5.2 → 2.4”,
  “Now sticks out of its box, 66 past the right edge”,
  “No longer visible: same colour as what is behind”. The data
  lists the same under `broke`. The caption's count leaves these out.
- A note of yours that covers both something removed and something added
  or changed is shown once, beside the after. A note goes on the before side
  only when everything it is about is gone.
- Wording that only changed has no annotation. The struck and underlined
  words are the annotation. The same goes for a sentence that was added or
  removed whole.
- The caption over the after counts the annotations plus the changes marked
  only on the words ("After · 6 changes"). A note of yours counts once
  however many changes it covers, and wording it already speaks about is
  not counted again. The number can still differ from the data's `total`,
  so do not state a count of your own in the headline.

## What the marks mean

| Mark | Meaning |
| --- | --- |
| Red struck words, on the before side | Words removed. A whole passage struck means it was rewritten, or the thing it is on was removed |
| Teal underlined words, on the after side | Words added. Every word underlined means it was rewritten, or the thing it is on is new |
| Bold name with grey lines under it, beside the picture | What changed on that thing: one line per property, old → new, or "Added", "Removed", "Moved…" |
| Dot beside a thing, inside the picture, and a thin line to an annotation | That thing is what the annotation is about |
| Dot just outside the picture and a thin line to an annotation | Where that thing is: level with the dot (or straight below or above it, on a wide piece). The line could not reach it without crossing something. On a picture with your notes a line goes on to the thing, between the words, unless several words are in the way |
| "All 3 labels", "Both hints", "5 places in …" | Several things changed the same way. The line goes to one of them |
| A name, a colon and values inside another annotation | A change to something inside that thing, joined to it for room |
| Purple in a close-up | The space that changed. The left half is before, the right half is after |
| Number in a close-up | How many pixels that space is on that side |
| Annotation with a sentence | Written by whoever made the picture |
| "“Waste” chart · Climbs now, was level" | A chart, called by the words over it. Which way its bars or its line run, how many bars are taller, and the numbers on it where they are written by the bars |
| "The blue line · Runs a different way" | A line or a shape in a drawing, called by its colour |
| "24 shapes", "2 squares" and two colours | How many parts of a picture, or squares of a grid, changed from the one colour to the other |
| "From row 1, column 2 to row 3, column 3" | Something moved on a board, counted from the top left |
| "Illustration · Redrawn" | The parts of a drawing with no words on it changed. Their values are in the data, not the picture |
| "Not shown N elements that only moved to make room" under the picture | Elements that only moved or resized because of another change |
| Green bands inside an element (`--bands`) | Its padding; darker where padding grew, dashed line at the old edge |
| Purple striped bands between children (`--bands`) | The gap; solid strip where it grew |
