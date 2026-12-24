---
name: diff-anything
description: "A visual diff of anything. Shows what changed between two or more versions of a thing, with changed words struck and underlined, every change named with its old and new value, and the list as data. Use to see, check or show what changed in a UI, design, component, message, document, prompt, plan or drawing: a before and after picture for a pull request or a message, comparing design directions, explaining a design or copy change, or checking your own edit did what you meant and nothing else. For a change to a shared component or design token, finds what it broke in every place it is used: labels that wrap or are cut short, buttons that drop, rows that no longer fit. Has parts to lay out your own diff page with. The way in is HTML, or two pictures of anything: it finds what changed between two screenshots, and draws changes you measured yourself in a 3D part, a map, a tune. For source code a text diff is the better tool."
license: MIT
compatibility: Needs a Unix shell. Pictures and data also need Chrome, Chromium, Edge or Brave, or macOS. No packages to install and no network access.
metadata:
  author: idamadam
  version: "1.6.0"
---

# Diff anything

A toolkit for showing what changed between two versions of anything.

The tool finds the differences and marks them. You bring what it cannot
know: what the thing is, what its parts are called and what the change is
for. You have that from the conversation and the context you are working
in, so use it. Write the two versions as HTML in whatever way shows the
thing best, and put your own names and words on the picture.

Use it to:

- **Show a person what changed.** One copy with the old and the new marked on
  it, and a note beside each change that needs one. Start from
  `cases/tell-someone.html`.
- **Give somebody what they need to review it.** A before and after picture for
  a pull request or a document, every change named with its exact values.
- **Check your own edit.** After changing a piece of UI or copy, confirm it
  did what you meant and nothing else.
- **Read a change you did not make.** Get the list of what differs between
  two versions as data, with exact values.
- **Choose between designs.** Two or more directions beside what there is now.
- **See where a component change lands.** Change a button or a token, and find
  every place it broke.
- **Explain a change.** Prose with the measured change in the sentence.

When you have the HTML, give it the HTML: it reads elements, so it can say a
radius went from 8 to 14. With only pictures it can still show what changed:
see "Two pictures of anything". For source code, a text diff is the better tool.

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

## Two ways in

**One command**, for the list of changes, and for a picture somebody will review
or build from. Run it first either way: it tells you what there is to say.

```bash
sh scripts/compare.sh before.html after.html --width 400 --png compare.png
```

It prints the changes as JSON and saves a picture: both sides, changed words
marked, everything else named beside them with its old and new value. Set
`--width` near the piece's own width. Paths to scripts are relative to this
folder; each input is a whole page or a fragment.

Look at the picture, then add what the tool cannot know. Names are guesses from
the HTML, so give the ones that read badly a `title`, and say why where it
helps:

```json
{ "headline": "Notifications: brand green, rounder, more room",
  "notes": [
    { "changes": [7, 13, 18], "title": "Brand colour", "say": "Every blue is now the brand green." },
    { "changes": [4], "title": "Card padding", "closeUp": true } ] }
```

`changes` are the `n` from the JSON. Run it again with `--notes notes.json`.
`references/compare.md` has every option and how notes work.

Its picture is wide and its notes are measurements. That is right for a pull
request, and too small and too technical for somebody on a phone who wants to
know what is different.

**A page of your own**, for showing it to a person, and for anything else:
several versions, many places, prose, another layout.

## A page of your own

You lay it out from the primitives: versions, views, callouts, close-ups and
values. They take care of finding, measuring and drawing the changes. What matters, what
it means and how the page looks is yours. They are six tags in ordinary HTML:

| Tag | What it is |
| --- | --- |
| `<diff-version>` | The thing at one moment. As many as you like. |
| `<diff-view>` | Shows a version, whole or cropped, with its changed words marked. `marks="together"` shows old and new on one copy. |
| `<diff-callouts>` | Everything measured on a view, each joined to its place by a line. |
| `<diff-callout>` | One of those, with a name and words of your own: what the change means. |
| `<diff-closeup>` | One thing before and after, enlarged, anywhere on the page. |
| `<diff-value>` | One measured change inside a sentence: 12 → 17, or the words struck and underlined. |

```bash
sh scripts/page.sh page.html --png page.png
```

### Showing it to a person

The owner, a customer, a manager, whoever picks it up next. Start from this:
**one marked copy, and what each change means beside it.**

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

- **One copy is enough for old against new.** `marks="together"` strikes the old
  and puts the new beside it, so there is no second copy to look back and forth
  at, and there is room for the callouts. Say colours and sizes in a callout.
- **The words are already marked, so a callout says what they do not:** it costs
  more, this gets cut off, this got hard to read, nobody asked for this. Write it
  the way you would say it to them. A sentence under the picture makes them look
  for its place. A callout is at its place.
- **With words of your own, that is all it says.** For somebody who works on the
  thing, `show="Radius, Padding"` puts measured values with them, and `show="all"`
  every one.
- **More than fits:** a view for each part, close in with `crop=".summary"`, each
  with its own callouts, down the page.
- **Made for a phone:** about 560 wide, the type 16 or more.
- **Ask what they will do with it** and keep what touches that. Then tell the
  person you are working with what you left out: `notShown` lists it.

A picture cannot hold both on one copy: show the new one, with callouts. Where
comparing the shapes is the point, show both sides, with the callouts under them.

`cases/tell-someone.html` is a page to start from. Take its colours and type from
the thing you are showing.

### Two pictures of anything

A version can be a picture (png, jpg, webp, gif, svg), with a file saying what
changed on it. Everything else works the same: views, callouts, close-ups,
values. So anything you can take or draw two pictures of can be diffed.

