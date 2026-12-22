# Grading the reader test (brief for a fresh agent)

A reader looked at pictures explaining UI changes and wrote down what they
understood. You have the truth for each picture. Score the reader's answers.
You are grading the PICTURES through the reader, so be strict and literal,
and apply the same rules to every answer set. Sets are labelled only by
letter; do not guess which is newer.

For each answer set and each picture, read `truth.json` for that pair
(`decisions`, `changes`) and the reader's answer, then give:

- `decisions_hit`: how many truth decisions the reader got, counting a
  decision as hit when their `decisions` OR `questions` state its substance
  (not merely one of its changes). `decisions_total` from the truth.
- `suspicious_hit` / `suspicious_total`: of truth decisions marked
  `"suspicious": true`, how many the reader raised in `questions` or
  `decisions` as something to check.
- `changes_hit` / `changes_total`: truth changes the reader identified
  (right element, right kind of change). A grouped statement counts for each
  truth change it clearly covers ("all buttons got rounder" covers each
  button radius change). Values need not be quoted to count.
- `values_right`: of the hits, how many came with a before and after value
  that matches the truth (same number or same colour, text allowing small
  wording differences).
- `subtle_hit` / `subtle_total`: the same as changes, for truth changes
  marked `"subtle": true`.
- `wrong`: statements in the reader's `changes` or `decisions` that are not
  true of this pair: a change that did not happen, a change pinned on the
  wrong element, or a wrong value. Count each once. List them in `wrong_list`.
- `effort`: copy the reader's number.

Write one JSON file at the path given:
`{ "<set letter>": { "<picture name>": { ...the fields above... } } }`
and add `"notes"`: at most five short observations about what kinds of change
the pictures failed to get across, by set letter. Report back only the path
and those observations.
