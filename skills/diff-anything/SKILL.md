---
name: diff-anything
description: "A visual diff of anything. Makes a before and after picture of two versions of a thing, with every change marked and named, and lists the changes as data. Finds changed words, colours, type, spacing, and things added, removed or moved. Use to see, check or show what changed between two versions of a UI, design, component, message, document, prompt, plan or drawing: a before and after picture for a pull request or a message, explaining a design or copy change to a person, or checking your own edit did what you meant and nothing else. For a change to a shared component or design token, also shows every place it is used and what it broke there: labels that wrap or are cut short, buttons that drop, rows that no longer fit, places that did not take it. The way in is HTML, so anything you can write as HTML can be compared. It cannot compare two images or screenshots, and for source code a text diff is the better tool."
license: MIT
compatibility: Needs a Unix shell. Pictures and data also need Chrome, Chromium, Edge or Brave, or macOS. No packages to install and no network access.
metadata:
  author: idamadam
  version: "1.1.0"
---

# Diff anything

A toolkit for showing what changed between two versions of anything.

The tool finds the differences and marks them. You bring what it cannot
know: what the thing is, what its parts are called and what the change is
for. You have that from the conversation and the context you are working
in, so use it. Write the two versions as HTML in whatever way shows the
thing best, and put your own names and words on the picture.

Use it to:

- **Show a person what changed.** A before and after picture for a pull
  request, a message or a document, with the changes marked and named.
- **Check your own edit.** After changing a piece of UI or copy, confirm it
  did what you meant and nothing else.
- **Read a change you did not make.** Get the list of what differs between
  two versions as data, with exact values.

- **See where a component change lands.** Change a button or a token, and get
  one sheet of every place it is used, with what broke first.

It cannot compare two images or screenshots: it reads the elements of a
page, not pixels. For source code, a text diff is the better tool.

## How it works

Give it two renderings of the same thing as HTML, a before and an after. It
finds every visible difference between them and gives it back three ways: a
page with the two side by side and the changes marked, a picture of that
page, and the changes as data.

Three facts about how it sees, for deciding how to write the HTML:

- **It sees boxes with words on them.** It matches a box in the before to
  one in the after by its words and where it sits, and names it by its
  words. A thing that is its own box with its name on it can be followed;
  a thing with no words, or whose only words changed, cannot.
- **It reports every difference, meant or not.** Two versions made the same
  way differ only where the thing changed.
- **In a drawing it needs words to go by.** An `<svg>` is read part by part
  when most of its shapes have a label drawn on them or in a `<g>` of their
  own with them. One whose shapes are not labelled that way (a chart whose
  bars and numbers are all loose in the `<svg>`), one with no text, and any
  `<canvas>`, comes back as one "redrawn" with no detail.

Nothing has to be installed. The scripts need a Unix shell. The picture and
the data also need a browser the script can start with no window: Chrome,
Chromium, Edge or Brave (`CHROME_PATH` names another), or on a Mac with none
of them, macOS itself. Where a script cannot run (Windows, or Linux with no
such browser), `references/by-hand.md` has the same steps done by hand or
with your own browser tool.

## What it reports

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

It works out cause where it can. An added row that pushes everything below it
down is one change (the row), not twenty.

## The commands

Paths are relative to this folder. Run scripts by their full path.

```bash
sh scripts/compare.sh before.html after.html --out compare.html --png compare.png
```

Writes the compare page: one self-contained HTML file that runs the
comparison in whatever browser opens it. With `--png` it also saves the
picture, and prints the changes as JSON.

```bash
sh scripts/screenshot.sh compare.html --png compare.png
```

Saves the picture of a compare page you already have and prints its changes
as JSON. Leave out `--png` for the data alone.

If you have a browser you can drive and the picture is only for the person
in the conversation, you do not need `--png`: write the page and open it
there. `--png` is for when a picture file is needed.

