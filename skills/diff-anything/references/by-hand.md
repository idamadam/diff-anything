# Doing it by hand, or in another shell

Read this when `scripts/compare.sh` or `scripts/screenshot.sh` cannot run
on the machine, or when you want the picture through your own browser tool.

The two scripts do two plain things: `compare.sh` fills a template and
`screenshot.sh` opens the result in a browser with no window. Where one of
them cannot run (no Unix shell, or no browser it can start), do that part
yourself with whatever the machine has. The result is the same page, the
same picture and the same data.

**1. Fill the template.** `compare-template.html` in this folder is the
compare page with two empty slots.

1. Copy it to where the page should go. Do not read the whole file.
   Everything you edit is in its first 35 lines; the rest is the engine.
2. In the copy, replace the line `PASTE THE BEFORE HTML HERE` with the
   before HTML and the line `PASTE THE AFTER HTML HERE` with the after HTML.
   A fragment or a whole page.
3. If the HTML you paste contains a closing script tag, write its `</` as
   `<\/`. Nothing else needs escaping: opening script tags, styles and quotes
   stay as they are. If you forget, the slot ends at that tag and the rest of
   what you pasted spills onto the compare page.
4. Optionally edit the settings block under the slots. Its keys are the
   script's options: `width`, `labels`, `fit` (`null` for the default),
   `layout` (`"auto"`, `"side"` or `"stack"`), `bands`, and `notes`, which
   takes the object a notes file holds.

The page works as soon as a browser opens it.

**2. Get the picture and the data out.** Pick by what the picture is for:

1. **A browser you can drive** (a browser tool, a preview pane, computer
   use). The first choice when the picture is for the person you are
   talking to, or for checking your own work: they see the page itself and
   so do you. Open the page and wait for
   `document.documentElement.dataset.diffAnything` to be `ready`. Read
   `window.diffAnythingResult` for the data. For the picture, read the page's
   size from `document.documentElement.dataset.diffAnythingPage`, set the
   browser's window or viewport to that size, load the page again and take
   a screenshot. Without that step a narrow pane cuts the picture off.
2. **`scripts/screenshot.sh`**, if the machine has a Unix shell. The first
   choice when you need a picture file, to attach to a pull request, a
   message or a document: it saves a sharp PNG at exactly the page's size.
3. **Chrome, Chromium, Edge or Brave from the command line**, where the
   script cannot run. Run it twice on the
   page's `file://` address. First to read the result:

   ```
   <browser> --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=2 --virtual-time-budget=8000 --window-size=<2 × width + 388>,900 --dump-dom <file URL>
   ```

   In what it prints, the `<html>` tag carries `data-diff-anything` (`ready`,
   `failed`, or `empty` for unfilled slots), `data-diff-anything-page` (the page's
   size, such as `862x505`) and `data-diff-anything-missing` (numbers a note named
   that are not in the comparison). The changes are the JSON inside
   `<script type="application/json" id="diff-anything-result">`. Then take
   the picture at the size the page reported:

   ```
   <browser> --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=2 --virtual-time-budget=8000 --window-size=<width>,<height> --screenshot=<picture.png> <file URL>
   ```

   Only Chrome on a Mac is tested. Edge takes the same flags and is on every
   Windows machine, but is untried here: look at the picture it gives.
4. **None of these.** Hand the person the HTML file. It is one self-contained file
   and opens with a double click. Say that it is a page to open, not a
   picture.

Notes that name changes by number need the numbers, and the numbers come
from the page once it has run. If you cannot run the page yourself, write
only a `headline` and a `summary` in `notes`: they need no numbers.
