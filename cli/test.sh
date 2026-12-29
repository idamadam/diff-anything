#!/bin/sh
# Runs the program as an agent would: what it prints, what it forgives, and what it says when something is wrong.
#   cli/test.sh [the program]
set -u
here=$(cd "$(dirname "$0")" && pwd)
program=${1:-$here/target/fast/diff-anything}
case "$program" in /*) ;; *) program=$PWD/$program;; esac
pair=$here/../dev/bench/pairs/subtle
work=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$work"' EXIT
cd "$work" || exit 2
mkdir .git
cp "$pair/before.html" "$pair/after.html" .
failed=0 passed=0 kept=
# What the program made of somebody's words is not printed, so it is read from where it is kept.
understood() { kept=diff.state.json; say "$@"; kept=; }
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
  while IFS= read -r line; do grep -qF -- "$line" out err $kept || { no "$name: did not say: $line"; return; }; done < words
  ok
}
say() { printf '%b' "$1" > said; shift; check "$@" < said; }
newer() { [ "$1" -nt "$2" ]; }

# Find and draw.
check "the list" 0 '6 differences on "Create your account". Picture, without your words yet: ' "diff-anything annotate " "b c: short title | what is different" "a?: short title | what looks like a loss" -- before.html after.html --width 380
cat > want <<'END'
a  Border colour on Input: light grey #d0d5dd -> light grey #e4e7ec (lighter)
     ! the edge is fainter: contrast on white 1.5 -> 1.2 (3 is the minimum for a field or button edge)
b  Form "Create your account Free...": gap 16px -> 18px
c  Label x3 ("Full name", "Work email", "Password") (all 3 like it): weight 500 -> 600
d  Input, beside "Work email": "you@example.com" -> "name@company.example.com"
e  Help x2 ("We'll send a confirmation...", "Use a mix of letters...") (all 2 like it): text colour grey #98a2b3 -> grey #858d9d (darker)
f  Button "Create account": height 40px -> 44px
END
if sed -n 3,9p out | cmp -s - want; then ok; else no "the list, line for line"; fi
if [ -s diff.png ] && [ -s diff.state.json ]; then ok; else no "a picture and what it was made from"; fi
cp diff.png plain.png
check "no difference" 0 "No visible difference." -- before.html before.html --out same.png
check "json" 0 '"total": 10' ',"picture": "' ',"engine": "diff-anything"' -- before.html after.html --width 380 --json --out j.png
if grep -q pageFile out; then no "a page nobody asked for"; else ok; fi
check "json with a page" 0 ',"pageFile": "' -- before.html after.html --json --html page.html --out j.png
check "the page, through page" 0 '"total": 10' ',"picture": "' -- page page.html --png again.png
check "the page, through render" 0 '"total": 10' -- render page.html --png again2.png
if cmp -s again.png j.png && cmp -s again.png again2.png; then ok; else no "a page gives the picture it was made for"; fi
check "the page as --out" 0 "yet: $work/old.png" -- before.html after.html --out old.html
[ -s old.html ] && ok || no "the page as --out"
check "every option" 0 "without your words yet: " -- --side --bands --fit 1200 --close-ups none --labels "Old, New" --theme none before.html after.html --out all.png
for part in "" more page pictures; do check "help $part" 0 "diff-anything" -- --help $part; done
check "nothing given" 0 "Two steps:" --
if "$program" --help more | grep -q "probe\|render\|read-pictures"; then no "what is not for agents is in the help"; else ok; fi

# Say what they mean. Each of these is one annotation with one title and one sentence.
for form in 'a: Soft | It fades' '[a]: Soft | It fades' 'A: Soft | It fades' '- a: Soft | It fades' '**a**: Soft | It fades' \
  'a: Soft — It fades' '```\na: Soft | It fades\n```' '\n\na : **Soft** | It fades\n\n' 'a: Soft | It\nfades' 'a, b: Soft | It fades' 'a and b: Soft | It fades' 'a - b: Soft | It fades'; do
  understood "clear\n$form" "form: $form" 0 '"title":"Soft"' '"say":"It fades"' "(values only: " -- annotate diff.png
done
say 'clear\n# Easier to read\nb c f: More room | Bolder labels.\nhide d\n' "together" 0 \
  "  added by the tool: ? Border colour | The edge is fainter: contrast on white 1.5 -> 1.2 (3 is the minimum for a field or button edge). Was this intended?" "(values only: e)" "(left off: d. Tell the person.)" "a: you said nothing about its !" -- annotate diff.png
say 'a?: Field borders | Do they still read as fields?' "a fix is one line" 0 "  (kept from before: the headline, b c f)" "(left off: d." "Done." -- annotate diff.png
if cmp -s diff.png plain.png; then no "a check is on the picture"; else ok; fi
say '' "redrawn another way" 0 "Done." -- annotate diff.png --stack
say 'c: Bolder | Is it?' "a question is a check" 0 "(c asks something, so it is drawn as a check)" -- annotate diff.png
say 'clear a c b\nhide a' "clear some" 0 "(kept from before: the headline, f)" "(left off: d a." -- annotate diff.png
understood '{"notes":[{"changes":["a"],"title":"T","say":"S?","check":true}]}' "json with letters" 0 '"say":"S?"' '"check":true'  -- annotate diff.png
say '{"headline":"H","notes":[{"changes":[3,5],"title":"T","properties":["Border colour"],"say":"S"}],"rest":"hide"}' "a notes file as it always was" 0 "(left off: " -- annotate diff.png
say '4: Name | One element\nzoom f' "by number" 0 "Drawn: " -- annotate diff.png
say 'a: T | S' "in one go" 0 "Drawn: " -- before.html after.html --width 380 --notes - --out once.png
echo 'a: T | S' > notes.txt
check "said twice" 0 "  (kept from before: " -- annotate diff.png --notes notes.txt
echo 'b: From a file | S' > notes.txt
kept=diff.state.json; check "from a file" 0 '"title":"From a file"' -- annotate diff.png --notes notes.txt
kept=
say 'a: T | S' "json after words" 0 '"written": true' -- annotate diff.png --json

understood 'clear\nc: bolder labels | all three\n?a: Edge | Too faint?' "a check with its mark in front" 0 '"title":"Bolder labels"' '"say":"Too faint?"' -- annotate diff.png
say '# x\na: Edge' "annotated somewhere else" 0 "Drawn: $work/other.png" "$work/other.small.png" -- annotate diff.png --out other.png
[ -s other.small.png ] && ok || no "a small copy"

# Annotations that would run into each other get room.
wide=$here/../dev/bench/pairs/nav-header
check "a wide piece" 0 "without your words yet: " -- "$wide/before.html" "$wide/after.html" --width 1000 --out wide.png
if grep -q "run into each other" out; then no "annotations run into each other"; else ok; fi
say '# Shorter menu, heading on two lines\nb: Docs moved\nf?: Heading | Two lines now?' "a wide piece with words" 0 "Done." -- annotate wide.png --html wide.html
if grep -q "note-rows .note-row > .prop" wide.html; then ok; else no "long values were not given room"; fi

# Only on a picture somebody wrote on does a line go on over it, to what it is about. As data it is as it was.
check "nobody wrote on it" 0 "without your words yet: " -- "$wide/before.html" "$wide/after.html" --width 1000 --out bare.png --html bare.html
say '{"notes":[{"changes":[2],"title":"T"}]}' "notes with --json" 0 '"written": true' -- "$wide/before.html" "$wide/after.html" --width 1000 --out data.png --html data.html --notes - --json
if grep -q "path.reached" wide.html && ! grep -q "path.reached" bare.html data.html; then ok; else no "lines go on only where somebody wrote"; fi

# One element with two notes has its values once: where its letter is.
say '# T\n3: By number\nc: By letter' "two notes on one element" 0 "Drawn: " -- annotate wide.png --html twice.html
if grep -q '"once"' twice.html; then ok; else no "values are given once"; fi

# A long page of text: what changed has the words round it and its heading, and the same change is said once.
for side in before after; do
  { echo '<style>body{font:15px serif}</style><h1>Terms</h1>'
  for part in 1 2 3 4; do echo "<h2>Part $part</h2>"; for line in 1 2 3 4 5 6 7 8 9 10 11 12; do
    echo "<p>Clause $part.$line. The supplier keeps a record of all work under this part, in a form that the customer can read, and gives a copy of it when it is asked for.</p>"
  done
  days=30; [ $side = after ] && days=45
  echo "<h2>Paying for part $part</h2><p>An undisputed invoice is paid within $days days of the date on which it is received.</p>"
  done; } > long-$side.html
done
check "a long page" 0 '4 differences on "Terms"' 'a b c d  Paragraph x4, the same in each: "30" -> "45"' 'c in "Paying for part 3", now: ' 'invoice is paid within 45 days of the date' -- long-before.html long-after.html --out long.png

# Saved under the name that was asked for.
check "no name given" 0 "diff-anything annotate $work/diff.png --out THE-FILE-YOU-WERE-ASKED-FOR.png" -- before.html after.html
check "a name given" 0 "diff-anything annotate $work/named.png <<" -- before.html after.html --out named.png
say 'a: T | S' "under another name" 0 "Drawn: $work/asked.png" -- annotate named.png --out asked.png
if [ -s asked.png ] && [ -s asked.state.json ] && [ -s named.png ]; then ok; else no "under another name"; fi
say 'a: T | S' "the name that stands for one" 1 "Put the name of the file" -- annotate named.png --out THE-FILE-YOU-WERE-ASKED-FOR.png

echo mine > taken.small.png
check "somebody's own small picture" 1 "Choose another --out" -- before.html after.html --out taken.png
if [ "$(cat taken.small.png)" = mine ]; then ok; else no "somebody's own small picture: written over"; fi

# A short page: a changed word has its sentence, also where the word is in bold.
for days in 14 30; do echo "<p>You may cancel within <b>$days</b> days of paying.</p><p>Bring it back by $days pm, or pay.</p>" > say-$days.html; done
check "words round a word" 0 "You may cancel within [14 -> 30] days of paying." '"Bring it back by 14 pm, or pay." -> "Bring it back by 30 pm, or pay."' -- say-14.html say-30.html --out say.png


# Two pictures: where things are, and names from whoever looks.
check "two pictures" 0 " px from the left and " "give each a title" -- "$here/../dev/pictures/spacing-before.png" "$here/../dev/pictures/spacing-now.png" --out p.png
check "the same picture" 0 "No visible difference." -- plain.png plain.png --out same.png
say '# Moved\na?: The form | Is it lower?' "pictures with words" 0 "Drawn: " -- annotate p.png
say 'a: It is a good deal lower on the page than it was before.' "pictures need titles" 1 "a: needs a title." -- annotate p.png

# What is wrong, and nothing drawn.
rm -f no.png
check "one file" 1 "Give two HTML files" -- before.html
check "no such file" 1 "No such file: nope.html" -- before.html nope.html --out no.png
check "unknown option" 1 "There is no option --wide. See diff-anything --help." -- before.html after.html --wide 3 --out no.png
check "not a number" 1 '--width takes a whole number of pixels, not "wide".' -- before.html after.html --width wide --out no.png
check "a page and a picture" 1 "Give two of a kind" -- before.html diff.png --out no.png
cp after.html after.keep
check "over an input" 1 "write over" -- before.html after.html --out after.html
if cmp -s after.html after.keep; then ok; else no "an input was written over"; fi
echo '{"mine":1}' > no.state.json
check "over somebody's file" 1 "is something else" -- before.html after.html --out no.png
if [ "$(cat no.state.json)" = '{"mine":1}' ]; then ok; else no "somebody's file was written over"; fi
rm no.state.json
say 'a: T\n\nk: T | S' "no such letter" 1 'line 3: there is no "k". The differences here are a to f.' -- before.html after.html --notes - --out no.png
if [ -e no.png ]; then no "a picture was drawn all the same"; else ok; fi
touch -r diff.png before-it
say '' "nothing said" 1 "Nothing to draw. Send lines on stdin" -- annotate diff.png
say 'Rounder corners all over' "no letter" 1 'names no difference. Start it with the letters it is about:' "a: Rounder corners all over" -- annotate diff.png
say '{"notes":[{"changes":[99]}]}' "no such number" 1 'note 1: there is no "99".' -- annotate diff.png
say '{"notes":[\n}' "broken json" 1 "The JSON does not parse: " "line 2" -- annotate diff.png
if newer diff.png before-it; then no "drawn again after a mistake"; else ok; fi
check "nothing to annotate" 1 "was not drawn by diff-anything. First run:" -- annotate nowhere.png --notes notes.txt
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
# Some Macs come with an awk that the script fails in. Then what it should give is written out here.
if grep -q 'could not be put in' missing; then
  echo "The skill's own inline.sh failed on this machine, so there is nothing to compare with:"; head -5 missing | cut -c1-300
  printf 'Not found, so not shown: gone.css\nNot found, so not shown: gone.png\n' > missing
  dot="data:image/svg+xml;base64,$(base64 < site/img/dot.svg | tr -d '\r\n')"
  printf '%s\n' "<style>p { color: red } @media screen {b { background: url($dot) }}</style><link rel=\"icon\" href=\"gone.ico\">" "<img src=\"$dot\" alt=\"\"><img src=\"notes.txt\">" '<style media="print"></style>' '<style>i{background:url( "gone.png" )} u{background:url(data:x)}</style><a href="/etc/passwd">x</a><SCRIPT>1<\/SCRIPT>' > inlined; echo >> inlined
fi
if cmp -s err missing; then ok; else no "links that lead nowhere"; fi
sed -n '/id="diff-anything-before"/,/^<\/script>$/p' linked.html | sed '1d;$d' > put
if grep -q 'data:image/svg' put && cmp -s put inlined; then ok; else no "files put in the page"; diff put inlined | head; fi

# A picture that could not be loaded is as big as what its alt says, as in Chrome.
printf '<!doctype html><style>body{margin:10px;font:16px/1.4 Arial}img{width:120px;height:80px}</style><p><img src="gone.png" alt="Logo"></p><p><img src="gone.png" alt=""></p>' > gone.html
echo 'JSON.stringify([...document.querySelectorAll("img")].map((one) => one.getBoundingClientRect()).map((box) => [box.width < 80, Math.round(box.height)]))' > gone.js
if [ "$("$program" probe gone.html gone.js 640)" = '[[true,22],[false,80]]' ]; then ok; else no "a picture that is not there"; fi

# Script that cuts words in the middle of an emoji leaves half a letter.
printf 'document.body.textContent = "ab\\u{1F4E3}".slice(0, 3); String(document.body.textContent.length)' > half.js
if [ "$("$program" probe gone.html half.js 640 2>&1)" = 3 ]; then ok; else no "half an emoji"; fi

# Several ideas beside today's version.
page() { printf '<!doctype html><style>body{margin:0;padding:16px;font:15px/22px Arial}button{display:block;margin:8px 0}</style>%s' "$2" > "$1.html"; }
page now '<h2>Your order</h2><p>Arrives Tuesday</p><p>3 items</p><button>Track it</button><p>Help</p>'
page idea1 '<h2>Your order</h2><p>Arrives Tuesday</p><p>3 items, 1 is late</p><button>Track it</button><p>Help</p>'
page idea2 '<h2>Your order</h2><p>The driver is 4 stops away</p><p>Help</p>'
check "ideas, listed" 0 "2 ideas, 390 wide" "1  idea1.html  nothing of today's is gone" '2  idea2.html  gone: "Arrives Tuesday", "3 items", "Track it" (could be pressed)' "diff-anything annotate $work/ideas.png <<'END'" -- ideas now.html idea1.html idea2.html
if [ -e ideas.png ]; then no "ideas are not drawn before there are words"; else ok; fi
kept=ideas.state.json
say '# You cannot see what is late | Two ways\n0: Today | Says when\n1: Say what is late\n"1 is late": Which one | Before you ask.\n2: Show the driver | Live\n"stops away": A live count | No refreshing.\n"Track it"?: Would you miss the map? | The button is gone.' "ideas, drawn" 0 "Drawn: $work/ideas.png" "Done. Checked" '"ask":true' -- annotate ideas.png --html ideas.html
if grep -q 'about="body > p:nth-child(2)" name="A live count"' ideas.html && grep -q 'about="body > p:nth-child(2)" name="Would you miss the map?" class="ask"' ideas.html; then ok; else no "a line goes to the words, or to where they were"; fi
cp ideas.png ideas.keep
say '' "ideas, drawn again" 0 "Done. Checked" -- annotate ideas.png
if cmp -s ideas.png ideas.keep; then ok; else no "the same words give the same picture"; fi
say '2: Show the driver | Live\n"stops away": A live count' "ideas, one of them again" 0 "2: asks nothing about what it loses" '"title":"Which one"' -- annotate ideas.png
if grep -q "miss the map" ideas.state.json; then no "an idea said again replaces all that was said of it"; else ok; fi
kept=
say '1: x\n"Arrives Sunday": T' "words that are nowhere" 1 'line 2: "Arrives Sunday" is not on idea 1, nor on today' -- annotate ideas.png
# A long list is cut below what is spoken about. Where things only moved, nothing is marked as new.
rows=$(i=0; while [ $i -lt 60 ]; do echo "<p>Payment number $i</p>"; i=$((i + 1)); done)
page long "<h2>Payments</h2>$rows"
page long1 "<h2>Payments</h2><p>2 need you</p>$rows"
page long2 "<section><h3>Needs you</h3><div><b>Payment number 41</b></div><div><b>Payment number 7</b></div></section>"
say '# H\n1: A\n"2 need you": T | S\n' "a long list is cut" 0 "long pages are cut at 844 pixels" -- ideas long.html long1.html --out long-a.png --notes -
if grep -q "are not marked" out; then no "marks that are right stay"; else ok; fi
say '# H\n1: A\n"Needs you"?: Would you miss the rest? | S\n' "moved is not new" 0 "new words are not marked" -- ideas long.html long2.html --out long-b.png --notes -
check "ideas are pages" 1 "Ideas are HTML files" -- ideas now.html diff.png
check "ideas, one file" 1 "Give today's version first" -- ideas now.html
check "help ideas" 0 "Design the ideas first" -- ideas --help

echo "$passed passed, $failed failed"
[ "$failed" = 0 ]
