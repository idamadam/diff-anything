#!/bin/sh
# Finds what changed between two pictures of the same thing, such as two
# screenshots, and writes the list a <diff-version changes="..."> takes.
#
#   read-pictures.sh <before.png> <after.png> [--out changes.json] [--scale 2]
#
# --scale 2 is for a screen with two dots to every pixel, so sizes come out as
# the ones in the code. Screenshots from a Mac say so themselves.
#
# It measures and leaves every name empty, with a hint of what it saw. Look at
# the pictures, fill the names in, and drop what does not matter: the page will
# not draw a change with no name. Needs a shell and a browser, as screenshot.sh
# does. Nothing is uploaded.
set -eu
LC_ALL=C
export LC_ALL

here=$(cd "$(dirname "$0")" && pwd)
fail() { echo "$1" >&2; exit 1; }
usage() { fail 'Usage: read-pictures.sh <before.png> <after.png> [--out changes.json] [--scale 2]'; }
before="" after="" out="" scale=""
while [ $# -gt 0 ]; do
  case "$1" in
    --scale) [ $# -ge 2 ] || usage; case "$2" in 1|2|3|4) scale=$2;; *) fail '--scale is 1, 2, 3 or 4.';; esac; shift 2;;
    --out) [ $# -ge 2 ] || usage; out=$2; shift 2;;
    --*) fail "Unknown option $1.";;
    *) if [ -z "$before" ]; then before=$1; elif [ -z "$after" ]; then after=$1; else usage; fi; shift;;
  esac
done
[ -n "$after" ] || usage
kind() {
  case "$(printf '%s' "$1" | tr 'A-Z' 'a-z')" in
    *.png) echo image/png;; *.jpg|*.jpeg) echo image/jpeg;; *.webp) echo image/webp;; *.gif) echo image/gif;;
    *) fail "$1 is not a picture this can read: png, jpg, webp or gif.";;
  esac
}
for file in "$before" "$after"; do [ -f "$file" ] || fail "No such file: $file"; kind "$file" >/dev/null; done

work=$(mktemp -d "${TMPDIR:-/tmp}/diff-anything.XXXXXX")
trap 'rm -rf "$work"' EXIT
{
  printf '<!doctype html><html lang="en" data-scale="%s">' "$scale"; echo '<head><meta charset="utf-8"></head><body>'
  printf '<img id="before" alt="" src="data:%s;base64,' "$(kind "$before")"; base64 < "$before" | tr -d '\r\n'; echo '">'
  printf '<img id="after" alt="" src="data:%s;base64,' "$(kind "$after")"; base64 < "$after" | tr -d '\r\n'; echo '">'
  echo '<script type="application/json" id="diff-anything-result"></script>'
  echo '<script>'; cat "$here/../read-pictures.js"; echo '</script></body></html>'
} > "$work/read.html"
sh "$here/screenshot.sh" "$work/read.html" > "$work/found" 2> "$work/error" || fail "$(sed 's/^The page could not compare: *//; s/^{ *"error": *"//; s/"[ ]*}$//; s/^ *//' "$work/error" | tr -d '\n' | sed 's/^{ *"error": *"//; s/" *}$//')"
sed '/^  ,"engine": /d; /^  ,"pageFile": /d' "$work/found" > "$work/list"
if [ -n "$out" ]; then cp "$work/list" "$out"; printf '%s\n' "$out"; else cat "$work/list"; fi
