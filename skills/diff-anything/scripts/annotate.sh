#!/bin/sh
# Puts your words on a picture that list.sh drew, and says what is worth fixing.
#
#   annotate.sh <diff.png> [--out other.png] [--stack | --side | --auto] [--fit 900] <<'END'
#   # the whole change in one line
#   a c: short title | what is different for the person using it
#   b?: short title | what looks like a mistake, as a question
#   hide d
#   END
#
# The letters are the ones list.sh printed. A ? makes it a check, which stands
# out. "zoom a" enlarges a small change, "clear" forgets everything said before.
# A later call replaces only what it says about the letters it names. A notes
# file as compare.sh takes it works too, in place of lines.
set -eu
LC_ALL=C
export LC_ALL

here=$(cd "$(dirname "$0")" && pwd)
fail() { echo "$1" >&2; exit 1; }
usage() { fail "Usage: annotate.sh <diff.png> [--out other.png] [--stack | --side | --auto] [--fit 900] <<'END'
# the whole change in one line
a: short title | what it means
END"; }
absolute() { case "$1" in /*) printf '%s' "$1";; *) printf '%s' "$PWD/$1";; esac; }

png="" out="" layout="" fit=""
while [ $# -gt 0 ]; do
  case "$1" in
    --out|--png) [ $# -ge 2 ] || usage; out=$2; shift 2;;
    --fit) [ $# -ge 2 ] || usage; case "$2" in ''|*[!0-9]*) fail "--fit takes a whole number of pixels, not \"$2\".";; esac; fit=$2; shift 2;;
    --stack|--side|--auto) layout=${1#--}; shift;;
    --width) fail "The letters go with the width it was listed at. For another one, run list.sh again with --width.";;
    --*) fail "Unknown option $1.";;
    *) [ -z "$png" ] || usage; png=$1; shift;;
  esac
done
[ -n "$png" ] || usage
png=$(absolute "$png"); base=${png%.html}; base=${base%.png}; base=${base%.small}
page="$base.html"
if [ ! -f "$page" ] || ! grep -q '^<script type="text/plain" id="diff-anything-words">$' "$page"; then fail "$png was not drawn by list.sh, or the page beside it is gone. First run:
  sh $here/list.sh before.html after.html --width 1200 --png $base.png"; fi
[ -n "$out" ] || out="$base.png"
case "$out" in *.png) ;; *) fail "--out should end in .png, not \"$out\".";; esac
out=$(absolute "$out"); to=${out%.png}
[ -d "$(dirname "$out")" ] || fail "No such folder: $(dirname "$out")"

work=$(mktemp -d "${TMPDIR:-/tmp}/diff-anything.XXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir "$work/out"
# Where our own slots start: what is being compared may have some of the same name, further up.
slot() { grep -n -x "<script type=\"$1\" id=\"diff-anything-$2\">" "$page" | tail -n 1 | cut -d: -f1; }
words=$(slot text/plain words) state=$(slot application/json state) heard=$(slot text/plain heard)
kept() { sed -n "$words,${state}s/^$1=//p" "$page" | sed 's|<\\/|</|g' | head -n 1; }
before=$(kept before) after=$(kept after)
for file in "$out" "$to.html" "$to.small.png"; do if [ "$file" = "$before" ] || [ "$file" = "$after" ]; then fail "That would write over one of the two files. Choose another --out."; fi; done
if [ "$to" != "$base" ] && [ -e "$to.html" ] && ! grep -q '^<script type="text/plain" id="diff-anything-words">$' "$to.html"; then fail "$to.html is something else, and would be written over. Choose another --out."; fi
[ "$(sed -n "$((state + 1))p" "$page")" != null ] || fail "$base.png was not finished. Run list.sh again."
if [ ! -f "$before" ] || [ ! -f "$after" ] || [ "$(cat "$before" "$after" | cksum)" != "$(kept sum)" ]; then fail "The files have changed since this was listed, so the letters may mean something else now. Run list.sh again."; fi

if [ -t 0 ]; then : > "$work/heard"; else sed 's|</\([sS][cC][rR][iI][pP][tT]\)|<\\/\1|g' > "$work/heard"; [ ! -s "$work/heard" ] || echo >> "$work/heard"; fi
if [ ! -s "$work/heard" ] && [ -z "$layout$fit" ] && [ "$to" = "$base" ]; then usage; fi

# write <what came in> <what is kept>: the page again, with these in their places and the new look.
settings=$(slot application/json settings); [ -n "$settings" ] || settings=0
write() {
  awk -v settings="$settings" -v words="$words" -v layout="$layout" -v fit="$fit" -v state="$state" -v heard="$heard" -v said="$1" -v kept="$2" -v picture="$out" -v small="$to.small.png" '
    function put(file,   line) { while ((getline line < file) > 0) if (line != "") print line; close(file) }
    function whole(file,   line) { while ((getline line < file) > 0) print line; close(file) }
    NR > settings && NR < words && layout != "" && /^  "layout": / { print "  \"layout\": \"" layout "\","; next }
    NR > settings && NR < words && fit != "" && /^  "fit": / { print "  \"fit\": " fit ","; next }
    NR > words && NR < state && layout != "" && /^layout=/ { print "layout=" layout; next }
    NR > words && NR < state && /^picture=/ { print "picture=" picture; next }
    NR > words && NR < state && /^small=/ { print "small=" small; next }
    NR == state + 1 && kept != "" { put(kept); next }
    NR > heard && !over { if ($0 != "</script>") next; over = 1; if (said != "") whole(said) }
    { print }' "$page"
}
# The page is drawn where it stays, so that what it loads from beside it is found. When something is wrong with the
# words, it goes back to what it was.
cp "$page" "$work/was.html"
write "$work/heard" "" > "$work/next.html"
[ "$to" != "$base" ] && [ ! -e "$to.html" ] && fresh=yes || { fresh=""; [ "$to" = "$base" ] || cp "$to.html" "$work/other.html"; }
cat "$work/next.html" > "$to.html"
back() { if [ -n "$fresh" ]; then rm -f "$to.html"; elif [ "$to" = "$base" ]; then cat "$work/was.html" > "$to.html"; else cat "$work/other.html" > "$to.html"; fi; }
if ! DIFF_ANYTHING_SAID="$work/out" sh "$here/screenshot.sh" "$to.html" --png "$out"; then back; exit 1; fi
[ ! -f "$work/out/small.png" ] || cp "$work/out/small.png" "$to.small.png"
page="$work/next.html"
write "" "$work/out/state" > "$work/done.html"; cat "$work/done.html" > "$to.html"
sed '$ { /^$/d; }' "$work/out/said"
