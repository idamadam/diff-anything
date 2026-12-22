# The engine in a page of your own

Read this when you want the diff inside your own page, not on the compare
page: marks drawn on live frames, or the comparison run from your own code.

Load `diff-anything.js` (inline it, or a `<script src>`). It sets one global:

```js
await Promise.all([DiffAnything.settle(winA), DiffAnything.settle(winB)]);

// One call: record both, diff, draw marks on both.
const result = DiffAnything.compare(winA, winB, { tags: true, bands: false });

// Or step by step.
const a = DiffAnything.record(winA);            // { records, elements, truncated }
const b = DiffAnything.record(winB);
const result = DiffAnything.diff(a, b, { width: winB.innerWidth, height: winB.innerHeight });
DiffAnything.draw(winA, result, "before", a, b, { tags: false, outlines: false });
DiffAnything.draw(winB, result, "after", b, a, { tags: false });
const notes = DiffAnything.notes(result, written); // written is optional: your notes file as an object.
// A number that is not in result throws; pass { missing: "report" } as a third
// argument to drop that note and get the numbers in result.missing instead.
DiffAnything.clear(winA);                        // remove the marks
```

- A "window" is anything with a `document` you can read: an iframe's
  `contentWindow` from the same origin, including a `srcdoc` iframe, or
  `window` itself.
- `settle` waits for load, fonts and layout. Record before that and you will
  compare half-rendered pages.
- `record` reads; it changes nothing. `records` is plain data and can be
  stored or sent somewhere; `elements` holds live references and cannot.
- `diff` needs only the two recordings, so a recording kept from earlier can
  be compared with one made now. Drawing word marks and spacing bands needs
  the live elements of both sides.
- Marks go in a layer with the id `critter-change-islands`. The recorder
  skips that layer, so recording again after drawing is safe.
- `draw` options: `tags` (default true) puts value chips on the
  piece; `outlines: false` keeps a side to word marks, what was added or
  removed and where moved things were; `bands` draws spacing bands;
  `words: "whole"` also marks every word of an added thing as added and of a
  removed thing as removed; `scale` is how much smaller than life the window
  is shown, so lines keep their weight.
- `DiffAnything.engine` has the engine's own `matchRecords` and
  `diffSemanticRecords`, if you want the raw regions.
- The annotations and their lines are laid out by the compare page, not by
  `draw`. In your own page, either let `draw` put the chips in place, or pass
  `tags: false` and place `result.notes` yourself. Each mark in the layer has
  `data-change` set to its `n`, so you can find where a note should point.
- `DiffAnything.palette` has the colours, if you draw a legend.
