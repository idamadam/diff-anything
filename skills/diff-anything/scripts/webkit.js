// Reads a compare page's result and saves its picture with the WebKit that
// ships with macOS, for a Mac with no Chrome. Run by screenshot.sh; nothing to
// install. No window is shown.
//
//   osascript -l JavaScript webkit.js <file URL> <width> <result.json> [picture.png] [small.png]
//
// Writes the page's result to result.json and prints one line:
// "<state> <width>x<height> <missing>", the three things the page leaves on
// its <html> element. The picture is not saved when a note names a change
// that is not in the comparison.
ObjC.import('AppKit'); ObjC.import('WebKit'); ObjC.import('Foundation');
function run(argv) {
  const url = argv[0], width = Number(argv[1]), resultFile = argv[2], picture = argv[3];
  $.NSApplication.sharedApplication;
  const spin = (seconds) => $.NSRunLoop.currentRunLoop.runUntilDate($.NSDate.dateWithTimeIntervalSinceNow(seconds));
  // The same window the page is read in with Chrome.
  const first = $.NSMakeRect(0, 0, width * 2 + 388, 900);
  const win = $.NSWindow.alloc.initWithContentRectStyleMaskBackingDefer(first, 0, 2, false);
  const view = $.WebView.alloc.initWithFrameFrameNameGroupName(first, $(), $());
  win.setContentView(view);
  view.mainFrame.loadRequest($.NSURLRequest.requestWithURL($.NSURL.URLWithString(url)));
  const read = (script) => ObjC.unwrap(view.stringByEvaluatingJavaScriptFromString(script)) || '';
  const data = (name) => read('document.documentElement.dataset.' + name + ' || ""');
  let state = '';
  for (let tick = 0; tick < 400 && !/^(ready|failed|empty|unheard)$/.test(state); tick++) { spin(0.1); state = data('diffAnything'); }
  const result = read('document.getElementById("diff-anything-result") ? document.getElementById("diff-anything-result").textContent : ""');
  $(result).writeToFileAtomicallyEncodingError(resultFile, true, $.NSUTF8StringEncoding, null);
  // What a page made by list.sh has to say, and what it keeps for annotate.sh.
  for (const name of ['said', 'state']) {
    const text = read('document.getElementById("diff-anything-' + name + '") ? document.getElementById("diff-anything-' + name + '").textContent : ""');
    if (text) $(text).writeToFileAtomicallyEncodingError(resultFile + '.' + name, true, $.NSUTF8StringEncoding, null);
  }
  if (state !== 'ready') return state || 'unfinished';
  const missing = data('diffAnythingMissing');
  // A page from before the size was put on <html> still has it in its result.
  let size = data('diffAnythingPage');
  if (!size) { const page = JSON.parse(result).page; size = page.width + 'x' + page.height; }
  if (picture && !missing) {
    const [wide, high] = size.split('x').map(Number);
    const page = $.NSMakeRect(0, 0, wide, high);
    win.setFrameDisplay(page, true);
    view.setFrame(page);
    spin(0.5);
    // Twice the page's size in pixels, as the Chrome picture is. The small one is for whoever only checks it.
    for (const [file, by] of [[picture, 2], [argv[4], 1]]) {
    if (!file) continue;
    const rep = $.NSBitmapImageRep.alloc.initWithBitmapDataPlanesPixelsWidePixelsHighBitsPerSampleSamplesPerPixelHasAlphaIsPlanarColorSpaceNameBytesPerRowBitsPerPixel(null, wide * by, high * by, 8, 4, true, false, $.NSCalibratedRGBColorSpace, 0, 0);
    rep.setSize($.NSMakeSize(wide, high));
    view.cacheDisplayInRectToBitmapImageRep(page, rep);
    rep.representationUsingTypeProperties($.NSBitmapImageFileTypePNG, $.NSDictionary.dictionary).writeToFileAtomically(file, true);
    }
  }
  return state + ' ' + size + ' ' + missing;
}
