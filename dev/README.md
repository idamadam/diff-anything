# Changing the skill

Nothing in this folder is needed to use the skill. It is for changing it,
and it is the only part that needs Node.

## What is generated from what

| File | Made from | Rebuild with |
| --- | --- | --- |
| `../skills/diff-anything/diff-anything.js` (the engine) | The diff engine in the [Critter](https://critter.sh) CLI, plus the drawing layer in `draw.js` | `node dev/build-kit.mjs /path/to/critter/cli` |
| `../skills/diff-anything/compare-template.html` (the page) | `compare-page.html` with the engine and three shared files put inside it: `look.css` the styles, `parts.js` the callouts, close-ups and lines, `dress.js` the theme code | `node dev/build-template.mjs` |
| `../skills/diff-anything/kit.js` (the parts as tags) | `page.js` and `page.css`, the engine, the same shared files, and `effects.js`, which finds what a change broke, and `drawings.js`, which reads charts, maps, pictures and boards | `node dev/build-template.mjs` |

`words.js` (the list and the short lines) and `reach.js` (how a line gets to its
place on a picture somebody wrote on) are edited where they are, in the skill. `list.sh` puts
them into the page it makes. Agents read the wordings in `words.js`: change them only
with a new trial.

`diff-anything.js` is Critter's engine, not a copy written by hand, so do not
edit it by hand. After Critter's diff changes, run `build-kit.mjs`. It reads the
built CLI (`npm run build` there first), fails if the build is older than
the source, and rebuilds the template too.

The Critter CLI source is not public yet, so only its author can run
`build-kit.mjs`. Everything else here can be changed and rebuilt by anyone.

The drawing layer does not come from Critter. After editing `draw.js`, run
`node dev/build-draw.mjs`, which puts it into the engine file and rebuilds
the template. It needs nothing but Node.

The page's layout and wording live in `compare-page.html`. After editing
it, run `build-template.mjs`.

## Checking a change

What the skill is for is a better answer than no skill, so for a change to
`SKILL.md` give the same few jobs to an agent with the skill and one without it,
and let somebody who does not know which is which pick.

`python3 dev/evals/run.py` scores the comparison and `python3 dev/evals/page.py`
checks the parts and the reference cases. `python3 dev/evals/said.py` checks
`list.sh` and `annotate.sh`. See `evals/README.md`.

`node dev/bench.mjs <label>` renders the test pairs in `bench/pairs/` to
`bench/runs/<label>/`, which Git ignores. The `bench-*.md` files are the
briefs for the agents that read and grade those pictures.

`sh dev/check-lines.sh <compare.html>...` measures the lines on finished
pages and lists what is wrong with them: a line over words, two lines
crossing, two lines running together, a dot crowded by another line, a line
through another annotation's place, a line that points at the wrong thing. It needs Chrome. It reads the
picture as drawn and does not use the rule that placed the lines, so it is
the check to run after changing how lines are placed in `compare-page.html`.
