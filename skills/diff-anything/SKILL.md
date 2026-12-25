---
name: diff-anything
description: "A visual diff of anything. Shows what changed between two or more versions of a thing, with changed words struck and underlined, every change named with its old and new value, and the list as data. Use to see, check or show what changed in a UI, design, component, message, document, prompt, plan or drawing: a before and after picture for a pull request or a message, comparing design directions, explaining a design or copy change, or checking your own edit did what you meant and nothing else. For a change to a shared component or design token, finds what it broke in every place it is used: labels that wrap or are cut short, buttons that drop, rows that no longer fit. Has parts to lay out your own diff page with. The way in is HTML, or two pictures of anything: it finds what changed between two screenshots, and draws changes you measured yourself in a 3D part, a map, a tune. For source code a text diff is the better tool."
license: MIT
compatibility: Needs a Unix shell. Pictures and data also need Chrome, Chromium, Edge or Brave, or macOS. No packages to install and no network access.
metadata:
  author: idamadam
  version: "1.8.0"
---

# Diff anything

A measured drawing of what is different between two versions of anything.

The skill finds every difference, measures it, and draws the marks, lines and
close-ups on the thing itself. You decide what matters to the person who gets it,
name it, and lay it out.

## First: what is this difference about?

Get the facts (next section). Then, before you lay anything out, answer three
things for yourself:

1. **Who will look at it, and what will they do next?** Approve it, pick one,
   find a button, sign, fix it, smile.
2. **What is the one thing they should see?** Often it is what the changes have in
   common, or the one that costs them something, or the one nobody meant. Not
   the first on the list, and seldom the largest.
3. **What shows it best?** Nearly always both of them whole, the old beside the new,
   with a callout at each change. They know the old one, and find their way from it.
   Add a close-up only for what is too small to see there.

Then give the one thing the most room, and make the rest smaller, group it or
leave it out. A page that marks everything equally makes them do this work
themselves. Colour is for what they have to act on: a change that asks nothing of
them does not need a mark.

Say it from where they stand. Someone who lost a button looks for its old name.
Someone who wrote a brief wants what they asked for apart from what they did not.
Someone who pays wants the amount in a year. Someone who builds it wants both sides
next to each other and every exact value, colour codes too: `compare.sh` below is
usually right for them.

**The layout is yours. The marks, the lines and the measurements come from the
skill,** so that every one of them is in the right place and true. Show the thing
itself, not a redrawing of it. Where the tags cannot show something, add your own
drawing to the page beside them, with numbers from the data, and say in your
message which numbers you worked out yourself.

## Get the facts

```bash
sh scripts/compare.sh before.html after.html --width 400 --png compare.png
```

It opens both in a browser and prints every difference as JSON, with exact values
before and after: words, colours, type, spacing, size, position, state, things
added and removed. It also saves a picture of both sides with the changes marked
and named, which is often all a pull request needs. `--width` is about the piece's
own width. `references/compare.md` has the options, and how to name changes and
add notes to that picture.

- **Read `check` first.** It lists what is most often missed: a number, a time or
  a "not" that changed inside a sentence, and words that became too faint to read.
- **Then `broke`:** what the change did to the things around it, such as a label that
  wraps now or a button that dropped to the next line. It is on the picture too.
- **`charts`** has every bar chart and line chart it could read: its name, the height
  of each bar or point on both sides, and what that comes to. It says how the
  drawing changed. What the bars stand for is yours to add.
- `consequence: true` means it only moved because of something else.
- **Give it things as they are.** Files a page links to are put in for you. For
  plain text, a message or a table, write both sides as HTML the same way, with
  every word kept. It matches things by their words and place, so anything built
  differently on one side comes out as a change.
- **Check your own edit** the same way: is the list what you meant, and nothing else?

## Show it

**Start from a page that is already marked,** and make it theirs:

```bash
sh scripts/start.sh before.html after.html --width 400 --out page.html --png page.png
```

