---
name: diff-anything
description: "A visual diff of anything. Shows what changed between two or more versions of a thing, with changed words struck and underlined, every change named with its old and new value, and the list as data. Use to see, check or show what changed in a UI, design, component, message, document, prompt, plan or drawing: a before and after picture for a pull request or a message, comparing design directions, explaining a design or copy change, or checking your own edit did what you meant and nothing else. For a change to a shared component or design token, finds what it broke in every place it is used: labels that wrap or are cut short, buttons that drop, rows that no longer fit. Has parts to lay out your own diff page with. The way in is HTML, or two pictures of anything: it finds what changed between two screenshots, and draws changes you measured yourself in a 3D part, a map, a tune. For source code a text diff is the better tool."
license: MIT
compatibility: Needs a Unix shell. Pictures and data also need Chrome, Chromium, Edge or Brave, or macOS. No packages to install and no network access.
metadata:
  author: idamadam
  version: "1.9.0"
---

# Diff anything

A measured drawing of what is different between two versions of anything.

The skill finds every difference, measures it, and draws the marks, lines and
close-ups on the thing itself. You decide what matters to the person who gets it,
name it, and lay it out.

Every picture takes two steps. Run the scripts by their full path.

## 1. List what changed

```bash
sh scripts/list.sh before.html after.html --width 1200 --png diff.png
```

It draws both versions whole, the old beside the new, and prints every difference as
a line with a letter: `a`, `b`, `c`. **Read the lines with `!` first:** a number or a "not"
that changed, words too faint to read, a label that wraps now. Lines with `=` are worked
out for you.

- **`--width` is how wide the thing is made to be:** about 1200 for a laptop page, 390
  for a phone, a card or a part at its own width.
- **It takes two HTML files or two screenshots** (`--scale 2` for a phone's or a Mac's).
  Use the HTML when you have it: it gives exact values. Files a page links to are put in.
  For plain text, a message or a table, write both sides as HTML the same way.
- **There is no need to open or diff the two files yourself.** The list has what is in them.
- **To check your own edit,** stop here: is the list what you meant, and nothing else?

## 2. Say what it means

The list ends with the command. One line for each decision:

```bash
sh scripts/annotate.sh diff.png <<'END'
# the whole change in one line, the most important thing first
a c: short title | what is different for the person using it
b?: short title | what looks like a mistake, as a question
hide d
END
```

- **Say what they should see first in the `#` line.** Often it is what the changes have in
  common, or the one that costs them something, or the one nobody meant.
- **Speak from where they stand.** Someone who lost a button looks for its old name.
  Someone who pays wants to know what it costs them.
- **`?` asks about what looks like a mistake.** You know what changed, seldom why.
- The values are drawn for you. A letter you skip keeps its own.
- It checks the result and says what is worth fixing. Send only the lines that change.

Look at the small picture it names, once, before you send it. Tell the person you are
working with what you left off.

## When that is not enough

| You need | Read |
| --- | --- |
| To choose between designs, show a shared component in every place it is used, write a page or a report round it, or make a picture for a phone message | `references/layout.md`: tags for a page of your own |
| Exact data as JSON, or changes that one element at a time cannot tell | `scripts/compare.sh`, `references/compare.md`, `data.md` |
| To draw changes you measured yourself in a 3D part, a map, a recording | `references/pictures.md` |
| The look of a project on every picture | `references/theme.md`. Ask before adding a `diff-theme.json` |
| To know what a mark means, or why something came out wrong | `references/picture.md`, `limits.md` |

## Good to know

- It needs a Unix shell and a browser it can start with no window: Chrome,
  Chromium, Edge or Brave (`CHROME_PATH` names another), or macOS itself. Without
  one, `references/by-hand.md` has the same steps done by hand.
- It sees what is on screen: one state at a time, nothing hidden, and a
  `<canvas>` or unlabelled drawing only as "redrawn". Both sides the same width.
- For source code, a text diff is the better tool.
