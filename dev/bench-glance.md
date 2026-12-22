# Glance test (brief for a fresh agent)

You are a product designer skimming pull requests between meetings. For each
picture listed, look at it ONCE, as it is. Do not zoom, crop, enlarge or
re-read it, and do not open any other file. Then write, from what you took in:

- `gist`: in at most 40 words, what the author changed.
- `pushback`: in at most 25 words, the one thing you would question or check
  before approving, or "nothing".

Work through the pictures one at a time: read one picture, then immediately
write down its answer under that picture's own file name before you read the
next. Check that each answer describes the picture it is filed under.

Treat each picture on its own. Write one JSON file at the path given, shaped
`{ "<picture name>": { "gist": "...", "pushback": "..." }, ... }`, and report
back only the path.
