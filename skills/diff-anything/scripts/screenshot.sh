#!/bin/sh
# Takes the picture of a compare page and prints the changes it found as JSON.
# Works on any compare page: one compare.sh made, or a copy of
# ../compare-template.html filled in by hand.
#
#   screenshot.sh <compare.html> [--png picture.png]
#
# It opens the page in a browser with no window: once to read the result the
# page leaves in itself, then to take the picture at the size the page
# reports. It uses Chrome, Chromium, Edge or Brave where one is installed
# (CHROME_PATH names another), and on a Mac with none of them, the WebKit that
# ships with macOS. DIFF_ANYTHING_ENGINE=webkit uses WebKit even where Chrome
# is. Only Chrome and WebKit are tried on a real machine; Edge and Brave take
# the same commands. Needs only a shell.
#
# DIFF_ANYTHING_SAID=<folder> is for list.sh and annotate.sh: what a page of theirs has to say goes there, with a
# picture at half the size, and the changes are not printed.
set -eu
LC_ALL=C
export LC_ALL

here=$(cd "$(dirname "$0")" && pwd)
fail() { echo "$1" >&2; exit 1; }
absolute() { case "$1" in /*) printf '%s' "$1";; *) printf '%s' "$PWD/$1";; esac; }

out="" png=""
while [ $# -gt 0 ]; do
  case "$1" in
    --png) [ $# -ge 2 ] || fail "--png takes a file name."; png=$2; shift 2;;
    --json) shift;;
    --*) fail "Unknown option $1.";;
    *) [ -z "$out" ] || fail "Usage: screenshot.sh <compare.html> [--png picture.png]"; out=$1; shift;;
  esac
done
[ -n "$out" ] || fail "Usage: screenshot.sh <compare.html> [--png picture.png]"
[ -f "$out" ] || fail "No such file: $out"
out=$(absolute "$out")

# How wide each side is rendered, from the page's own settings.
width=$(awk '/id="diff-anything-settings"/ { on = 1; next } on && /"width"/ { sub(/.*"width"[^0-9]*/, ""); sub(/[^0-9].*/, ""); print; exit } on && /<\/script>/ { exit }' "$out")
case "$width" in ''|*[!0-9]*) width=640;; esac

# The picture and the data need a browser that runs without a window: Chrome
# or one built on it where there is one, and on a Mac without, the WebKit that
# ships with macOS. DIFF_ANYTHING_ENGINE=webkit uses WebKit even where Chrome is.
# Only Chrome and WebKit are tried on a real machine; Edge and Brave take the
# same commands.
chrome=""
for candidate in "${CHROME_PATH-}" "${GOOGLE_CHROME_BIN-}" \
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" \
  "/Applications/Chromium.app/Contents/MacOS/Chromium" \
  "$HOME/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" \
  "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge" \
  "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser" \
  /usr/bin/google-chrome /usr/bin/google-chrome-stable /usr/bin/chromium /usr/bin/chromium-browser \
  /usr/bin/microsoft-edge /usr/bin/brave-browser; do
  if [ -n "$candidate" ] && [ -f "$candidate" ] && [ -x "$candidate" ]; then chrome=$candidate; break; fi
done
if [ -z "$chrome" ]; then
  for name in google-chrome google-chrome-stable chromium chromium-browser microsoft-edge brave-browser; do
    if command -v "$name" >/dev/null 2>&1; then chrome=$(command -v "$name"); break; fi
  done
fi
webkit=""
if [ -f "$here/webkit.js" ] && command -v osascript >/dev/null 2>&1; then webkit=yes; fi
if [ "${DIFF_ANYTHING_ENGINE-}" = webkit ]; then
  [ -n "$webkit" ] || fail "DIFF_ANYTHING_ENGINE=webkit needs macOS."
  chrome=""
fi
[ -n "$chrome" ] || [ -n "$webkit" ] || fail "The page is written to $out. No browser found that can run without a window (Chrome, Chromium, Edge, Brave, or macOS itself), so --json and --png are unavailable here. Set CHROME_PATH, or open the page in any browser you can drive and read window.diffAnythingResult."

url="file://$(printf '%s' "$out" | sed 's/%/%25/g; s/ /%20/g; s/#/%23/g; s/?/%3F/g')"
[ -z "$png" ] || png=$(absolute "$png")
work=$(mktemp -d "${TMPDIR:-/tmp}/diff-anything.XXXXXX")
trap 'rm -rf "$work"' EXIT

