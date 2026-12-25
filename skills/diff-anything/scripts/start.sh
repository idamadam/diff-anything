#!/bin/sh
# Writes a page to start from: both sides of every pair, marked, with a callout at each change that was
# measured. Then draws it and prints the data. The page is ordinary HTML with the parts in it, yours to edit.
#
#   start.sh <before> <after> [<before> <after> ...] [--out page.html] [--png page.png] [--width 400] [--scale 2] [--broke]
#
# A pair is two HTML files or two pictures. Two folders are every file with the same name in both. --width is the
# width the HTML is laid out at. --broke is for one change that reaches many places: the callouts then say what it
# did to each place, such as a label that is cut off now. --scale 2 is for screenshots with two dots to every pixel.
# Draw it again with page.sh after you edit it.
set -eu
LC_ALL=C
export LC_ALL

here=$(cd "$(dirname "$0")" && pwd)
fail() { echo "$1" >&2; exit 1; }
usage() { fail 'Usage: start.sh <before> <after> [<before> <after> ...] [--out page.html] [--png page.png] [--width 400] [--scale 2] [--broke]'; }
absolute() { case "$1" in /*) printf '%s' "$1";; *) printf '%s' "$PWD/$1";; esac; }

work=$(mktemp -d "${TMPDIR:-/tmp}/diff-anything.XXXXXX")
trap 'rm -rf "$work"' EXIT
out=page.html png="" scale="" width=400 broke="" force="" count=0
: > "$work/given"
while [ $# -gt 0 ]; do
  case "$1" in
    --out) [ $# -ge 2 ] || usage; out=$2; shift 2;;
    --png) [ $# -ge 2 ] || usage; png=$2; shift 2;;
    --width) [ $# -ge 2 ] || usage; case "$2" in ''|*[!0-9]*) fail "--width takes a whole number of pixels, not \"$2\".";; esac; width=$2; shift 2;;
    --scale) [ $# -ge 2 ] || usage; scale=$2; shift 2;;
    --broke) broke=yes; shift;;
    --force) force=yes; shift;;
    --*) fail "Unknown option $1.";;
    *) [ -e "$1" ] || fail "No such file: $1"; absolute "$1" >> "$work/given"; echo >> "$work/given"; count=$((count + 1)); shift;;
  esac
done
[ "$count" -ge 2 ] && [ $((count % 2)) -eq 0 ] || usage
# Somebody may have edited the last one.
[ ! -e "$out" ] || [ -n "$force" ] || fail "$out is there already. To draw it again: page.sh $out. To start over, add --force or another --out."

# The pairs, one file to a line: a before, its after, the next before.
: > "$work/pairs"
while IFS= read -r before && IFS= read -r after; do
  if [ -d "$before" ] && [ -d "$after" ]; then
    for file in "$before"/*; do
      name=${file##*/}; case "$(printf '%s' "$name" | tr 'A-Z' 'a-z')" in *.html|*.htm|*.svg|*.png|*.jpg|*.jpeg|*.webp|*.gif) ;; *) continue;; esac
      [ -f "$after/$name" ] && printf '%s\n%s\n' "$file" "$after/$name" >> "$work/pairs" || echo "Only in $before, left out: $name" >&2
    done
  elif [ -d "$before" ] || [ -d "$after" ]; then fail "One of these is a folder and the other is not: $before, $after"
  else printf '%s\n%s\n' "$before" "$after" >> "$work/pairs"; fi
done < "$work/given"
pairs=$(($(wc -l < "$work/pairs") / 2)); [ "$pairs" -gt 0 ] || fail "No file is in both folders under the same name."

