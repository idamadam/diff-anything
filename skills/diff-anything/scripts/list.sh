#!/bin/sh
# Draws what changed between two HTML files, or two pictures, and prints every
# difference as a short line with a letter: what to look at first, what it broke, and how
# to say what it means. annotate.sh then puts your words on the picture.
#
#   list.sh <before> <after> [--png diff.png] [--width 1200] [--labels "Before,After"]
#           [--side | --stack] [--fit 900] [--bands] [--close-ups auto|chosen|none]
#           [--theme diff-theme.json|none] [--scale 2]
#
# --width is how wide the HTML is laid out: about 1200 for a page made for a
# laptop, 390 for a phone, a part at its own width. --scale 2 is for screenshots
# with two dots to every pixel. Beside the picture it writes a page of the same
# name, diff.html, which annotate.sh draws again, and diff.small.png, the same
# picture at a quarter of the dots. For the exact data as JSON, use compare.sh.
set -eu
LC_ALL=C
export LC_ALL

here=$(cd "$(dirname "$0")" && pwd)
fail() { echo "$1" >&2; exit 1; }
usage() { fail 'Usage: list.sh <before> <after> [--png diff.png] [--width 1200] [--labels "Before,After"] [--side | --stack] [--fit 900] [--bands] [--close-ups auto|chosen|none] [--theme diff-theme.json|none] [--scale 2]'; }
absolute() { case "$1" in /*) printf '%s' "$1";; *) printf '%s' "$PWD/$1";; esac; }

before="" after="" png=diff.png width="" labels="Before,After" layout=auto fit="" bands="" closeups=auto theme="" scale=""
while [ $# -gt 0 ]; do
  case "$1" in
    --png|--out) [ $# -ge 2 ] || usage; png=$2; shift 2;;
    --width) [ $# -ge 2 ] || usage; case "$2" in ''|*[!0-9]*) fail "--width takes a whole number of pixels, not \"$2\".";; esac; width=$2; shift 2;;
    --labels) [ $# -ge 2 ] || usage; labels=$2; shift 2;;
    --fit) [ $# -ge 2 ] || usage; fit=$2; shift 2;;
    --close-ups) [ $# -ge 2 ] || usage; closeups=$2; shift 2;;
    --theme) [ $# -ge 2 ] || usage; theme=$2; shift 2;;
    --scale) [ $# -ge 2 ] || usage; scale=$2; shift 2;;
    --side) layout=side; shift;;
    --stack) layout=stack; shift;;
    --bands) bands=yes; shift;;
    --*) fail "Unknown option $1.";;
    *) if [ -z "$before" ]; then before=$1; elif [ -z "$after" ]; then after=$1; else usage; fi; shift;;
  esac
done
[ -n "$after" ] || usage
for file in "$before" "$after"; do [ -f "$file" ] || fail "No such file: $file"; done
before=$(absolute "$before") after=$(absolute "$after")
case "$png" in *.png) ;; *) fail "--png should end in .png, not \"$png\".";; esac
png=$(absolute "$png"); base=${png%.png}; page="$base.html"
[ -d "$(dirname "$png")" ] || fail "No such folder: $(dirname "$png")"
for file in "$png" "$page" "$base.small.png"; do if [ "$file" = "$before" ] || [ "$file" = "$after" ]; then fail "That would write over one of the two files. Choose another --png."; fi; done
# Only a page of our own is written over.
[ ! -e "$page" ] || grep -q '^<script type="text/plain" id="diff-anything-words">$' "$page" || fail "$page is something else, and would be written over. Choose another --png."

picture() { case "$(printf '%s' "$1" | tr 'A-Z' 'a-z')" in *.png|*.jpg|*.jpeg|*.webp|*.gif) return 0;; esac; return 1; }
pictures="" note=""
if picture "$before" && picture "$after"; then pictures=yes
elif picture "$before" || picture "$after"; then fail "One of these is a picture and the other is a page. Give two of a kind."; fi

work=$(mktemp -d "${TMPDIR:-/tmp}/diff-anything.XXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir "$work/out"
if [ -n "$pictures" ]; then
  sh "$here/read-pictures.sh" "$before" "$after" --out "$work/changes.json" ${scale:+--scale "$scale"} > /dev/null
  safe() { printf '%s' "$1" | sed 's/&/\&amp;/g; s/"/\&quot;/g; s/</\&lt;/g'; }
  # page.sh looks for a src by its name as it is written, so the two get plain names.
  cp "$before" "$work/before.${before##*.}"; cp "$after" "$work/after.${after##*.}"
  cat > "$work/page.html" <<PAGE
<diff-version id="was" src="$(safe "before.${before##*.}")"></diff-version>
<diff-version id="now" from="was" src="$(safe "after.${after##*.}")" changes="changes.json"></diff-version>
<style>
body { box-sizing: border-box; margin: 0; padding: 32px; background: var(--paper); color: var(--ink); font: 400 12.5px/19px var(--sans) }
header { max-width: 760px; margin: 0 0 26px } h1 { margin: 0; font: var(--title, 600 21px/27px var(--sans)); letter-spacing: -.014em } header p { margin: 6px 0 0; font-size: 14px; line-height: 21px; color: var(--ink-2) }
main { display: grid; gap: 24px; align-items: start } figure { margin: 0 } figcaption { margin: 0 0 10px; font-weight: 500; font-size: 12px; line-height: 16px; color: var(--ink-3) } diff-callouts { margin: 26px 0 0 24px }
</style>
<main></main>
PAGE
  sh "$here/page.sh" "$work/page.html" --out "$work/made.html" ${theme:+--theme "$theme"} > /dev/null
  at=$(grep -n -x '<script type="application/json" id="diff-anything-result"></script>' "$work/made.html" | tail -n 1 | cut -d: -f1); at=$((at - 1))
else
  if [ -z "$width" ]; then
    # The width the page gives itself, where it says one.
    width=$(tr '\n\r\t' '   ' < "$after" | grep -o -E '(^|[} ,>])(html|body)[^{}<]*\{[^}]*' | grep -o -E '[{; ]width *: *[0-9]{3,4}px' | tail -n 1 | tr -cd '0-9' || true)
    if [ -z "$width" ]; then width=640; note="Laid out 640 wide, as no --width was given. If it is made for a laptop, run this again with --width 1200; for a phone, --width 390."; fi
  fi
  set -- "$before" "$after" --out "$work/made.html" --width "$width" --labels "$labels" --close-ups "$closeups"
  [ -z "$fit" ] || set -- "$@" --fit "$fit"
  [ "$layout" = auto ] || set -- "$@" "--$layout"
  [ -z "$bands" ] || set -- "$@" --bands
  [ -z "$theme" ] || set -- "$@" --theme "$theme"
  sh "$here/compare.sh" "$@" > /dev/null
  at=$(grep -n -x '<script type="application/json" id="diff-anything-settings">' "$work/made.html" | tail -n 1 | cut -d: -f1)
  at=$(awk -v from="$at" 'NR > from && $0 == "</script>" { print NR; exit }' "$work/made.html")
fi

# The page, with what annotate.sh needs to draw it again and the script that says what is on it.
quoted() { case "$1" in *[!A-Za-z0-9/._+@%,~-]*) printf "'"; printf '%s' "$1" | sed "s/'/'\\\\''/g"; printf "'";; *) printf '%s' "$1";; esac; }
{
  head -n "$at" "$work/made.html"
  echo '<script type="text/plain" id="diff-anything-words">'
  printf 'how=sh %s\npicture=%s\nsmall=%s\nbefore=%s\nafter=%s\nsum=%s\nlabels=%s\nlayout=%s\nnote=%s\n' \
    "$(quoted "$here/annotate.sh")" "$png" "$base.small.png" "$before" "$after" "$(cat "$before" "$after" | cksum)" "$labels" "$layout" "$note" | sed 's|</|<\\/|g'
  [ -z "$pictures" ] || echo 'pictures=yes'
  echo '</script>'
  printf '<script type="application/json" id="diff-anything-state">\nnull\n</script>\n<script type="text/plain" id="diff-anything-heard">\n</script>\n<script type="text/plain" id="diff-anything-said"></script>\n'
  echo '<script>'; cat "$here/../reach.js" "$here/../words.js"; echo '</script>'
  tail -n +"$((at + 1))" "$work/made.html"
} > "$page"
DIFF_ANYTHING_SAID="$work/out" sh "$here/screenshot.sh" "$page" --png "$png"
[ ! -f "$work/out/small.png" ] || cp "$work/out/small.png" "$base.small.png"
# What was measured stays in the page, for the letters to mean the same when words come in.
at=$(grep -n -x '<script type="application/json" id="diff-anything-state">' "$page" | tail -n 1 | cut -d: -f1)
if [ -s "$work/out/state" ]; then { head -n "$at" "$page"; sed '/^$/d' "$work/out/state"; tail -n +"$((at + 2))" "$page"; } > "$work/kept.html"; cat "$work/kept.html" > "$page"; fi
sed '$ { /^$/d; }' "$work/out/said"
