#!/bin/sh
# Makes the rollout page: one change to a component, and every place it lands.
# Two folders of HTML, before and after, with the same file names in both: a
# file for each place. Needs only a shell.
#
#   rollout.sh <before folder> <after folder> [--out rollout.html] [--width 400]
#              [--component ".btn"] [--notes notes.json]
#              [--theme diff-theme.json|none] [--json] [--png picture.png]
set -eu
LC_ALL=C
export LC_ALL

here=$(cd "$(dirname "$0")" && pwd)
template="$here/../rollout-template.html"

usage() {
  echo 'Usage: rollout.sh <before folder> <after folder> [--out rollout.html] [--width 400] [--component ".btn"] [--notes notes.json] [--theme diff-theme.json|none] [--json] [--png picture.png]' >&2
  exit 1
}
fail() { echo "$1" >&2; exit 1; }
absolute() { case "$1" in /*) printf '%s' "$1";; *) printf '%s' "$PWD/$1";; esac; }

out=rollout.html width=400 component="" notes="" theme="" json="" png="" before="" after=""
while [ $# -gt 0 ]; do
  case "$1" in
    --out) [ $# -ge 2 ] || usage; out=$2; shift 2;;
    --width) [ $# -ge 2 ] || usage; case "$2" in ''|*[!0-9]*) fail "--width takes a whole number of pixels, not \"$2\".";; esac; width=$2; shift 2;;
    --component) [ $# -ge 2 ] || usage; component=$2; shift 2;;
    --notes) [ $# -ge 2 ] || usage; notes=$2; shift 2;;
    --theme) [ $# -ge 2 ] || usage; theme=$2; shift 2;;
    --json) json=yes; shift;;
    --png) [ $# -ge 2 ] || usage; png=$2; shift 2;;
    --*) fail "Unknown option $1.";;
    *) if [ -z "$before" ]; then before=$1; elif [ -z "$after" ]; then after=$1; else usage; fi; shift;;
  esac
done
[ -n "$before" ] && [ -n "$after" ] || usage
[ -d "$before" ] || fail "No such folder: $before"
[ -d "$after" ] || fail "No such folder: $after"
[ -z "$notes" ] || [ -f "$notes" ] || fail "No such file: $notes"
[ -f "$template" ] || fail "The template page is missing: $template"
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

line() { grep -n -x "$1" "$template" | head -n 1 | cut -d: -f1; }
at_places=$(line 'PASTE THE PLACES HERE')
at_settings=$(line '<script type="application/json" id="diff-anything-settings">')
[ -n "$at_places" ] && [ -n "$at_settings" ] || fail "The template page is not as expected: $template"
end_settings=$(awk -v from="$at_settings" 'NR > from && $0 == "</script>" { print NR; exit }' "$template")
slot() { sed 's|</\([sS][cC][rR][iI][pP][tT]\)|<\\/\1|g' "$1"; echo; }
text() { printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g; s|</|<\\/|g'; }
url() { printf 'file://%s/' "$(cd "$1" && pwd)" | sed 's/%/%25/g; s/ /%20/g; s/#/%23/g; s/?/%3F/g; s/"/%22/g'; }

out=$(absolute "$out")
{
  head -n $((at_places - 1)) "$template"
  for file in "$before"/*.html; do
    [ -f "$file" ] || continue
    name=$(basename "$file")
    if [ ! -f "$after/$name" ]; then echo "Only in $before, so left out: $name" >&2; continue; fi
    case "$name" in *[!A-Za-z0-9._\ -]*) echo "Left out, its name has characters other than letters, digits, spaces, . _ -: $name" >&2; continue;; esac
    for side in before after; do
      if [ "$side" = before ]; then folder=$before; else folder=$after; fi
      printf '<script type="text/plain" data-place="%s" data-side="%s" data-base="%s">\n' "${name%.html}" "$side" "$(url "$folder")"
      slot "$folder/$name"
      echo '</script>'
    done
  done
  sed -n "$((at_places + 1)),${at_settings}p" "$template"
  echo "{"
  echo "  \"width\": $width,"
  if [ -n "$component" ]; then echo "  \"component\": \"$(text "$component")\","; else echo '  "component": null,'; fi
  printf '  "theme": '
  if [ -n "$theme" ]; then sed 's|</|<\\/|g' "$theme"; echo ","; else echo "null,"; fi
  printf '  "notes": '
  if [ -n "$notes" ]; then sed 's|</|<\\/|g' "$notes"; echo; else echo "null"; fi
  echo "}"
  tail -n +"$end_settings" "$template"
} > "$out"
for file in "$after"/*.html; do
  [ -f "$file" ] || continue
  [ -f "$before/$(basename "$file")" ] || echo "Only in $after, so left out: $(basename "$file")" >&2
done
grep -q '^<script type="text/plain" data-place=' "$out" || fail "No .html file has the same name in both folders."

if [ -z "$json" ] && [ -z "$png" ]; then printf '%s\n' "$out"; exit 0; fi
if [ -n "$png" ]; then exec sh "$here/screenshot.sh" "$out" --png "$png"; fi
exec sh "$here/screenshot.sh" "$out"