# A path the page can use: from beside it where that is possible.
folder=$(cd "$(dirname "$out")" && pwd)
near() { case "$1" in "$folder"/*) printf '%s' "${1#"$folder"/}";; *) printf '%s' "$1";; esac; }
safe() { printf '%s' "$1" | sed 's/&/\&amp;/g; s/"/\&quot;/g; s/</\&lt;/g'; }
show=""; [ -z "$broke" ] || show=' show="broke"'
if [ "$width" -le 480 ]; then drawn=$width; [ "$drawn" -le 330 ] || drawn=330; body=$((drawn * 2 + 510)); else drawn=700; body=1190; fi

number=0 unnamed=""
while IFS= read -r before && IFS= read -r after; do
  number=$((number + 1)); id=""; [ "$pairs" -eq 1 ] || id="-$number"
  name=${after##*/}; name=${name%.*}; list="" size=" width=\"$width\""
  case "$(printf '%s' "$after" | tr 'A-Z' 'a-z')" in *.png|*.jpg|*.jpeg|*.webp|*.gif)
    size=""; changes="$folder/changes$id.json"
    if [ ! -e "$changes" ] || [ -n "$force" ]; then sh "$here/read-pictures.sh" "$before" "$after" --out "$changes" ${scale:+--scale "$scale"} > /dev/null; fi
    list=" changes=\"changes$id.json\""; unnamed="$unnamed $changes"; show="$show closeups=\"none\"";;
  esac
  printf '<diff-version id="was%s" src="%s"%s></diff-version>\n<diff-version id="now%s" from="was%s" src="%s"%s%s></diff-version>\n' "$id" "$(safe "$(near "$before")")" "$size" "$id" "$id" "$(safe "$(near "$after")")" "$size" "$list" >> "$work/versions"
  {
    printf '<section>\n'; [ "$pairs" -eq 1 ] || printf '  <h2>%s</h2>\n' "$(safe "$name")"
    if [ "$drawn" -le 330 ]; then
      printf '  <diff-view of="was%s" width="%s"></diff-view>\n  <diff-view of="now%s" id="view%s" width="%s"></diff-view>\n' "$id" "$drawn" "$id" "$id" "$drawn"
      printf '  <diff-callouts on="view%s"%s>\n  </diff-callouts>\n' "$id" "$show"
    else
      printf '  <h3>After</h3>\n  <diff-view of="now%s" id="view%s" width="%s"></diff-view>\n  <diff-callouts on="view%s"%s>\n  </diff-callouts>\n' "$id" "$id" "$drawn" "$id" "$show"
      printf '  <h3>Before</h3>\n  <diff-view of="was%s" width="%s"></diff-view>\n' "$id" "$drawn"
    fi
    printf '</section>\n'
  } >> "$work/sections"
done < "$work/pairs"

if [ "$drawn" -le 330 ]; then columns="${drawn}px ${drawn}px 330px" heads='<p class="heads"><span>Before</span><span>After</span></p>'; else columns="${drawn}px 330px" heads=""; fi
{
  cat <<PAGE
<!--
  A page to start from. The marks and the lines are measured: keep them. Make the rest say what matters to the
  person who gets it.
  - Say what a change means: put its line from \`callouts\` in the data inside <diff-callouts>, with your own
    name and words. It takes the place of the measured one.
        <diff-callout about=".price" name="You pay less">From your first bill in March.</diff-callout>
  - Leave out what does not matter to them: except=".footer, .icon" on <diff-callouts>, or show="written" for only
    yours.
  - Give it a heading, and the colours and the type of the thing itself.
  Then draw it again: page.sh $(basename "$out") --png picture.png
-->
PAGE
  cat "$work/versions"
  cat <<PAGE
<style>
body { width: ${body}px; box-sizing: border-box; padding: 36px 40px; background: #fff; color: #1b1d22; font: 400 15px/22px system-ui, sans-serif }
section, .heads { display: grid; grid-template-columns: $columns; column-gap: 24px; row-gap: 12px; align-items: start; margin: 0 0 36px }  .heads { margin: 0 0 10px; color: #656d77 }
section > diff-callouts { margin-left: 24px }  h2, h3 { grid-column: 1 / -1; margin: 0; font-size: 17px; line-height: 24px }  h3 { font-size: 15px; font-weight: 400; color: #656d77 }
</style>
PAGE
  [ -z "$heads" ] || echo "$heads"
  cat "$work/sections"
} > "$out"

echo "$out" >&2
DIFF_ANYTHING_START=1; export DIFF_ANYTHING_START
if [ -n "$unnamed" ]; then
  echo "Name the changes in$unnamed, looking at the pictures: each has a hint. Drop what does not matter. Then draw it: page.sh $out --png picture.png" >&2
  if [ -n "$png" ]; then sh "$here/page.sh" "$out" --png "$png" > /dev/null && echo "$png has its hints for names until you name them." >&2 || true; fi
  for list in $unnamed; do cat "$list"; done; exit 0
fi
if [ -n "$png" ]; then sh "$here/page.sh" "$out" --png "$png"; else sh "$here/page.sh" "$out" --json; fi
