# The rollout sheet

Read this when a shared component, a token or a style used in many places
changed.

## Getting the places

One HTML file a place, the same file name in two folders. What is in it is up
to you, as long as both sides are made the same way.

- **Storybook or another workshop.** Build it before and after the change. Open
  each story that uses the component in the browser you have, and save its
  markup with its styles inlined. Every state and size is already there.
- **An app you can run.** Open the screens that use the component on the old
  version and on the new one, and save them the same way.
- **By hand.** Search the code for the component and write a small page for the
  hardest uses, with the project's real styles. Quicker, and good enough to
  find most faults. Say that is what you did.

If only a style changed, keep the markup the same on both sides and swap the
stylesheet. The sheet is most exact then. Pictures and stylesheets with a
relative address are looked for beside the file.

## What it looks for

Needs a look, worst first:

| Found | Means |
| --- | --- |
| Scrolls sideways | The place is now wider than its own width |
| Cut short | Words no longer fit their box and are clipped or end in an ellipsis |
| Covers | The component now lies over words it did not touch |
| Harder to read | Its words fell under 4.5 to 1 against what is behind them, or 3 to 1 for large ones |
| Wraps | Its words take more lines |
| Fewer fit | Rows grew, and fewer show in a box that clips or scrolls |
| Drops | Something beside it moved to a line of its own |
| Same as before | It is the component and nothing about it changed: a local style wins |

It is drawn like the compare page: the component before and after with its
values, then a row for each of these with a line to the fault and what it was
and is now, such as Lines 1 → 2. A `diff-theme.json` dresses it the same way.

Said, and probably fine: other text that takes more lines, rows that grew
with room to spare, a page that got taller.

The first row gives the values most of them share. Above it is how many take all
of the change, some of it, or none. "Some of it" is often a size or a variant
with values of its own. Whether it should have followed is for you or the
person to say.

## The notes file

```json
{
  "headline": "A bigger, rounder button",
  "summary": "For touch targets.",
  "places": {
    "account-german": { "name": "Account, in German", "width": 300 },
    "checkout-bar": { "width": 320, "say": "Shorten the label?" },
    "settings": { "fine": "Two lines are fine here." }
  }
}
```

- A place is named by its file name without `.html`. Its title is `name`, else
  the page's `<title>`.
- `width` and `height` are the window it is rendered in. The height matters only
  for a place that is as tall as its window.
- `say` adds a sentence. `fine` moves the place down to "Probably fine". What
  was found there is still written under it: neither can hide a finding.
- Leave out `headline` and the sheet writes a plain one.

## What it does not see

- Hover, focus, open menus or anything that needs a click, unless a place is
  saved in that state.
- Whether it still looks good. A place with nothing found can be ugly.
- Words inside pictures, canvas or a closed shadow root.
- Places nobody gave it. Say how many you chose and how.

About twenty places is comfortable. For more, make a sheet for each area.
