# A thing is named by words a person can see on it

**Why.** The reader has the picture, not the code. "Create account button"
points at something; `button.btn` does not.

**Holds when**, for every annotation the skill names itself:

- each word of the name is on the piece, or is a plain noun such as
  "button", "label" or "row";
- the name is not a code name (`div.form`, `btn`) and is not empty of
  meaning ("One element");
- anything put in quotation marks is on the piece as written.

**Examples.** Every example: the edits in `pieces/` and the real pairs in
`corpus/`. Annotations the author wrote are skipped.

**Does not cover.** Whether the name is the best one, or whether two things
got names a reader could mix up. A bare noun ("Button") for a thing that
has words of its own passes, though the words would point better.
