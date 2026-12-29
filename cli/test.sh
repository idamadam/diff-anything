#!/bin/sh
# Runs the program as an agent would: what it prints, what it forgives, and what it says when something is wrong.
#   cli/test.sh [the program]
set -u
here=$(cd "$(dirname "$0")" && pwd)
program=${1:-$here/target/fast/diff-anything}
case "$program" in /*) ;; *) program=$PWD/$program;; esac
pair=$here/../dev/bench/pairs/subtle
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
cd "$work" || exit 2
mkdir .git
cp "$pair/before.html" "$pair/after.html" .
failed=0 passed=0
ok() { passed=$((passed + 1)); }
no() { failed=$((failed + 1)); echo "FAILED: $1"; sed 's/^/    /' out err; }
# check <name> <exit code> <words it must print>...   reads the words given from stdin
check() {
  name=$1 code=$2; shift 2; words=
  while [ "$1" != -- ]; do words="$words$1
"; shift; done; shift
  "$program" "$@" > out 2> err; got=$?
  [ $got = "$code" ] || { no "$name: exit $got, not $code"; return; }
  printf '%s' "$words" > words
  while IFS= read -r line; do grep -qF -- "$line" out err || { no "$name: did not say: $line"; return; }; done < words
  ok
}
say() { printf '%b' "$1" > said; shift; check "$@" < said; }
newer() { [ "$1" -nt "$2" ]; }

# Find and draw.
check "the list" 0 "6 differences. Picture: " -- before.html after.html --width 380
cat > want <<'END'
a  Border colour, on Input x3: #d0d5dd -> #e4e7ec
b  Form: gap 16px -> 18px
c  Label x3 ("Full name", "Work email", "Password"): weight 500 -> 600
d  Input: "you@example.com" -> "name@company.example.com"
e  Help x2 ("We'll send a confirmation link...", "Use a mix of letters, numbers..."): text colour #98a2b3 -> #858d9d
f  Button "Create account": height 40px -> 44px
END
if sed -n 2,7p out | cmp -s - want; then ok; else no "the list, line for line"; fi
if [ -s diff.png ] && [ -s diff.json ]; then ok; else no "a picture and what it was made from"; fi
check "no difference" 0 "No visible difference." -- before.html before.html --out same.png
check "json" 0 '"total": 10' ',"picture": "' ',"engine": "diff-anything"' -- before.html after.html --width 380 --json --out j.png
if grep -q pageFile out; then no "a page nobody asked for"; else ok; fi
check "json with a page" 0 ',"pageFile": "' -- before.html after.html --json --out=page.html
check "a page that is made" 0 '"total": 10' ',"picture": "' -- render page.html --png again.png
check "every option" 0 "Picture: " -- --side --bands --fit 1200 --close-ups none --labels "Old, New" --theme none before.html after.html --out all.png
check "help" 0 "annotate diff.png" -- --help

# Say what they mean. Each of these is one group with one title and one sentence.
for form in 'a: Soft | It fades' '[a]: Soft | It fades' 'A: Soft | It fades' '- a: Soft | It fades' '**a**: Soft | It fades' \
  'a: Soft — It fades' '```\na: Soft | It fades\n```' '\n\na : **Soft** | It fades\n\n' '1a: x\n' 'a, b: Soft | It fades' 'a and b: Soft | It fades'; do
  case "$form" in
    1a*) say "$form" "not a letter" 1 "line 1:" "Letters here: a to f." -- annotate diff.png;;
    *) say "$form" "form: $form" 0 "Soft: It fades (" "#d0d5dd -> #e4e7ec" -- annotate diff.png;;
  esac
done
say '# Easier to read\nb c f: Roomier | One step up.\na: They look switched off.\nhide d\n' "together" 0 "# Easier to read" "b c f  Roomier: One step up. (gap 16px -> 18px; weight 500 -> 600; height 40px -> 44px)" "a      Border colour, on Input x3: They look switched off. (#d0d5dd -> #e4e7ec)" "e      Help x2" -- annotate diff.png
if grep -q company out; then no "what was hidden is still there"; else ok; fi
say 'd: Only this' "the last one replaces the one before" 0 "d  Input: Only this" "a  Border colour, on Input x3: #d0d5dd" -- annotate diff.png
say '{"notes":[{"changes":["a"],"title":"T","say":"S"}]}' "json with letters" 0 "a  T: S" -- annotate diff.png
say '{"headline":"H","notes":[{"changes":[3,5],"title":"T","properties":["Border colour"],"say":"S"}],"rest":"hide"}' "a notes file as it always was" 0 "# H" "-  T: S" -- annotate diff.png
say 'a: T | S' "in one go" 0 "a  T: S" -- before.html after.html --width 380 --notes - --out once.png
echo 'a: T | S' > notes.txt
check "from a file" 0 "a  T: S" -- annotate diff.png --notes notes.txt

# What is wrong, and nothing drawn.
rm -f no.png
check "nothing given" 1 "none was given" -- 
check "one file" 1 "one was given" -- before.html
check "no such file" 1 "No such file: nope.html" -- before.html nope.html --out no.png
check "unknown option" 1 "Unknown option --wide." -- before.html after.html --wide 3 --out no.png
check "not a number" 1 '--width takes a whole number of pixels, not "wide".' -- before.html after.html --width wide --out no.png
check "a page and a picture" 1 "Give two of a kind" -- before.html diff.png --out no.png
check "over an input" 1 "write over" -- before.html after.html --out after.html
echo '{"mine":1}' > no.json
check "over somebody's file" 1 "is something else" -- before.html after.html --out no.png
if [ "$(cat no.json)" = '{"mine":1}' ]; then ok; else no "somebody's file was written over"; fi
rm no.json
say 'a: T\n\nk: T | S' "no such letter" 1 'line 3: there is no "k". Letters here: a to f.' -- before.html after.html --notes - --out no.png
if [ -e no.png ]; then no "a picture was drawn all the same"; else ok; fi
touch -r diff.png before-it
say 'a: T\na: U' "twice" 1 'line 2: "a" is on line 1 already' -- annotate diff.png
say '' "nothing said" 1 "There are no notes here" "a: title | what it means" -- annotate diff.png
say 'b Rounder corners | why' "no colon" 1 "b: Rounder corners | why" -- annotate diff.png
say '{"notes":[{"changes":[99]}]}' "no such number" 1 "not in this comparison: 99. Here they are 1 to 10." -- annotate diff.png
say '{"notes":[\n}' "broken json" 1 "line 2: this is not valid JSON" -- annotate diff.png
if newer diff.png before-it; then no "drawn again after a mistake"; else ok; fi
check "nothing to annotate" 1 "Draw it first:" -- annotate nowhere.png --notes notes.txt
echo '<p>More</p>' >> after.html
check "the files moved on" 1 "have changed since this was drawn" -- annotate diff.png --notes notes.txt
echo '{ "accent": ' > diff-theme.json
check "a broken theme that was found" 1 "diff-theme.json is not a theme" -- before.html after.html --out no.png
rm diff-theme.json
[ ! -d /proc/self/fd ] || check "cannot save" 2 "could not be saved" -- before.html after.html --out /proc/self/fd/x.png

# The files a page links to, the same ones inline.sh finds.
mkdir -p site/css site/img
printf 'p { color: red } @import "more.css" screen;' > site/css/a.css
printf 'b { background: url(../img/dot.svg) }' > site/css/more.css
printf '<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"/>' > site/img/dot.svg
echo secret > site/notes.txt
printf '%s\n' '<link rel="stylesheet" href="/site/css/a.css?v=2"><link rel="icon" href="gone.ico">' '<img src="img/dot.svg" alt=""><img src="notes.txt">' '<link href=gone.css rel=stylesheet media="print">' '<style>i{background:url( "gone.png" )} u{background:url(data:x)}</style><a href="/etc/passwd">x</a><SCRIPT>1</SCRIPT>' > site/page.html
"$program" site/page.html before.html --out linked.html > out 2> err
sh "$here/../skills/diff-anything/scripts/inline.sh" site/page.html 2> missing | sed 's|</SCRIPT|<\\/SCRIPT|' > inlined; echo >> inlined
if cmp -s err missing; then ok; else no "links that lead nowhere"; fi
sed -n '/id="diff-anything-before"/,/^<\/script>$/p' linked.html | sed '1d;$d' > put
if grep -q 'data:image/svg' put && cmp -s put inlined; then ok; else no "files put in the page"; diff put inlined | head; fi

echo "$passed passed, $failed failed"
[ "$failed" = 0 ]
