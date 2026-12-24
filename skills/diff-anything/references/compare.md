# The before and after page, in full

Read this when the plain picture from `scripts/compare.sh` needs a different
size, your own words, or chosen close-ups.

## Options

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

