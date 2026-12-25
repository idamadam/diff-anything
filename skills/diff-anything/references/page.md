# The parts, in full

Read this when you lay out a page of your own. `cases/` has whole pages to
start from.

A page is ordinary HTML with six tags in it. The tags show what changed. The
layout, the type, the colours and the words round them are yours.

```bash
sh scripts/page.sh page.html --png page.png
```

This puts the versions and the kit into one file (`page.built.html`, or
`--out`), takes the picture and prints the data. `--theme file.json|none` and
`--json` work as for `compare.sh`.

## diff-version

The thing at one moment. Not shown by itself. One to a line.

```html
<diff-version id="was" src="before.html" width="380"></diff-version>
<diff-version id="now" src="after.html" width="380"></diff-version>
```

- `src` is looked for beside the page. Or leave it out and put the HTML in a
  `<script type="text/plain">` inside the tag, with `</script>` written
  `<\/script>`.
- `width` is how wide it is rendered. `height` is for a thing that is as tall
  as its window: leave it out otherwise.
- **What it is compared with:** the first version on the page, unless `from`
  names another. For steps in a row give each the one before it. For many
  places, give each "after" its own "before".
- `src` can be a picture, with `changes="changes.json"` on the later version to
  say what changed. `pictures.md` has the file. `about`, `only` and `except` then
  take the names in it: `about="The arm"`.

## diff-view

Shows a version, compared and marked.

```html
<diff-view of="now" id="after" width="300"></diff-view>
```

- `marks` is `words` unless you say otherwise: what went is struck on the
  before and what came is underlined on the after. `words, space` also shades
  padding, gaps and margins that changed, with how much, for a page about
  spacing. `none` leaves the view clean, when callouts beside it say the change.
- `marks="together"` puts old and new on the one copy: what went is struck where
  it was, and what came stands right after it. Things that were removed go back
  in their place, struck. For the later version, of HTML. It shows words, not
  sizes or colours: say those beside it.
- `marks="pen"` is the same, written on by hand: one ink, `--added`, and no boxes. For
  something to keep or to print, such as a recipe or a story, where the usual marks
  would look like software.
- `width` is how wide it is drawn. It is scaled, not laid out again.
- `crop=".price"` shows that part, with `pad` pixels round it. Give both sides
  the same crop and they come out the same size. Add `alone` to hide everything
  but the thing itself. `crop="40, 120, 300, 90"` shows an area instead: left,
  top, width and height, in the picture's own pixels or the page's.
- `height` shows no more than that much of a long one.
- `frame="none"` takes away the border and shadow, when they would look like
  part of the design.
- `against` compares it with a version of your choice, `none` with nothing.

## diff-callouts and diff-callout

A callout is words tied to a place by a line.

```html
<diff-callouts on="after"></diff-callouts>
```

Everything measured, one callout for each thing. Put it beside the view with
about 50 pixels between, to the right or the left, and each callout is level
with its place. Under or over a view they stay where you put them.

- `only=".card, .price"` and `except="..."` pick by selector.
- Past a dozen it tells them by thing instead, down the page: the title, the row
  of days, the button, each with all its values. You can rename one, or say why,
  with a `diff-callout` about it.
- `show="broke"` shows what the change did to the things around it instead.
  `component=".btn"` says what was changed on purpose. A `diff-callout` inside
  renames or explains what was found on the thing it is about. See below.
- `show="written"` shows only the callouts you put inside.
- 330 pixels wide or more leaves room for close-ups of changed shapes.
  `closeups="all"` or `"none"` says it outright.

To add words of your own, put a callout inside. The rest are still measured,
and nothing is said twice:

```html
<diff-callouts on="after">
  <diff-callout about=".price" name="A lower price">For each person, when you pay for the year.</diff-callout>
</diff-callouts>
```

- `about` is a selector in the version the view shows.
- **With words of your own, that is all it says**, and what was measured there is
  in the data under `notShown`. `show="all"` puts every value back above your
  words, `show="Radius, Padding"` some of them.
- **With only a `name`**, it is everything measured there, under your name for it.
  `show="Text"` keeps some of it and `show="none"` drops it.
- It has to be about something its view shows. `problems` says when it is not.
- It is set in the page's own type, a little larger for the name. Give the column
  a `font-size` to make all of it larger or smaller.
