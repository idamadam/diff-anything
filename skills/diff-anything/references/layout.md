# A page you lay out yourself

Read this when one picture of the old beside the new is not enough: designs side by side, a change that reached
many places, a phone message, a report.

**The layout is yours. The marks, the lines and the measurements come from the
skill,** so that every one of them is in the right place and true. Show the thing
itself, not a redrawing of it. Where the tags cannot show something, add your own
drawing to the page beside them, with numbers from the data, and say in your
message which numbers you worked out yourself.

Scripts are in the skill's `scripts/` folder, and `cases/` is beside it.

**Start from a page that is already marked,** then edit it:

```bash
sh scripts/start.sh before.html after.html --width 400 --out page.html --png page.png
```

It takes two files, two folders or two screenshots, and writes both sides with a
callout at each change. For one change that reaches many places, add `--broke` to see
what it did to each.

- **Say what each change means.** Paste its line from `callouts` in the data and give
  it your own words. Then take out what they do not need.
- **Keep the old one beside the new,** and put what is gone on the old one.
- **When one of them is right,** give the wrong one first, so arrows point to the fix.

Draw it again after every edit:

```bash
sh scripts/page.sh page.html --png page.png
```

| Tag | What it is |
| --- | --- |
| `<diff-version>` | The thing at one moment. As many as you like. |
| `<diff-view>` | Shows a version, whole or cropped, with its changed words marked. `marks="together"` shows old and new on one copy. |
| `<diff-callout>` | Your words, joined to a place by a line. `show="Radius"` adds a measured value, `show="all"` every one. |
| `<diff-callouts>` | A column of them. By itself it lists everything measured on a view. |
| `<diff-closeup>` | One thing before and after, enlarged, anywhere on the page. |
| `<diff-value>` | One measured change inside a sentence or a table: 12 → 17. |

When only words changed and it is read on a phone, old and new can go on one copy,
with **what each change means in a callout at its place**:

```html
<diff-version id="was" src="before.html" width="380"></diff-version>
<diff-version id="now" src="after.html" width="380"></diff-version>
<body style="width:560px; font:16px/1.4 system-ui">
<main style="display:flex; gap:44px">
  <diff-view of="now" id="plan" marks="together" width="290"></diff-view>
  <diff-callouts on="plan" show="written" style="flex:1">
    <diff-callout about=".price" name="You pay less">From your first bill in March.</diff-callout>
  </diff-callouts>
</main>
```

- **Something wide,** a plan or a full screen: the callouts go over and under it.
- **Several screens:** the same for each, the old one beside the new, and the
  callout on the new.
- **Too small to read whole:** `crop=".summary"` to the part that matters. It keeps
  its callouts.

`cases/` has whole pages for other jobs, to look at or start from:

| File | For |
| --- | --- |
| `tell-someone.html` | Showing somebody what changed, as above |
| `directions.html` | Choosing between designs, lined up on the same things |
| `rollout.html` | A change to a shared component: what it broke in every place |
| `written-note.html` | Explaining a change in prose |
| `one-picture.html` | The new version only, large, with every change on it |
| `before-and-after.html` | What `compare.sh` makes, to change it |
| `pictures.html` | Two pictures of anything |

`page.md` has every setting.

## What makes one easy to read

- **Put the note at its place,** with a callout: a line from your words to the
  spot. A heading or a sentence over a picture leaves them to hunt for what it
  means, and a number has to be looked up elsewhere.
- **Say each thing once,** in the place that shows it best. The words are already
  marked, so a callout says what they do not: it costs more, it gets cut off,
  nobody asked for it.
- **Keep it in one piece.** Cut into strips, they lose where things are and what is
  next to what. Crop only when the words come out too small to read. A picture for
  a phone is about 560 wide with type of 16 or more.
- **Line up what is being compared.** Three designs are compared at the same spot
  in each, not one after the other.
- **Group what is one decision,** and leave out what only follows from it.
- **Take the colours and type from the thing itself,** so it feels like theirs.
  `marks="pen"` writes changes on by hand, for something personal or printed.
- **Never type a number the page can measure.** Use `<diff-value>` or `show`, with
  `codes` where they need a colour's hex. One you worked out yourself goes in as
  `<diff-value from="7.1" to="4.6">Contrast</diff-value>`.

## Two pictures

Give `start.sh` the pictures (`--scale 2` for a phone's or a Mac's). It writes what it
found to `changes.json`. It sees dots, not things, so name each change there, join what
is one change, drop the rest, and draw the page again.

For a 3D part, a map or a recording, measure with a script of your own and write
the file from it. `pictures.md` has the format. Do not read numbers off a picture by eye.

## Before you send it

Read `problems`, `crowded` and `notShown` in the data. Fix the first two. Look at the
picture as the person who gets it, at the size they will see it. If what you see first is
not the one thing, make that larger, move it up, or take away what is next to it.
