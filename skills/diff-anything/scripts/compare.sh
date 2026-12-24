#!/bin/sh
# Makes the compare page from two HTML files. With --png or --json it then
# runs screenshot.sh on that page, to save the picture and print the changes
# as data. Needs only a shell: no Node, no packages.
#
#   compare.sh <before.html> <after.html> [--out compare.html] [--width 640]
#              [--labels "Before,After"] [--notes notes.json]
#              [--side | --stack] [--fit 900] [--bands] [--close-ups auto|chosen|none]
#              [--theme diff-theme.json|none] [--json] [--png picture.png]
#
# What it does, for doing the same by hand or in another shell: copies
# ../compare-template.html and puts the two files in its two slots and the
# options in its settings block.
set -eu
LC_ALL=C
export LC_ALL

here=$(cd "$(dirname "$0")" && pwd)
template="$here/../compare-template.html"

usage() {
  echo 'Usage: compare.sh <before.html> <after.html> [--out compare.html] [--width 640] [--labels "Before,After"] [--notes notes.json] [--side | --stack] [--fit 900] [--bands] [--close-ups auto|chosen|none] [--theme diff-theme.json|none] [--json] [--png picture.png]' >&2
  exit 1
}
fail() { echo "$1" >&2; exit 1; }
number() { case "$2" in ''|*[!0-9]*) fail "$1 takes a whole number of pixels, not \"$2\".";; esac; }
absolute() { case "$1" in /*) printf '%s' "$1";; *) printf '%s' "$PWD/$1";; esac; }

out=compare.html width=640 labels="Before,After" notes="" layout=auto fit=null
bands=false closeups=auto theme="" json="" png="" before="" after=""
while [ $# -gt 0 ]; do
  case "$1" in
    --out) [ $# -ge 2 ] || usage; out=$2; shift 2;;
    --width) [ $# -ge 2 ] || usage; number --width "$2"; width=$2; shift 2;;
    --labels) [ $# -ge 2 ] || usage; labels=$2; shift 2;;
    --notes) [ $# -ge 2 ] || usage; notes=$2; shift 2;;
    --fit) [ $# -ge 2 ] || usage; number --fit "$2"; fit=$2; shift 2;;
    --side) layout=side; shift;;
    --stack) layout=stack; shift;;
    --bands) bands=true; shift;;
    --close-ups) [ $# -ge 2 ] || usage; closeups=$2; shift 2
      case "$closeups" in auto|chosen|none) ;; *) fail "--close-ups takes auto, chosen or none, not \"$closeups\".";; esac;;
    --theme) [ $# -ge 2 ] || usage; theme=$2; shift 2;;
    --json) json=yes; shift;;
    --png) [ $# -ge 2 ] || usage; png=$2; shift 2;;
    --*) fail "Unknown option $1.";;
    *) if [ -z "$before" ]; then before=$1; elif [ -z "$after" ]; then after=$1; else usage; fi; shift;;
  esac
done
[ -n "$before" ] && [ -n "$after" ] || usage
[ -f "$before" ] || fail "No such file: $before"
[ -f "$after" ] || fail "No such file: $after"
[ -z "$notes" ] || [ -f "$notes" ] || fail "No such file: $notes"
# The project's own look: diff-theme.json here or in a folder above, as far up as the top of the repository.
if [ -z "$theme" ]; then
  folder=$PWD
  while :; do
    if [ -f "$folder/diff-theme.json" ]; then theme="$folder/diff-theme.json"; break; fi
    if [ -e "$folder/.git" ] || [ "$folder" = / ] || [ "$folder" = "${HOME:-/}" ]; then break; fi
    folder=$(dirname "$folder")
  done
elif [ "$theme" = none ]; then theme=""
else [ -f "$theme" ] || fail "No such file: $theme"
fi
[ -f "$template" ] || fail "The template page is missing: $template"
[ "$width" -ge 120 ] || width=120

# Where the slots and the settings are in the template.
line() { grep -n -x "$1" "$template" | head -n 1 | cut -d: -f1; }
at_before=$(line 'PASTE THE BEFORE HTML HERE')
at_after=$(line 'PASTE THE AFTER HTML HERE')
at_settings=$(line '<script type="application/json" id="diff-anything-settings">')
[ -n "$at_before" ] && [ -n "$at_after" ] && [ -n "$at_settings" ] || fail "The template page is not as expected: $template"
end_settings=$(awk -v from="$at_settings" 'NR > from && $0 == "</script>" { print NR; exit }' "$template")

# A slot is a <script> element, so the one thing that must not appear in it is
# a closing script tag. The page turns "<\/script" back into "</script".
slot() { sh "$here/inline.sh" "$1" | sed 's|</\([sS][cC][rR][iI][pP][tT]\)|<\\/\1|g'; echo; }
text() { printf '%s' "$1" | sed 's/^ *//; s/ *$//; s/\\/\\\\/g; s/"/\\"/g; s|</|<\\/|g'; }
first=${labels%%,*}
case "$labels" in *,*) rest=${labels#*,}; second=${rest%%,*};; *) second="";; esac

out=$(absolute "$out")
{
  head -n $((at_before - 1)) "$template"
  slot "$before"
  sed -n "$((at_before + 1)),$((at_after - 1))p" "$template"
  slot "$after"
  sed -n "$((at_after + 1)),${at_settings}p" "$template"
  echo "{"
  echo "  \"width\": $width,"
  echo "  \"labels\": [\"$(text "$first")\", \"$(text "$second")\"],"
  echo "  \"fit\": $fit,"
  echo "  \"layout\": \"$layout\","
  echo "  \"bands\": $bands,"
  echo "  \"closeUps\": \"$closeups\","
  printf '  "theme": '
  if [ -n "$theme" ]; then sed 's|</|<\\/|g' "$theme"; echo ","; else echo "null,"; fi
  printf '  "notes": '
  if [ -n "$notes" ]; then sed 's|</|<\\/|g' "$notes"; echo; else echo "null"; fi
  echo "}"
  tail -n +"$end_settings" "$template"
} > "$out"

if [ -z "$json" ] && [ -z "$png" ]; then
  printf '%s\n' "$out"
  exit 0
fi

# The picture and the data are screenshot.sh's job.
if [ -n "$png" ]; then exec sh "$here/screenshot.sh" "$out" --png "$png"; fi
exec sh "$here/screenshot.sh" "$out"