- `was=".tab-buy"` says where it was on the old one, and draws a line from there to
  where it is now. `was` alone means the same thing on the old one. The old view has
  to stand beside the new one, with 50 pixels or so between. On pictures, a change
  with two places far apart gets the line by itself, and `was="none"` takes it away.
  Up to five of them are easy to follow. `--move` is their colour.
- `closeup` puts a close-up with it.
- `codes`, on one callout or the whole column, writes each colour's code beside
  its swatch, for somebody who has to copy it.
- It can stand anywhere by itself with `on`, not only in a column.
- For a fact you worked out yourself, put
  `<diff-value from="7.1" to="4.6">Contrast</diff-value>` inside, or in any
  sentence. The data lists it under `notMeasured`: be sure of it.

## diff-closeup

One thing, before and after, enlarged. It can go anywhere, even between two
sentences.

```html
<diff-closeup about=".row" show="Padding" width="240"></diff-closeup>
```

With two versions on the page that is enough. With more, say `of="calm"`.
Space is shaded with its amount, and changed words are marked.

## diff-value

One measured change, in a line of text.

```html
<p>Every row has more room, <diff-value about=".row" show="Padding"></diff-value>.</p>
<p>The button says what it does: <diff-value about="button" show="Text"></diff-value>.</p>
```

It gives 12 → 17, two swatches for a colour (with their codes if you add
`codes`), or the words themselves, struck
and underlined. Use it instead of typing a number: it cannot be wrong.
`show="Text"` gives the whole line with its changes marked, and `show="Words"`
only the words that changed, for a sentence of your own. `show="Height"` and
`show="Width"` give how large anything is drawn, even where
nobody wrote that size down. When choosing between designs that is often what
one costs. It prints no unit and no name, so write those round it: "16 → 18 px
type".

## What a change broke

`show="broke"` reads both sides and finds, worst first:

| Kind | Means |
| --- | --- |
| `sideways` | It is wider than its window now |
| `cut` | Words no longer fit and are clipped or end in an ellipsis |
| `covers` | The component lies over words it did not touch |
| `faint` | Its words fell under 4.5 to 1 against what is behind them, or 3 to 1 for large ones |
| `wraps` | Its words take more lines |
| `fewer` | Rows grew, and fewer show in a box that clips or scrolls |
| `drops` | Something beside it moved to a line of its own |
| `uneven` | A box beside it, such as a field, was as tall as it and no longer is |
| `kept` | It is the component and nothing about it changed: a local style wins |

`kept` is a question, not a fault: ask whether it was meant to stay. `cut`
gives `tooLongBy` in pixels, for whoever fixes it.

`lines`, `rows` and `taller` are in the data and not drawn: other text that
wraps, rows that grew with room to spare, a page that got longer.

It sees one state. Hover, focus and open menus are not checked unless a version
is saved that way. A place with nothing found can still be ugly.

## The data

- `check`: a fact that changed inside the words, and words that became hard to
  read. Read it first.
- `sizes`: how large each version is.
- `notShown`: every change the page does not say anywhere, with its values.
  Read it for anything the reader needs or that nobody meant. What only follows
  from another change can stay there.
- `crowded`: where the page says a thing twice, or holds too much to follow.
- `problems`: callouts that touch or lie over a view, things off the page, a
  version wider than its window. Put these right.
- `broke`: for each view asked, whether it needs a look and what was found.
- `notMeasured`: values you wrote yourself.
- `comparisons`: the changes between each two versions, as `data.md` has them.
- `drawn`: how many views, callouts, lines and close-ups. A callout under
  a view gets a line only where it has a clear way to its thing.

A mistake in a tag stops the page and says every one that is wrong, with what
would work.

## Your own look

The kit's style comes first, so yours wins. These are the names it reads:

```css
:root {
  --paper: #fff; --ink: #18181b; --ink-2: #3f3f46; --ink-3: #71717a;
  --added: #0f766e; --removed: #b91c1c;      /* words */
  --shape: #7c5cff; --shape-ink: #4c1d95;    /* space, and its numbers */
  --leader: #cfcfd6; --dot: #8b8b95;         /* lines */
  --rule: #e4e4e7; --radius: 10px; --sans: system-ui;
}
```

`.note-title`, `.note-box` and `.note-say` are a callout's name, values and words.
The kit's own styles only reach inside its tags, so your classes can have any
name.
On a dark page set `--added` and `--removed` lighter, and look at the picture.
A project's `diff-theme.json` is used too.
