# Nothing is reported that nobody edited

**Why.** Every extra annotation costs the reader attention and makes the
real edit harder to find. Most extras are side effects: things that moved
down because something above them grew, or a value that follows another.

**Holds when** every annotation and every marked word in the picture
belongs to an edit that was made. An annotation counts as belonging when it
gives the edit's values or points at the place that was edited. A second
value listed in the right annotation (a line height beside the font size
that was edited) counts as an extra.

The line under the picture that says how many things "only moved to make
room" is not a report of a change, so it does not count against this.

**Examples.** Every single edit in `pieces/`. The ones that push other
things around are the real test: a bigger gap, a removed row, text that
wraps onto a new line, a table whose columns resize.

**Does not cover.** The real pairs in `corpus/`, which have no list of what
was edited.