```html
<diff-version id="was" src="before.png"></diff-version>
<diff-version id="now" src="after.png" changes="changes.json"></diff-version>
```

```json
{ "measuredBy": "compare_parts.py",
  "changes": [
    { "name": "The arm",
      "whereBefore": { "left": 420, "top": 310, "width": 160, "height": 40 },
      "whereAfter": { "left": 420, "top": 310, "width": 160, "height": 60 },
      "measurements": { "Thickness": { "from": "6 mm", "to": "9 mm" } } },
    { "name": "The old screw hole",
      "whereBefore": { "left": 610, "top": 640, "width": 50, "height": 50 },
      "comment": "Filled in." },
    { "name": "The label",
      "kind": "changed",
      "whereBefore": { "left": 40, "top": 700, "width": 90, "height": 20 },
      "whereAfter": { "left": 40, "top": 740, "width": 90, "height": 20 },
      "measurements": { "Colour": { "from": "#656d77", "to": "#1b1d22" } } } ] }
```

Leave out `whereAfter` for what is gone and `whereBefore` for what is new. What
has two different places is taken to have moved; the label above only slid
because something above it grew, so `kind` says what matters. Places are in the
picture's own pixels.

**For two screenshots, let it find them:**

```bash
sh scripts/read-pictures.sh before.png after.png --out changes.json
```

It measures and leaves every `name` empty. Look at both pictures, name each one,
correct what it got wrong and drop what does not matter. Then the page marks a
screenshot the way it marks HTML: changed words struck and underlined, what came
and what went tinted, and with `marks="words, space"` the space that changed.

**For anything else, measure with a script**, in whatever is on the machine, and
write the file from it. Do not read numbers off a picture by eye. The skill
cannot check them, so `measuredBy` is printed on the page: put the script's name,
or "by eye" when that is the truth.

`references/pictures.md` has every setting, and how to measure other kinds of
thing.

### Say each thing once

A diff is for work: somebody will review, decide or fix something from it. They
need the exact values and enough of the picture to see them. What makes a page
hard to read is not detail but the same detail again: a mark, a callout, a
shaded band and a sentence that all say the padding grew.

So take out repetition, never information they need:

- **Each change in one place, the one that shows it best.** Reworded: marked on
  the words. A value, or what a change means: a callout. A shape or a space too small to judge by eye: a
  close-up beside its values.
- **Put the note at the change.** Never number a picture and explain the numbers
  somewhere else: the reader has to look each one up, find it and come back. Join
  the note to its place with a callout, or say it in a table whose rows name the
  thing.
- **Group what is one decision**, and leave out what only follows from it: a line
  height that grew with its type, a page that got longer.
- **One way of writing it.** The same names, the same order and old → new
  everywhere, so a reader learns it once. Directions beside each other list the
  same things in the same order.
- **The picture first.** No heading that repeats the title, no sentence that
  describes what is in view. Write what cannot be seen: why, what it costs, what
  to check.
- **Repeat nothing across places.** One change to a component is said once, then
  only what is different in each place. Places that are fine are a sentence.
- **Then tell them what is not on the page**, from `notShown`, when it matters or
  nobody meant it.

How much to show depends on what they have to do. Reviewing needs every change.
Choosing needs the ones that differ. A quick "is this right?" needs the one in
question.

Use `<diff-value>` for every number the page can measure, sizes included
(`show="Height"`). For one you worked out yourself, give it `from` and `to`, and
be sure of it. `crowded` in the data says where a
page repeats itself or holds too much, and `problems` where it is broken.

`cases/` has whole pages to copy and change, or to ignore:

| File | For |
| --- | --- |
| `tell-someone.html` | Showing somebody what changed: one marked copy, and callouts in plain words |
| `before-and-after.html` | What `compare.sh` makes, when you want to change it |
| `directions.html` | Choosing between two or more designs, with a table that lines them up |
| `rollout.html` | A change to a shared component or token: what it broke in every place it is used |
| `written-note.html` | A change explained in prose, with close-ups between the sentences |
| `one-picture.html` | The new version only, large, with every change on it |
| `pictures.html` | Two pictures of anything, with a file of what changed |

`references/page.md` has every setting.

## Before you send it

1. **Read `check` in the data first.** It lists the changes most often missed:
   a number, a time or a "not" that changed inside a sentence, and words that
   became too faint to read. A restyle that turns 6 pm into 6 am is the most
   important thing on the page and the smallest mark on it.
2. **Then `notShown` and `problems`**, for a page of your own.
3. **Look at the picture.**
4. **Put each question where its answer is.** If the person you are talking to
   made the change, ask them in your message: "Did you mean to move the
   deadline?" They may be about to show the picture to somebody else. Put a
   question on the picture only when its readers are the ones who can answer.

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

## The data

`--json` prints one object, and so does `--png`. Mostly you need `changes`: one
entry per changed element, with its number `n`, its `kind` and its `details`, a
list of `{ property, before, after }`. `consequence: true` means it only moved
or resized because of another change. `total: 0` with `matched` above zero means
no visible difference. `references/data.md` has every field, and
`references/engine.md` how to call the engine from code of your own.

## Limits

- **It compares renderings, so both sides must render.** Local
  stylesheets, fonts and images a page links to are put in for you, so give it
  the page as it is. Scripts it links to are not. Scripts written in it run.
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
- **`compare.sh` is tested in Chrome on a Mac and on Linux, and in macOS's own
  WebKit.** Pages of your own, and putting in the files a page
  links to, are tested in Chrome on Linux only. Safari itself,
  Firefox, Edge, Brave and Windows are untested. Look at the picture before
  relying on it.

`references/limits.md` has the finer ones.