small=""
[ -z "${DIFF_ANYTHING_SAID-}" ] || small="$DIFF_ANYTHING_SAID/small.png"

# Either way the page is read first: its state, its size, any note it could
# not place, and its result. The picture is taken only if all is well.
engine=webkit
if [ -n "$chrome" ]; then
  engine=chrome
  headless() { "$chrome" --headless=new --disable-gpu --no-sandbox --hide-scrollbars --allow-file-access-from-files --force-device-scale-factor=2 --virtual-time-budget=8000 "$@" 2>/dev/null; }
  # Read at the density the picture is taken at, so both see the same changes.
  headless "--window-size=$((width * 2 + 268 + 120)),900" --dump-dom "$url" > "$work/dom" || true
  html=$(grep -o '<html[^>]*>' "$work/dom" | head -n 1)
  attribute() { printf '%s' "$html" | sed -n "s/.*$1=\"\([^\"]*\)\".*/\1/p"; }
  state=$(attribute data-diff-anything)
  size=$(attribute data-diff-anything-page)
  missing=$(attribute data-diff-anything-missing)
  slot() { awk -v tag="id=\"diff-anything-$1\">" '
    !on && /^<script type=/ && (at = index($0, tag)) { on = 1; $0 = substr($0, at + length(tag)) }
    on { if (index($0, "</script>")) { sub(/<\/script>.*/, ""); print; exit } print }
  ' "$work/dom"; }
  slot result | sed 's/&lt;/</g; s/&gt;/>/g; s/&amp;/\&/g' > "$work/result"
  if [ -n "${DIFF_ANYTHING_SAID-}" ]; then slot said > "$work/result.said"; slot state > "$work/result.state"; fi
else
  osascript -l JavaScript "$here/webkit.js" "$url" "$width" "$work/result" "$png" ${small:+"$small"} > "$work/state" 2> "$work/error" \
    || fail "macOS could not open the page without a window (this needs a logged-in desktop session): $(head -n 3 "$work/error")"
  read -r state size missing < "$work/state" || true
fi
if [ -n "${DIFF_ANYTHING_SAID-}" ]; then
  sed 's/&lt;/</g; s/&gt;/>/g; s/&amp;/\&/g' "$work/result.said" 2>/dev/null > "$DIFF_ANYTHING_SAID/said" || true
  cp "$work/result.state" "$DIFF_ANYTHING_SAID/state" 2>/dev/null || true
fi
case "$state" in
  ready) ;;
  unheard) fail "$(cat "$DIFF_ANYTHING_SAID/said")";;
  failed) fail "The page could not compare: $(cat "$work/result")";;
  empty) fail "The page's two slots are still empty: put the before and the after HTML in them first.";;
  *) fail "The page did not finish comparing.";;
esac
# A page from before the size was put on <html> still has it in its result.
[ -n "$size" ] || size=$(tr -d ' \n' < "$work/result" | sed -n 's/.*"page":{"width":\([0-9]*\),"height":\([0-9]*\)}.*/\1x\2/p')
[ -n "$size" ] || fail "The page did not say how big it is."
[ -z "$missing" ] || fail "The notes file names changes that are not in this comparison: $missing. Read the numbers from a --json run of these same two files."

if [ -n "$png" ]; then
  if [ -n "$chrome" ]; then headless "--window-size=${size%x*},${size#*x}" "--screenshot=$png" "$url" >/dev/null || true; fi
  [ -f "$png" ] || fail "The picture could not be saved to $png."
  # A model pays for a picture by its dots. This one has a quarter of them, and is the same picture.
  if [ -n "$small" ] && [ -n "$chrome" ]; then
    cp "$png" "$work/whole.png"; printf '<!doctype html><body style="margin:0"><img src="whole.png" style="display:block;width:%spx;height:%spx">' "${size%x*}" "${size#*x}" > "$work/small.html"
    headless --force-device-scale-factor=1 "--window-size=${size%x*},${size#*x}" "--screenshot=$small" "file://$work/small.html" >/dev/null || true
  fi
fi
[ -z "${DIFF_ANYTHING_SAID-}" ] || exit 0

# The result as the page wrote it, with where the page and the picture went.
path() { printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g'; }
sed '$ s/}[[:space:]]*$//' "$work/result"
[ -z "$png" ] || printf '  ,"picture": "%s"\n' "$(path "$png")"
printf '  ,"engine": "%s"\n' "$engine"
printf '  ,"pageFile": "%s"\n}\n' "$(path "$out")"
