# Ideas for a screen

For "show me ideas for this screen", "how could this be better", "what else could
this be". They get one picture: today once, each idea beside it, and a few notes
joined to the places they are about. They look at it and hardly read.

## 1. Design first, with nothing from this skill

Do not run a comparison, and do not think about what will be marked. Agents who
start with the diff make small, careful edits. That is right for finishing a
design and wrong for finding one.

- **Know what they open this screen for.** What do they want to know or do, and what do
  they do next? If they have not said and nothing in the project does, ask them that in
  one short question before you design. Code says what a screen does, not what it is for.
- **Look at the screen running,** as the person who uses it, on an ordinary day and
  on a bad one. Find what most gets in their way. Read the code for what a tap does.
- **About three ideas, each solving a problem in a different way.** Not three looks,
  and not one idea in three sizes. If two would be built the same way, drop one.
- **Take each as far as it wants to go.** New parts, another order, things taken away.
  Show it at the moment it helps, with the sheet open or the warning there.
- **Save each as a page of its own,** whole, at the screen's own width, beside
  `today.html`. Start from what the running screen renders (its HTML with its styles),
  so that the ideas look like theirs. Keep the words of everything that stays.
- **Real figures or invented ones, the same in all,** and they add up. Never
  somebody's private data: make it up, and say so on the picture.

Look at each one by itself and finish it before you go on.

## 2. Then one picture

If `diff-anything` is installed (`command -v diff-anything`):

```bash
diff-anything ideas today.html idea1.html idea2.html idea3.html --width 390 --out ideas.png
```

It says what each idea no longer has, and how to write the words. One more call
draws the picture: it cuts long pages, and leaves out marks that would be wrong. You need none
of the skill's other files for this.

Without it, copy `cases/ideas.html` beside your pages. It is the same layout, with
the notes to fill in:

```bash
sh scripts/page.sh page.html --png ideas.png
```

Is a page much longer than a screen? Give every view the same `height`, below the last thing
you speak about. Are things marked as new that are on today's version too? Add `marks="none"` to
the views: the notes say what is new.

What is gone you find yourself: go down today's version line by line and look for
each thing in each idea. The data has them too, under `comparisons`, as `removed`.

## 3. The words

They matter most, and there are few of them.

- **The headline is the problem,** as it is today, with the fact that shows it:
  "Groceries looks fine today, but it's heading for $260 over". Not "Three ideas for
  Spending". A short line under it says what the ideas do, and that figures are invented.
- **Each idea has a name that says what you can do,** "Cover an overspend", and a line
  for what you get: "Finds the money to fix it".
- **One to three notes an idea.** A title of 2 to 6 words, and one sentence under 16.
  Say what it means for them. What was added can be seen.
- **What is lost is a question,** in the idea that loses it: "Would you miss the
  transactions?" Think of taps and swipes too, which no picture shows. Ask as well
  what has to be true for the idea to work.
- **Leave the designs alone now.** Change one only where writing this shows it is wrong.

## 4. Send it

Look at the picture once. Then send it with one or two sentences: which idea you would
start with and why, and what you made up. Do not describe the ideas again.
