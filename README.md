# Diff Anything

**Agents make a lot of changes. This makes them easy to read.**

Diff Anything is a skill for Claude Code, Codex, Cursor and other agents. Ask what changed, and you get a clear picture: every change marked, named and explained right where it happened.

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

When a restyle touches everything, it's grouped by the thing that changed, from the top of the page to the bottom. Nothing is left out.

![A pottery booking screen before and after. Ten callouts go down the page: the heading, the picture, the days, the times, the price and the button, each with its old and new values](examples/wheel.png)

![A booking sheet with rounder time buttons further apart, a stronger selected time and a longer appointment](examples/booking.png)

Words are marked where they are. Changes to spacing and shape get a close-up, before on the left and after on the right.

## Why it's made this way

An agent can change thirty things while you make a cup of tea. Then you have to understand all of them. The hard part isn't getting a list. It's holding the list in your head while you hunt for each change on the screen.

![The same four changes shown two ways. On the left, numbered dots with a list underneath. On the right, each note sits beside its change, joined by a line](examples/primitives/why.png)

Both sides say the same thing. The left makes you look up a number, find it, and come back, four times over. The right you just read. ([There's research behind this](https://doi.org/10.3389/feduc.2019.00086): people learn more when words sit close to the picture they explain.)

So every picture follows a few rules:

- **The note goes where the change is.** No numbers, no key, nothing to look up.
- **Every change is written the same way.** Old, then new. Learn it once and you can read all of them.
- **Each thing is said once.** Exact values stay, repetition goes.
- **It should be nice to look at.** You're more likely to read it.

### Couldn't an agent just do this from scratch?

It can, and a good one will find the same things. We gave the same three jobs to agents with and without the skill, once each, and both groups found every mistake we'd planted.

But without it, each agent invented its own way to show them, so every picture had to be learned from scratch. The building blocks handle what should be the same every time, and leave the rest to your agent.

| The same every time | Up to your agent |
| --- | --- |
| Notes joined to the change they're about | Which changes matter, and why |
| One way of marking words and writing values | What to call things, and what to ask |
| Old and new values read from the versions, not typed | The layout, type and colour |
| A list of the changes a page doesn't mention | How much to show |

## Five building blocks

Everything the skill makes is put together from five building blocks. In the code and the agent's instructions they're called primitives.

Here they are with one real kind of mistake. Someone restyled a train ticket, and along the way the deadline for free changes slipped from 6 pm to 6 am.

### Version

One state of the thing you're comparing: before, after, or design option B. Your agent adds one for each state, and the other four building blocks are how you see them. Can you spot the mistake?

<img src="examples/primitives/version.png" width="620" alt="A train ticket card before and after a restyle">

### View

A picture of one version, whole or cropped, with the words that changed marked on it. Use it to see where each change sits among everything around it.

<img src="examples/primitives/view.png" width="620" alt="The whole new ticket, with To, am and Show underlined in green">

### Callout

A note beside a view, joined by a line to the spot it's about. It gives the old and new, and your agent can add a comment or a question. Use it when a change needs explaining.

<img src="examples/primitives/callout.png" width="620" alt="A line from the deadline to a note. It shows pm struck out and am underlined, and asks: did you mean to move this?">

### Close-up

The same small part, before and after, enlarged and put together. Use it when a difference is easy to miss at normal size. Here, the text also got fainter.

<img src="examples/primitives/closeup.png" width="620" alt="The deadline enlarged, before above after. The new line is paler, and pm has become am">

### Value

The old and new wording, number or colour, set inside a sentence or a table. It's read from the versions, not typed by your agent. Use it to explain a change in writing.

<img src="examples/primitives/value.png" width="620" alt="The deadline for free changes is now 6 am, the day before, with pm struck out">

## What you can make with them

The skill comes with a page to start from for each of these. Your agent can use it, change it, or make its own.

| To | It uses |
| --- | --- |
| Review a change | Two versions, two views and callouts |
| Choose between directions | A version and a view for each, and a table of values |
| See what a component change broke | A before and after version of every place it's used, with callouts on what broke |
| Explain a change in writing | Values inside your sentences, and a close-up where words aren't enough |
| Show someone what changed | One view with old and new together, and callouts that say what it means for them |

### Choose between directions

![Today's booking sheet beside two new directions. A table under them lines up what differs: the chosen time, the button, the spacing, the appointment and the height](examples/directions.png)

### Change a component, see what it broke

It finds labels that wrap or get cut short, things that drop a line, rows that no longer fit, and places that didn't take the change. Your agent can fix what it finds and run it again.

![A bigger button, then four places it broke: a German label is cut short, a checkout label wraps, a list shows three rows where it showed four, and a dialog button drops to its own line](examples/rollout.png)

### Explain it in writing

![A written note about an email settings panel, in a few sentences beside a picture of it, with measured values in the text](examples/written-note.png)

### Tell someone who wasn't there

Someone rebalanced a card game, and the players still have the old cards. So the old and new are shown together, on the card itself:

![Four playing cards with old values struck out and new ones beside them, under the words: grab a pen and fix yours to match](examples/cards.png)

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

If your agent can write it as HTML, the skill can diff it.

| A menu | A contract |
| --- | --- |
| ![A supper menu where toasted seeds became hazelnuts and the allergy line is gone](examples/menu.png) | ![A contract where notice goes from 30 days to 90 and fees are due for the whole term](examples/contract.png) |
| **A settings file** | **A boarding pass** |
| ![A settings file where a version bump also turns debug on and cuts the replicas](examples/config.png) | ![A boarding pass for a later flight, with a seat that went from 18A to 31E](examples/ticket.png) |

And if your agent can get two pictures of it, the skill can diff that too: screenshots, a 3D part, a map, a tune. Give it the pictures and ask what changed.

A swimming app, from two screenshots. The marks are the ones it uses for HTML:

![Two screenshots of a swimming app. The share button is gone, the tide moved to 7.15, there is 20 px more space above the conditions, a new row for bluebottles, and the save button went from red to blue](examples/pictures/pool.png)

A coat hook, before and after someone asked for a stronger one. A script compared the two 3D files, and the skill drew what it found:

![A coat hook on blue. The arm went from 6 mm to 9 mm thick, there is a new 5 mm rib under it, and the bottom screw hole is 6 mm lower, so it won't line up with the hole in the wall](examples/pictures/hook.png)

A tune, as written and as played:

![Twinkle Twinkle as blocks on a grid. The fifth note was one key too high, the ninth came late, and the twelfth was skipped](examples/pictures/tune.png)

For two screenshots, the skill finds the changes itself and your agent names them. For anything else, your agent measures with a script and gives the skill a [short list of what changed](skills/diff-anything/references/pictures.md). The skill can't check those numbers, so it says on the picture where they came from.

The files behind every picture are in [`examples/`](examples), with a few more.

## How it works

1. **Your agent writes the two versions as HTML.** For a piece of UI that is the thing itself. For anything else, it is whatever shows the thing best.
2. **The skill compares them element by element.** It reads the rendered page, not the pixels, so it can tell you a corner radius went from 8 to 14, and that a row moved because another was added above it. Two pictures have no elements to read, so there it works from a list of changes.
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

There are no packages to install, and nothing you compare is uploaded. The before and after has been tested on a Mac with Chrome and WebKit, and in Chrome on Linux. Pages laid out from the building blocks, anything made from pictures, and loading linked styles and fonts have only been tested in Chrome on Linux so far. Other browsers should work but are untested.

## What it can't do

- **Read a screenshot as well as the page itself.** From pictures it finds what moved, came, went or changed colour, and which words are different. It can't tell you what they say or a font size, and squashed copies from a chat app hide small changes and make up others. If you have the HTML, use that.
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
