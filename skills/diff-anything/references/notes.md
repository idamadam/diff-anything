# Writing notes that land

Read this before writing a notes file for a real reviewer. `SKILL.md` has
the file's format; this is what to put in it and exactly what it shows and
hides.

What makes these land, from what readers got wrong without them:

- **Lead with the decision, not the property.** "The highlight moves from
  Active users to Monthly revenue" is the change. Two background swaps and
  six text colours are how it was done.
- **Speak in the terms of the thing.** "Owner column removed", "rows
  tightened", not "Cell ×7 removed", "padding 14 → 8".
- **Say the new state in one line when order or structure changed.**
  "Privacy now comes first, and Show when I'm online moved into it."
- **Give the gist of rewritten copy.** The marks show every word changed.
  They do not say that a vague message became three specific facts.
- **Join cause and effect.** "The promo is applied, so the total drops and
  the button now shows the amount."
- **Ask, do not assert, about intent you cannot see.** You know what changed.
  You often do not know why. "Was dropping guest access intended?" is
  honest; "Guest access was dropped to simplify the plan" is a guess.
- **A few notes, not one per change.** Two to four decisions and the
  questions. Leave the rest measured.
- **Past about eight annotations, group.** A restyle that touches everything
  gives a dozen measured annotations and a fan of long lines. One note over
  the changes that are one decision ("Corners", "Brand colour") is the way
  to bring that down.

Keeping it truthful:

- **Nothing measured is lost to a note.** With no `properties`, a note
  carries every measured value of its elements under your words. With
  `properties`, it speaks for those alone, and the other values on those
  elements keep a measured note of their own. Property names are the ones in
  `details`.
- Words that changed on a note's elements are not repeated under it. They
  are marked on the text in the picture.
- `values: false` leaves out the values your sentence already states. With
  `properties` it leaves out only those. Without `properties` it leaves out
  every value on those elements and the note says how many ("7 measured
  values not shown here"): use that for a part that was redrawn, like an
  illustration, where the values are noise.
- Changes you do not mention keep their measured note. `"rest": "hide"`
  drops every measured note. That hides real changes; say so wherever the
  picture goes.
- **Numbers come from a `--json` run of the same two files.** Changes are
  numbered in document order, and `--json` and `--png` read the page the
  same way, so the numbers agree. Change an input and they move. A number
  that is not in the comparison stops the run with an error and no picture.
- The HTML page opened on another screen can, rarely, measure a sub-pixel
  difference differently. If a note's change is missing there, the page
  drops that note and says so under the picture.
- Property names are matched without regard to case, and "colour" and
  "color" are the same.
- What you write is shown as written, next to measured values. Do not
  restate a value differently from the one measured.
- A `headline` and a `summary` need no numbers, so you can write those even
  when you cannot run the page to read the numbers.
