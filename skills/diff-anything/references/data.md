# The changes as data: every field

Read this when you need more from the JSON than the change list in
`SKILL.md` gives: what is reported, what a field means, how consequences are set apart, how values
are written.

`--json` prints this (shortened):

```json
{
  "total": 6,
  "consequences": 1,
  "changes": [
    { "n": 1, "kind": "layout", "label": "Spacing changed",
      "details": [{ "property": "Padding", "side": "top and bottom", "before": "10px", "after": "12px",
                    "allSides": { "before": "10px 12px", "after": "12px" } }],
      "before": { "name": "div.row", "text": "…" }, "after": { "name": "div.row", "text": "…" } },
    { "n": 5, "kind": "content", "label": "Text changed",
      "details": [{ "property": "Text", "before": "“…Dev · Due soon”", "after": "“…Dev · Due 26 January”" }],
      "after": { "name": "p.meta", "text": "Owner: Dev · Due 26 January", "ownText": true },
      "words": { "removed": ["soon"], "added": ["26 January"], "kept": 0.8 } },
    { "n": 6, "kind": "layout", "label": "Moved", "details": [], "move": { "text": "Moved from Notifications to Privacy" } },
    { "n": 7, "kind": "layout", "label": "Moved", "details": [], "consequence": true }
  ],
  "notes": [
    { "kind": "changed", "title": "Row", "count": 3, "rows": [{ "property": "Padding", "side": "top and bottom", "before": "10px", "after": "12px" }], "changes": [1, 2, 3] },
    { "kind": "changed", "title": "Colour", "count": 14, "on": "Link ×5, Tag ×4, Button", "everywhere": true,
      "rows": [{ "property": "", "before": "#4f46e5", "after": "#0f8b8d", "color": true }], "changes": [8, 9, 10] }
  ],
  "matched": 13,
  "elements": { "before": 13, "after": 14 }
}
```

What it reports:

- **Text:** which words were removed and added inside an element.
- **Appearance:** colour, background, border, radius, shadow, opacity, type
  size, weight and family, with exact before and after values.
- **Layout:** padding, margin, gap, grid columns, size and position.
- **Drawing:** border style, gradients, filters, clips, rotation and nudges,
  and what a style sheet adds with `::before` and `::after`.
- **Added and removed** elements.
- **State:** disabled, checked, selected, expanded, link target, field value,
  placeholder.
- **Global:** when most of the page changed style at once, it says so once
  instead of listing every element.

How to read it:

- **One entry per changed element, not per change.** An element whose text,
  colour and radius all changed is one entry. `kind` and `label` name only its
  main change; everything that changed on it is in `details`. `total` counts
  elements. Count `details` if you need the number of changes.
- `kind` is `content`, `appearance`, `layout`, `state`, `added` or `removed`.
- `n` is the handle for a change and what a notes file refers to. Changes
  are numbered in document order, a removed element where it used to be,
  and consequences last.
- `before` and `after` identify the element. `name` is tag plus id or first
  class. `text` is its own text, or its contents if it has none. Elements
  with no words of their own (a toggle, an icon) carry `within`, the text of
  what they sit in, so you can tell look-alikes apart.
- **What only happened because of another change is set apart.**
  - `consequence: true`: the element moved or changed size and nothing of
    its own explains it. Something else pushed it. It is not marked and has
    no note; the picture's footer counts these. `consequences` is how many.
  - `partOf: n`: text whose only change is its colour, on a surface (change
    `n`) that flipped between light and dark. It is noted on that surface.
  - A detail with `follows` was not edited: a line height that scaled with
    its font size, an auto margin, a box size nobody wrote down.
- `move.text` says where an element went: "Moved up, now first", "Moved from
  Notifications to Privacy". Order is read by eye, so a reorder done in CSS
  counts.
- `replaced: true` is on a copy change that was really one element swapped
  for another of the same kind in the same parent. See Limits.
- `words` is on copy changes: the removed and added runs, and `kept`, the
  share of the old words that survived. `rewritten: true` means so few
  survived that the whole text is marked, not single words.
- A four-sided value that changed on some sides is given as those sides,
  named in `side`, with the full values under `allSides`.
- A before value drops its unit when the after value has the same one
  (`"8"` → `"12px"` means 8px to 12px).
- "Height", "Width" and their min and max are values written in the page's
  own style rules, reported when the box also measurably changed. "Case",
  "Alignment", "Underline", "Italic", "Position", "Direction", "Justify" and
  "Align items" are read from the computed style.
- `notes` is the changes grouped for a reader, ready to place yourself. The
  picture words them a little differently (it names things by the words on
  them and may join two notes), so read values from here, not the picture:
  - one per element, named the way a designer would say it ("Button",
    "Card", or the words on it), with elements that changed identically
    merged (`count`);
  - a value that changed the same way in three or more places is one note
    (`everywhere: true`), with `on` saying where;
  - copy changes are rows with `text: true`;
  - with `--notes`, yours are here too, marked `written`.
- `check`: changes worth a second look, with why: a number, a time or a "not"
  that changed inside the words, and words that fell under the contrast they
  need.
- `page`, `pageFile`, `picture`, `layout` and `scale` say where the page and
  picture were written, how big the page is, whether it came out `side` or
  `stack`, and how much the pair was shrunk to fit. `drawn` is how many
  annotations are on the picture. It is lower than the number of notes when
  wording changes are marked on the words alone, or notes were joined.
- `truncated: true` means a side had more than 2,500 elements and the rest
  were not compared.
- `total: 0` with `matched` above zero means no visible difference.
- `engine` says which browser read the page: `chrome` or `webkit`.

In the page itself the same object is `window.diffAnythingResult`, and the
JSON inside `<script id="diff-anything-result">`.

## Changes from a file

For a version with `changes`, `comparisons` repeats what the file said, and
`notMeasuredHere` lists each such version with its `measuredBy`. `check` is not
worked out for them: nothing here can tell whether they are true.
