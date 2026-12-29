# Evals

What the skill promises, written as twelve principles, and how often it keeps
each one across many examples.

```
python3 dev/evals/run.py              # score every principle
python3 dev/evals/run.py --only rota  # only examples whose name has "rota"
python3 dev/evals/run.py --selftest   # plant a fault for each check, confirm it is caught
```

It writes `results/report.md`: one row a principle with how many examples
hold to it, then every example that does not, with its picture and the
reason. `results/` is not kept in Git. It takes about two minutes and needs
Chrome.

## What is here

| | |
| --- | --- |
| `principles/` | One file a principle: what it claims, why it matters, when it holds, which examples it is scored on, and what it does not cover. Start here. |
| `pieces/` | Base designs, each with a list of single edits (`edits.json`). An edit says in a sentence what it does, the text it changes in the piece, and what the picture should then show. Every piece × edit is one example, and what changed is known exactly because the edit made it. |
| `corpus/` | Real before and after pairs with several changes each: interfaces, a contract, a recipe, a calendar, charts. Nobody wrote down what changed in them, so only the principles that hold for any picture are scored on them (5, 7, 8 and 10, 11 on the ones that say which close-ups they expect, and 12 on the ones with a theme). |
| `probe.js` | Reads a finished picture: each annotation, where its line goes, which words are marked. It decides nothing. |
| `run.py` | Draws every example with the skill, reads it with the probe, and judges each principle. |
| `page.py` | Checks the parts one at a time on small pages with known answers: marks, callouts and their lines, values, close-ups, crops, what a change broke, what is left unsaid, mistakes. Draws every page in `cases/` too. |
| `said.py` | Runs `list.sh` and `annotate.sh` as an agent would: the list line for line, what the short lines may look like, what ends up on the picture, and what is said when something is wrong. |
| `by-eye.md` | Design decisions that no script checks. |

## Adding an example

Add an edit to a piece's `edits.json`:

```json
{ "name": "button-taller", "kind": "restyle one", "size": "clear",
  "does": "The button grows from 40 to 52 tall",
  "change": [[".btn{height:40px", ".btn{height:52px"]],
  "expect": [{ "is": "values", "css": "height", "from": "40", "to": "52" }] }
```

- `does` is the sentence the report shows.
- `change` is text to find in `piece.html` and what to put in its place.
  It must be found exactly once.
- `expect` is what the edit should put in the picture: `values` (a property
  and its two values), `reworded`, `added`, `removed`, `moved` or `says` (an
  annotation on that place whose text matches a pattern). For all but the first, `before` and `after` are selectors for the place, used only to
  find where it is on the page. Nothing is added to the piece itself.
  For `reworded`, `struck` and `fresh` list the words that should be struck
  on the before and marked new on the after (`[]` for none, `true` for
  "some, whichever the diff picks").
- `kind` and `size` decide which principles the example counts toward.
- `setup` changes the piece on both sides first, for an edit that needs a
  different starting point.

To add a piece, add a folder with `piece.html` and `edits.json`. To add a
real pair, add its two files to `corpus/` and a line to `corpus.json`.

## Reading a score

A score is examples that hold out of examples the principle applies to. An
example that could not be drawn counts for nothing, and is listed. A
principle with no examples says so.

When an example fails, look at its picture before changing anything: either
the skill is wrong or the check is. Do not loosen a check to make a score
go up.

The grid is small: four pieces, a form, a table, a plan card and a notice, where
six were first planned (a pricing card, a calendar, a chart and a contract are not built).
A score of 16 of 16 means the skill kept the principle on those sixteen,
not that it always will. Harder examples are how the scores become worth
more.

## Not here yet

- **A record of known failures.** Nothing stores which examples fail today,
  so a later run cannot tell a new failure from an old one by itself.
- **The reader test.** A fresh agent sees only the picture and says what
  changed; another marks that against what was edited. It is the only way
  to score "easy to read". Its briefs are in `dev/bench-*.md` and its pairs
  in `dev/bench/pairs/`.
- **An agent using the skill.** Whether an agent with only the skill picks
  the right options, writes good notes and splits a busy piece.
