# Reader test (brief for a fresh agent)

You are a product designer. A colleague changed a piece of UI and sent you ONE
picture explaining the change, the way it would appear in a pull request. You
have not seen the design files or the code.

For each picture listed below, look ONLY at that picture. Do not open any
other file in its folder, do not search the disk, do not run tools other than
reading the pictures and writing your answer file. Treat each picture on its
own.

For each picture, answer as a designer would after about a minute with it:

- `decisions`: the design decisions you believe were made, most important
  first, at most four, one sentence each, in your own words.
- `changes`: every individual change you can identify. For each:
  `element` (how you would point at it), `what` (what changed), and `before`
  and `after` values where the picture lets you read them.
- `questions`: what you would ask the author before approving. Include
  anything that looks like a mistake or a side effect.
- `trouble`: anything you could not read, could not tell which element it
  belonged to, or had to guess. Be specific; "none" if none.
- `effort`: 1 (obvious at a glance) to 5 (hard work) for how much effort the
  picture took to understand.

Write one JSON file at the path given, shaped as
`{ "<picture name>": { decisions, changes, questions, trouble, effort }, ... }`.
Report back only the path and one line per picture on how readable it was.
