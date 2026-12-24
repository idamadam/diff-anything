---
name: diff-anything
description: "A visual diff of anything. Shows what changed between two or more versions of a thing, with changed words struck and underlined, every change named with its old and new value, and the list as data. Use to see, check or show what changed in a UI, design, component, message, document, prompt, plan or drawing: a before and after picture for a pull request or a message, comparing design directions, explaining a design or copy change, or checking your own edit did what you meant and nothing else. For a change to a shared component or design token, finds what it broke in every place it is used: labels that wrap or are cut short, buttons that drop, rows that no longer fit. Has parts to lay out your own diff page with. The way in is HTML, or two pictures of anything: it finds what changed between two screenshots, and draws changes you measured yourself in a 3D part, a map, a tune. For source code a text diff is the better tool."
license: MIT
compatibility: Needs a Unix shell. Pictures and data also need Chrome, Chromium, Edge or Brave, or macOS. No packages to install and no network access.
metadata:
  author: idamadam
  version: "1.7.0"
---

# Diff anything

For showing people what is different between two versions of anything, and what
it means for them.

The skill finds every difference, measures it and draws marks, lines and
close-ups. What matters, to whom, and how to show it is yours. That part is most
of the work.

## First: what is this difference about?

Get the facts (next section). Then, before you lay anything out, answer three
things for yourself:

1. **Who will look at it, and what will they do next?** Approve it, pick one,
   find a button, sign, fix it, smile.
2. **What is the one thing they should see?** Often it is what the changes have in
   common, or the one that costs them something, or the one nobody meant. Not
   the first on the list, and seldom the largest.
3. **What would show that thing best?** Struck and underlined words are good at
   wording. A count, an order, a distance, an amount or a shape is better drawn: a
   rota where Sam went from two weekends to four is two rows of weekends, not a
   list of edited cells.

Then give the one thing the most room, and make the rest smaller, group it or
leave it out. A page that marks everything equally makes them do this work
themselves. Colour is for what they have to act on: a change that asks nothing of
them does not need a mark.

Say it from where they stand. Someone who lost a button looks for its old name.
Someone who wrote a brief wants what they asked for apart from what they did not.
Someone who pays wants the amount in a year. Someone who builds it wants both sides
next to each other and every exact value, colour codes too: `compare.sh` below is
usually right for them.

**When it is for pleasure** (a gift, a post, the story of how something came to
be), the changes are your research, not the page. Look across all the versions for
a thread: something that grows, keeps coming back, turns up late or never made it.
Tell that one thing. A few words with each version can carry it along, as a joke
has steps before its last line. Lines and notes that explain what changed turn it
back into a report. Their own words are better than yours, so use those.

**Everything below is a starting point.** The page is ordinary HTML and does not
have to look like a diff. When you can see a better way to show it, build that,
and use the skill for the facts and for the parts that help.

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
- `consequence: true` means it only moved because of something else.
- **Give it things as they are.** Files a page links to are put in for you. For
  plain text, a message or a table, write both sides as HTML the same way, with
  every word kept. It matches things by their words and place, so anything built
  differently on one side comes out as a change.
- **Check your own edit** the same way: is the list what you meant, and nothing else?

## Show it

Lay out a page with these tags in it, then draw it:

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

A good place to start, for showing somebody what changed, is **one marked copy
with what each change means beside it**:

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

`cases/` has whole pages for other jobs, to copy, change or ignore:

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

- **Put the note at its place.** Never number a picture and explain the numbers
  elsewhere: they have to look each one up, find it and come back.
- **Say each thing once,** in the place that shows it best. The words are already
  marked, so a callout says what they do not: it costs more, it gets cut off,
  nobody asked for it.
- **Close in.** A whole screen shown small helps nobody. Give each part that
  matters its own view with `crop=".summary"`, large enough to read. A picture
  for a phone is about 560 wide with type of 16 or more.
- **Line up what is being compared.** Three designs are compared at the same spot
  in each, not one after the other.
- **Group what is one decision,** and leave out what only follows from it.
- **Take the colours and type from the thing itself,** so it feels like theirs.
- **Never type a number the page can measure.** Use `<diff-value>` or `show`. One
  you worked out yourself goes in as `<diff-value from="7.1" to="4.6">Contrast</diff-value>`.

## Two pictures

With screenshots, or pictures of anything else, a version is a picture and a file
says what changed on it:

```bash
sh scripts/read-pictures.sh before.png after.png --out changes.json
```

```html
<diff-version id="was" src="before.png"></diff-version>
<diff-version id="now" src="after.png" changes="changes.json"></diff-version>
```

For two screenshots the script finds the changes and measures them. It sees dots,
not things, so look at both pictures, name each change, put right what it got
wrong and drop what does not matter. Then all the tags work on them.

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
