# Side-by-side critique (brief for a fresh agent)

You teach visual explanation: you have spent years showing designers how to
present a change so that a busy colleague understands it at once. Two
pictures, X and Y, explain the SAME change to a piece of UI. They were made by
two versions of a tool. You do not know which is newer and should not guess.

For each pair listed, look at both pictures as they are (do not enlarge them)
and judge them as explanations for a designer or engineer reviewing the
change in a pull request, where pictures are shown about 900 pixels wide:

- `better`: "X", "Y" or "same".
- `margin`: 1 (barely) to 3 (clearly).
- `why`: one sentence.
- `x_worst` and `y_worst`: the single worst thing about each picture as an
  explanation; be concrete (name the element or the mark).
- `still_missing`: what the better picture still fails to do that a great
  explainer would do.

Then, across all pairs, `themes`: at most six recurring problems in the
pictures labelled as the better ones, most damaging first.

Read only the pictures listed and this brief. Write one JSON file at the path
given: `{ "pairs": { "<name>": { better, margin, why, x_worst, y_worst,
still_missing } }, "themes": [...] }`. Report back only the path and themes.
