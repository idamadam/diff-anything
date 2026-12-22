# Only removed things are annotated on the before side

**Why.** The side an annotation sits on has to mean something. The reader
looks at the after to see what the design is now, and at the before only
for what is gone.

**Holds when** every annotation whose line goes to the before side is about
something that was removed.

**Examples.** Every edit in `pieces/`, where it is known what was removed,
and the real pairs in `corpus/`, where the annotation has to say "Removed".
Annotations the author wrote are skipped in the real pairs.

**Does not cover.** Marks on the words of the before side, which are how
reworded text is shown.
