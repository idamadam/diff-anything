# Diff Anything

**A visual diff skill for coding agents.** Ask Claude Code, Codex, Cursor or any other agent what changed, and get a before and after picture with every change marked and named.

![A pricing plan before and after. Changed words are marked on the card, and each change to spacing, corners, type and colour is named beside it](examples/plan.png)

## Install

```bash
npx skills add idamadam/diff-anything
```

This works with Claude Code, Codex, Cursor, Gemini CLI, GitHub Copilot and [many others](https://github.com/vercel-labs/skills/blob/main/docs/agents.md). There are [other ways to install](#other-ways-to-install) below.

Then ask for it in your own words:

> Show me what you changed on the pricing card as a before and after.

> Diff these two versions of the contract and flag anything that looks unintended.

> Make a before and after picture of this change for the pull request.

## What you get

A before and after, with every change found, measured and named. The two below, like the one at the top, are exactly as they come out, with nothing added.

![An email settings panel with a larger heading, roomier rows, darker hints and a switch that is now on](examples/alerts.png)

![A booking sheet with rounder time buttons further apart, a stronger selected time and a longer appointment](examples/booking.png)

Words are marked where they are. Changes to spacing and shape get a close-up, before on the left and after on the right.

## The primitives

Everything the skill draws is made from five small pieces. Here is one change seen through each of them.

Someone restyled a train ticket. Along the way, the deadline for free changes went from 6 pm to 6 am, without anyone meaning it to.

### Version

The thing at one moment. A diff needs two. It can have more: three design directions, or every screen a button is used on.

<img src="examples/primitives/version.png" width="620" alt="A train ticket card before and after a restyle">

### View

A version you can look at, with the words that changed marked on it. Show all of it, or crop to the part that matters.

<img src="examples/primitives/view.png" width="620" alt="The lower part of the new card, with the word am underlined in green">

### Callout

A note tied to a place by a line. The skill fills in what changed, with the old and new values. Your agent can add what it means, or ask.

<img src="examples/primitives/callout.png" width="620" alt="A line from the deadline to a note. It shows pm struck out and am underlined, and asks: did you mean to move this?">

### Close-up

One thing, before and after, large enough to judge. It also shows what the other pictures were too small to: the line got fainter.

<img src="examples/primitives/closeup.png" width="620" alt="The deadline enlarged, before above after. The new line is paler, and pm has become am">

### Value

A single change inside a sentence. It is measured, not typed, so the sentence can't get it wrong.

<img src="examples/primitives/value.png" width="620" alt="The ticket now says: free changes until 6 am the day before, with pm struck out">

## Why not let the agent make it from scratch?

It can, and it might look great. But every time, it has to work out again how to find what changed, how to draw it, and whether it missed something. It does that in the middle of the job you asked for.

The primitives are that thinking, done once. **They fix what should never vary, and leave open what should.**

| The primitives take care of | Your agent decides |
| --- | --- |
| Finding what changed by reading the page, not from memory | Which changes matter, and why |
| Exact old and new values | What to call things, and what to ask |
| Marks and values that are always written the same way | The layout, type and colour |
| Lines that don't cross, and notes that don't overlap | How much to show, and to whom |
| A list of whatever the page leaves out | Whether to tell you about it |

So your agent spends its effort on what you need to understand, not on drawing arrows. And because the pieces don't assume a layout, it can make pages we never thought of.

## What you can make with them

These all use the same five pieces. The skill comes with each one as a page to start from, and your agent can change it, or ignore it and make its own.

| To | It uses |
| --- | --- |
| Review a change | Two versions, two views, callouts |
| Choose between directions | A version and a view for each, and a table of values |
| See what a component change broke | Two versions of every place it's used, and callouts on what broke |
| Explain a change in writing | Values and close-ups between your sentences |

### Choose between directions

![Today's booking sheet beside two new directions. A table under them lines up what differs: the chosen time, the button, the spacing, the appointment and the height](examples/directions.png)

### Change a component, see what it broke

It finds labels that wrap or get cut short, things that drop a line, rows that no longer fit, and places that didn't take the change. Your agent can fix what it finds and run it again.

![A bigger button, then four places it broke: a German label is cut short, a checkout label wraps, a list shows three rows where it showed four, and a dialog button drops to its own line](examples/rollout.png)

### Explain it in writing

![A written note about an email settings panel, in a few sentences beside a picture of it, with measured values in the text](examples/written-note.png)

### Show only the new version

![The new pricing plan on deep blue, with every change named beside it and the old words struck through](examples/one-picture.png)

A page can leave things out, but not quietly. The skill always tells your agent which changes the page doesn't mention. It also points out what's easy to miss, like that 6 am, or text that got too faint to read.

## Add to a before and after

The skill knows what changed. Your agent knows why, and which part matters.

### Its own words and close-ups

It can add a headline, name things the way you do, group changes, ask about anything that looks wrong, and choose what to enlarge.

![The same pricing plan with a headline, a question about how the price is shown, and close-ups of the price and the button](examples/plan-notes.png)

### Your project's look

Add a [`diff-theme.json`](skills/diff-anything/references/theme.md) with your colours and typeface, or ask your agent to write one from your design tokens. Every picture after that uses it.

![The same picture on deep blue, set in the plan's own typeface](examples/plan-themed.png)

Neither can hide a change. What isn't enlarged is still named, and colours that can't be read or told apart are replaced.

## It isn't only for interfaces

If your agent can write it as HTML, it can diff it.

| A menu | A contract |
| --- | --- |
| ![A supper menu where toasted seeds became hazelnuts and the allergy line is gone](examples/menu.png) | ![A contract where notice goes from 30 days to 90 and fees are due for the whole term](examples/contract.png) |
| **A settings file** | **A boarding pass** |
| ![A settings file where a version bump also turns debug on and cuts the replicas](examples/config.png) | ![A boarding pass for a later flight, with a seat that went from 18A to 31E](examples/ticket.png) |

The HTML, notes and themes behind every picture are in [`examples/`](examples), with a few more.

## How it works

1. **Your agent writes the two versions as HTML.** For a piece of UI that is the thing itself. For anything else, it is whatever shows the thing best.
2. **The skill compares them element by element.** It reads the rendered page, not the pixels, so it can tell you a corner radius went from 8 to 14, and that a row moved because another was added above it.
3. **Your agent adds the meaning.** It names things the way you do, says why they changed, asks about anything that looks like a mistake, and picks what to show in a close-up.

You get a picture to share, a self-contained HTML page, and the changes as JSON so an agent can check its own work.

## What it finds

- **Words** added, removed or changed
- **Colour, type, borders, corners and shadows**, with exact before and after values
- **Spacing, size and position**
- **Things added, removed or moved**
- **State**, such as a toggle that is now on

## What it needs

- A Unix shell (macOS or Linux).
- For pictures: Chrome, Chromium, Edge or Brave. On a Mac with none of them, it uses the WebKit built into macOS.

There are no packages to install, and nothing you compare is uploaded. The before and after has been tested on a Mac with Chrome and WebKit, and in Chrome on Linux. Pages laid out from the primitives have only been tested in Chrome on Linux so far. Other browsers should work but are untested.

## What it can't do

- **Compare two screenshots or images.** It needs the elements, not the pixels.
- **Replace a code diff.** For source code, a text diff is the better tool.
- **Show a whole page at a glance.** It is at its best on one piece: a card, a message, a panel, a page of text.

## Other ways to install

**Claude Code plugin**

```bash
claude plugin marketplace add idamadam/diff-anything
claude plugin install diff-anything@diff-anything
```

**Codex plugin**

```bash
codex plugin marketplace add idamadam/diff-anything
```

Then install Diff Anything from `/plugins`.

**GitHub CLI**

```bash
gh skill install idamadam/diff-anything diff-anything
```

**By hand:** copy [`skills/diff-anything`](skills/diff-anything) into `~/.claude/skills/` for Claude Code, or `~/.agents/skills/` for Codex, Cursor and Gemini CLI.

## Credits

Made by [Idam Adam](https://idamadam.com). The diff engine comes from [Critter](https://critter.sh), a tool for browsing and comparing versions of a UI while you design with coding agents.

The typefaces in the examples are open source, from [Google Fonts](https://fonts.google.com): Schibsted Grotesk, Onest, Hanken Grotesk, Bricolage Grotesque, Libre Caslon, Geist, Source Serif, Dela Gothic One, Familjen Grotesk, Sofia Sans, Literata, Rethink Sans and Instrument Sans.

To change the skill, start with [`dev/README.md`](dev/README.md).

[MIT](LICENSE)