| Option | Effect |
| --- | --- |
| `--out file.html` | Where to write the page. Default `compare.html`. |
| `--width 640` | Width each side is rendered at, in pixels. Default 640. Both sides get the same width, and both grow if the piece is wider than that. Set it near the piece's own width, or the picture is mostly empty space. |
| `--labels "v1,v2"` | Names over the two sides. Default `Before,After`. |
| `--notes file.json` | Your own words on the picture. See "Saying what the change means". |
| `--fit 900` | The width the picture will be read at, in pixels. Default 900, about a pull request comment. With no `--fit`, a piece between about 430 and 680 wide gets a picture up to 1,100 wide so its annotations can stay beside it. Pass `--fit` to hold the width you give. |
| `--side` | Keep the annotations beside the pair even for a wide piece. The piece shrinks to fit, down to 30%. |
| `--stack` | Before above after. Harder to compare; for a piece that is very wide and short. |
| `--bands` | Also draw padding and gap bands on the elements whose spacing changed. Off by default: on a small piece they crowd everything else. |
| `--close-ups auto` | `auto` gives a close-up to each change that is only of shape or spacing. `chosen` shows only the ones your notes ask for. `none` shows none. See "Choosing what to enlarge". |
| `--theme file.json` | The look of the picture. With no `--theme`, a `diff-theme.json` in this folder or one above it, up to the top of the repository, is used. `none` ignores it. See "Matching the project's look". |
| `--json` | Also print the changes as JSON. Needs a browser the script can start. |
| `--png file.png` | Also save a picture of the whole page, at twice the page's pixel size. Needs the same. Implies `--json`. |

Paths you pass are relative to where you run the command, and folders in
`--out` and `--png` paths must already exist. Each input can be a
whole page or a fragment. Text you want compared as a rendering has to be
wrapped in HTML by you first.

## The picture

Before and after sit next to each other. Changed words are marked on the
text itself: struck red on the before, underlined green on the after. Every
other change has an annotation beside the after: the thing's name in bold,
then what changed on it, old → new, and a thin line to a dot at its place.
The line goes in to the thing itself where it can get there over empty
ground. Where words or another part are in the way it stops at a dot on
the edge of the picture, level with the place. Only what was removed is
annotated on the before side. A change of shape or spacing has a small
close-up beside it, before on the left and after on the right, with the
space shaded purple. A note of yours about something that was
replaced (one thing removed, another added) reads once, beside the after.

**It is tuned for one isolated piece:** a message, a card, a form, a panel,
one region of a screen. Up to about 680 wide and about eight annotations it
reads at a glance. For a change on a full page, cut the changed region out
and compare that. A whole page still works, but it is shown small and its
annotations sit above and below it.

Look at the picture before you send it. If the layout chosen is wrong for
your piece, `--side`, `--stack`, `--width` and `--fit` change it. A wider
`--fit` (say 1400) makes the pair bigger, for a picture that will be opened
full size and not read in a comment.

`references/picture.md` has how the layout is chosen and what every mark
means.

## Your own words on the picture

The tool measures. It can say "Radius 8 → 14". It cannot say what a change
is for, which changes belong together, or which one looks like a mistake.
The names it gives things are guesses from the HTML. A reader needs the
real names and the meaning, and you know both.

Run once with `--json` (or `--png`, which prints the same data), read
`changes`, then write a notes file and run again with `--notes`:

```json
{
  "headline": "Notifications panel: brand green, rounder corners, a little more room",
  "summary": "A restyle to match the new brand. Nothing about how it works should have changed, with one exception to check.",
  "notes": [
    { "changes": [10], "title": "Weekly digest",
      "say": "This toggle is now on by default. Intended, or left over from testing?" },
    { "changes": [7, 13, 18, 3], "title": "Brand colour", "properties": ["Background", "Border colour", "Text colour"],
      "say": "Every blue is now the brand green: toggles, the save button and the badge.", "values": false },
    { "changes": [1, 5, 8, 11, 15], "title": "Borders", "properties": ["Border colour"],
      "say": "Every border is a shade lighter." }
  ]
}
```

- `headline`: the whole change in one line. `summary`: one or two sentences
  under it, for the reason or for what did not change.
- A note covers one change or several, named by their `n` in `changes`. One
  note over several is how you say "these are one decision".
- `title` is the name of the decision or the thing, in the reader's words.
  `say` is one or two sentences.
- When something looks unintended, ask about it in `say`: "Was dropping
  guest access intended?"
- `properties` limits a note to those values on its elements; the others
  keep a measured annotation of their own. `values: false` leaves out the
  values your sentence already states.
- Changes you do not mention keep their measured annotation.
- The numbers come from a `--json` run of the same two files on the same
  machine. Change an input and they move. A number that is not in the
  comparison stops the run with an error and no picture.
- Write a few notes, not one per change. Past about eight annotations, group
  the changes that are one decision ("Corners", "Brand colour").
- A piece with a lot of changes stays busy even when grouped. That is yours
  to judge. If the picture is slow to read, compare a smaller part, or send
  two or three pictures that each show one part or one kind of change.

### Choosing what to enlarge

A close-up shows one place before and after, enlarged, beside its
annotation. Left alone, changes of shape and spacing get one and nothing
else does. You know which change matters, so choose when it helps:

```json
{ "changes": [4], "title": "Card padding",
  "say": "Tighter than the other cards. Intended?", "closeUp": true }
```

- `"closeUp": true` enlarges any change that is on both sides: a colour, a
  weight, a reworded button. Over several changes, give the number of the
  one to enlarge: `"closeUp": 4`. `false` leaves the close-up out.
- With nothing but `changes` and `closeUp`, the change keeps its measured
  annotation. You are only choosing the close-up.
- Enlarge what you are asking about or what looks unintended, usually one to
  three. When everything is enlarged nothing stands out. `--close-ups chosen`
  keeps the picture to your picks.
- Leaving a close-up out never hides a change: its name and values stay.
- `closeUps` in the data lists what was enlarged. `closeUpsNotShown` lists a
  pick that could not be, and why: something added, removed or only moved has
  nothing to compare.

`references/notes.md` has what makes notes land and exactly what a note
shows and hides. Read it before writing notes for a real reviewer.

## When a component changes

A change to a shared component is the same everywhere, so a picture of each
place says it over and over and hides what matters: where it broke
something. For that, make a rollout sheet:

```bash
sh scripts/rollout.sh before/ after/ --png rollout.png
```

- `before/` and `after/` hold one HTML file for each place, with the same
  names in both. Each file is a whole small page or fragment, with its styles.
- The sheet says the change once, then the places that need a look, worst
  first, then the ones that are probably fine.
- It finds the component by itself. `--component ".btn"` names it.
- `--width 400` is how wide every place is rendered. A place can have its own,
  and its own name, in `--notes`.
- **Then fix what it found and run it again.** `needALook` in the data is how
  many are left and `places[].found` says what is wrong in each.
- Choose places that are hard on the component: the narrowest one, the longest
  label, another language, a list of many, on a dark ground, beside another
  one. Ten easy places prove nothing.

`references/rollout.md` has how to get the places out of a project, what it
looks for and what it does not see.

## Matching the project's look

The picture can use the project's own colours and typeface. Put a
`diff-theme.json` at the top of the project and every later picture uses it:

```json
{ "paper": "#f3f1f9", "ink": "#12382b", "added": "#0b7a5a", "removed": "#c93a2b",
  "font": "Bricolage Grotesque", "titleSize": 30, "radius": 18 }
```

- Take the values from the project's design tokens. Every setting is
  optional. A typeface and two colours already make it theirs.
- Offer to write the file when a project has a clear look of its own and you
  expect to make more than one picture. Do not add it to someone's
  repository without asking.
- A theme cannot hide a change. Colours that could not be read or told apart
  are replaced, and `theme.changed` in the data says which and why. Look at
  the picture after writing one.

`references/theme.md` lists every setting.

## The changes as data

`--json` prints one object. The parts you will use most:

- `changes`: one entry per changed element, with `n` (its number), `kind`
  (`content`, `appearance`, `layout`, `state`, `added` or `removed`),
  `label`, and `details`, a list of `{ property, before, after }`.
- `consequence: true` on a change means it only moved or resized because of
  another change. These are not marked on the picture.
- `notes`: the changes grouped the way the picture groups them.
- `total` counts changed elements. `total: 0` with `matched` above zero
  means no visible difference.
- `picture` and `pageFile` say where the files went.

`references/data.md` has every field.

## The engine in your own page

`diff-anything.js` is the engine as one browser file. It sets a global,
`DiffAnything`, with `record`, `diff`, `draw`, `compare`, `notes`, `settle`
and `clear`, for running the comparison and drawing the marks inside a page
of your own. `references/engine.md` has how to call it.

## Limits

- **It compares renderings, so both sides must render.** Inputs go into
  `srcdoc` frames. Relative links to stylesheets, images or fonts will not
  load; inline them or use absolute URLs. Scripts in the inputs run.
- **Same width on both sides.** A different width is a layout change
  everywhere.
- **Elements are matched by tag, classes, text and position.** A side that
  was restructured comes out as removals and additions, not as changes.
- **One state per side.** Hover, focus, open menus and animation frames are
  whatever the page shows when recorded.
- **Hidden things are not compared:** `display: none`, zero opacity, anything
  under 3 pixels, the contents of `<canvas>` beyond "it changed".
- **2,500 elements per side.** Past that, `truncated` is true in the data.
- **A whole page is shown small.** A small change on it cannot be seen in
  the picture, only read in its annotation. Compare the changed region.
- **Tested in Chrome and in macOS's own WebKit, on a Mac.** Safari itself,
  Firefox, Edge, Brave, Linux and Windows are untested: look at the picture
  before relying on it there.

`references/limits.md` has the finer ones.
