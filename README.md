# Diff Anything

**A visual diff skill for coding agents.** Ask Claude Code, Codex, Cursor or any other agent what changed, and get a before and after picture with every change marked and named.

![A pricing card before and after, with the new price, plan details, button colour and corner radius each marked and named](examples/pricing.png)

## Install

```bash
npx skills add idamadam/diff-anything
```

This works with Claude Code, Codex, Cursor, Gemini CLI, GitHub Copilot and [many others](https://github.com/vercel-labs/skills/blob/main/docs/agents.md). There are [other ways to install](#other-ways-to-install) below.

Then ask for it in your own words:

> Show me what you changed on the pricing card as a before and after.

> Diff these two versions of the contract and flag anything that looks unintended.

> Make a before and after picture of this change for the pull request.

## You can diff anything

If your agent can write it as HTML, it can diff it. That covers a lot more than interfaces.

### A recipe

![A dal recipe scaled from four people to six, with the changed quantities, a swapped ingredient and a new step marked](examples/recipe.png)

### A seating plan

![An office seating plan, with two new starters, two people who moved desks and a new phone booth marked](examples/seating.png)

### A contract

![A termination clause with the changed notice periods and the added wording marked](examples/contract.png)

### A prompt

![Instructions for an AI model, with the vague wording struck out and the specific wording that replaced it marked](examples/prompt.png)

### A roadmap

![A product roadmap, with items that shipped, slipped a quarter, changed owner or were added marked](examples/roadmap.png)

### A message

![A chat message before and after a rewrite, with new wording, spacing and button colours marked](examples/message.png)

The HTML and notes behind every picture are in [`examples/`](examples).

## How it works

1. **Your agent writes the two versions as HTML.** For a piece of UI that is the thing itself. For anything else, it is whatever shows the thing best.
2. **The skill compares them element by element.** It reads the rendered page, not the pixels, so it can tell you a corner radius went from 8 to 14, and that a row moved because another was added above it.
3. **Your agent adds the meaning.** It names things the way you do, says why they changed, and asks about anything that looks like a mistake.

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

There are no packages to install, and nothing you compare is uploaded. It has been tested on a Mac with Chrome and WebKit; Linux and the other browsers should work but are untested.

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

To change the skill, start with [`dev/README.md`](dev/README.md).

[MIT](LICENSE)