It writes `page.html`: both sides, the changed words marked, and a callout at each
change it measured. Look at the picture, then edit the page. A blank page, or a
drawing of your own, loses the marks and the lines, and they are what shows
somebody where to look.

- **Several screens or places:** give it every pair, or the two folders.
- **One change that reaches many places,** a text size or a token: add `--broke`, and
  the callouts say what it did to each: a label cut off, a button that dropped.
- **Two screenshots:** give it the pictures. It finds the changes and you name them.
- **Say what each one means.** The data has a line to paste for every change under
  `callouts`: give it your own name and words. Changed words have a mark but no
  callout, so add one where they matter: a new date, a price.
- **Then take away** what they do not need. Leave the marks on, and the old one: a
  reader who does not have it in front of them cannot tell what moved. Keep the two
  next to each other, not one under the other.
- **When one of them is right,** such as a design somebody has to match, give
  `start.sh` the wrong one first. Then every arrow reads from what it is to what it
  should be, and nothing right is struck out.
- **Something that is somewhere else now** gets a line from its old place to its new
  one: `was=".old-place"` on its callout, with the two next to each other. This is how
  to answer "where did it go?", in place of numbers and a key.
- **Something that is gone** gets its callout on the old one, where it was. A line to
  an empty spot points at nothing.
- **If you found what to do about it,** a fix you tried, show that next to it too.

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

`references/page.md` has every setting.

### What makes one easy to read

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
- **Take the colours and type from the thing itself,** so it feels like theirs. For
  something personal, to keep or to print, `marks="pen"` writes the changes on by
  hand, in one ink of your choice.
- **Never type a number the page can measure.** Use `<diff-value>` or `show`, with
  `codes` where they need a colour's hex. One you worked out yourself goes in as
  `<diff-value from="7.1" to="4.6">Contrast</diff-value>`.

## Two pictures

`start.sh` takes two screenshots as they are (`--scale 2` for a phone's or a Mac's).
It finds and measures the changes, writes them to `changes.json`, which its page uses,
and draws them with its own hints for names. It sees dots, not things: name each change
in that file, drop what does not matter, and draw the page again. **Join what is one
change:** a tab that went and a button that came may be the same thing. Give it one
name, with `whereBefore` from the first and `whereAfter` from the second, and a line
joins the two places. All the tags work on them.

For a 3D part, a map or a recording, measure with a script of your own and write
the file from it. `references/pictures.md` has the format. Do not read numbers off
a picture by eye.

When you have the HTML, use it: it gives exact values and sharp close-ups.

## Before you send it

1. **Look at the picture as the person who gets it,** at the size they will see it.
   What do you see first? If it is not the one thing, make that larger, move it up,
   or take away what is next to it, and look again. A first draft usually treats
   everything alike.
2. **Read `problems`, `crowded` and `notShown`** in the data. Fix the first two.
   Tell the person you are working with what you left out, when it matters or
   nobody meant it.
3. **Put each question where its answer is.** Ask the person who made the change in
   your message, not on a picture they may be about to show somebody else.

## Good to know

- It needs a Unix shell and a browser it can start with no window: Chrome,
  Chromium, Edge or Brave (`CHROME_PATH` names another), or macOS itself. Without
  one, `references/by-hand.md` has the same steps done by hand.
- It sees what is on screen: one state at a time, nothing hidden, and a
  `<canvas>` or unlabelled drawing only as "redrawn". Both sides the same width.
- A project with its own look can have a `diff-theme.json` that every
  `compare.sh` picture uses. Ask before adding one. `references/theme.md`.
- For source code, a text diff is the better tool.

| Read | When |
| --- | --- |
| `references/data.md`, `engine.md` | You need more from the JSON, or to call the engine from code |
| `references/picture.md` | Somebody asks what a mark on the picture means |
| `references/limits.md` | Something came out wrong, or it is a large or unusual page |
