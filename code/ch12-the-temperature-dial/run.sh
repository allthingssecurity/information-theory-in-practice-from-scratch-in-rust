#!/bin/sh
# Chapter 12, "The temperature dial": reruns every run the chapter quotes
# and checks the fixed facts. For verifiers; a reader types the chapter's
# own commands (README.md).
#   sh code/ch12-the-temperature-dial/run.sh
#   QUICK=1 sh code/ch12-the-temperature-dial/run.sh
#   DATA=/elsewhere/code/data sh code/ch12-the-temperature-dial/run.sh
# Writes results/raw/ch12-*.txt. Uses chapter 9's networks in code/lab/out/
# (ch09-english.net and ch09-capitals.net); one that is missing is trained
# first with chapter 9's recipe (seed 20130714; about 3 minutes and 1 minute on 4
# threads). Then about 2 minutes on the author's Mac. QUICK=1 trains a
# 6,000-step English network into code/lab/out/ch12/quick/ (about 20
# seconds), turns the dial and tests the watermark with it, and checks no
# fixed number.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
CH=ch12
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/$CH"
cd "$CODE"
if [ ! -s "$DATA/english.txt" ]; then
  echo "$CH: $(rel "$DATA/english.txt") is missing: run sh code/data/fetch.sh" >&2
  exit 1
fi

nice -n "$NICE" cargo build -q --release -j "$JOBS"
export THREADS

# The reader stands in code/ and names data/english.txt, lab/out/ and the
# chapters' folders from there. A scratch folder with the same names (links
# to the texts, wherever DATA is, to code/lab and to the chapter folder)
# makes the output the same.
W=$OUT/$CH/code
mkdir -p "$W"
ln -sfn "$DATA" "$W/data"
ln -sfn "$CODE/lab" "$W/lab"
ln -sfn "$HERE" "$W/ch12-the-temperature-dial"
cd "$W"
EN=data/english.txt
REF=ch12-the-temperature-dial/referee.py
START="Elizabeth "
TG="MANY HAPPY RETURNS OF THE DAY STOP "
S=$OUT/$CH

if [ "${QUICK:-0}" = 1 ]; then
  Q=$S/quick
  mkdir -p "$Q"
  nice -n "$NICE" "$TAAR" train --steps 6000 --save "$Q/quick.net" "$EN" | tail -n 1
  nice -n "$NICE" "$TAAR" sample --net "$Q/quick.net" --dial "$EN" "$START" | tee "$Q/$CH-dial.txt" | head -n 12
  nice -n "$NICE" "$TAAR" sample --net "$Q/quick.net" --runs 10 --needs 2 "$EN" | tee "$Q/$CH-watermark.txt" | tail -n 12
  nice -n "$NICE" "$TAAR" sample --net "$Q/quick.net" --green 2 --bytes 200 --save "$Q/marked.txt" "$START" | tail -n 1
  (cd "$Q" && nice -n "$NICE" "$TAAR" sample --detect marked.txt)
  (cd "$Q" && python3 "$W/$REF" marked.txt)
  echo "$CH: QUICK=1, a 6,000-step network; outputs in $(rel "$Q") (no fixed numbers checked)"
  exit 0
fi

# chapter 9's networks, trained again (the same recipe, the same weights)
# only where they are missing
N=lab/out
train() {
  _net=$1
  shift
  if [ ! -s "$N/$_net" ]; then
    echo "$CH: $N/$_net is missing: training it with chapter 9's recipe" >&2
    nice -n "$NICE" "$TAAR" train "$@" --save "$N/$_net" "$EN" | tail -n 1 >&2
  fi
}
train ch09-english.net
train ch09-capitals.net --capitals --steps 20000
NET=$N/ch09-english.net
CAPS=$N/ch09-capitals.net

{ header "python3 code/ch12-the-temperature-dial/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } >"$RAW/$CH-byhand.txt"

# §12.2: the chai stall, worked by taar
{ header "cargo run -q --release -- sample --chai (in code/)"
  nice -n "$NICE" "$TAAR" sample --chai
} >"$RAW/$CH-chai.txt"

# §12.3: twelve bytes, step by step
{ header "cargo run -q --release -- sample --net $NET --show --bytes 12 \"$START\" (in code/)" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" sample --net "$NET" --show --bytes 12 "$START"
} >"$RAW/$CH-show.txt"

# §12.4: the dial turned, and the held-out text beside it
{ header "cargo run -q --release -- sample --net $NET --dial $EN \"$START\" (in code/)" "$EN" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" sample --net "$NET" --dial "$EN" "$START"
} >"$RAW/$CH-dial.txt"

# §12.4: Rohan's fix, the temperature turned down to 0.25 and to 0
{ header "cargo run -q --release -- sample --net $NET (--temp 0.25 | --greedy) --bytes 200 \"$START\" (in code/)" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" sample --net "$NET" --temp 0.25 --bytes 200 "$START"
  echo
  nice -n "$NICE" "$TAAR" sample --net "$NET" --greedy --bytes 200 "$START"
  echo
  nice -n "$NICE" "$TAAR" sample --net "$NET" --greedy --bytes 200 "My dear "
} >"$RAW/$CH-greedy.txt"

# §12.5: the same dial on chapter 6's counts, read on the first 90%
{ header "cargo run -q --release -- sample --counts K $EN --bytes 300 \"$START\", K = 2, 4, 8; --counts 4 --greedy (in code/)" "$EN"
  for k in 2 4 8; do
    nice -n "$NICE" "$TAAR" sample --counts "$k" "$EN" --bytes 300 "$START"
    echo
  done
  nice -n "$NICE" "$TAAR" sample --counts 4 "$EN" --greedy --bytes 200 "$START"
} >"$RAW/$CH-counts.txt"

# §12.6: cutting the tail
{ header "cargo run -q --release -- sample --net $NET --cuts $EN \"$START\" (in code/)" "$EN" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" sample --net "$NET" --cuts "$EN" "$START"
} >"$RAW/$CH-cuts.txt"

# §12.7: the watermark, its z against length, three nudges
{ header "cargo run -q --release -- sample --net $NET --runs 50 --needs D $EN, D = 2, 1, 4 (in code/)" "$EN" "$CODE/$NET"
  for d in 2 1 4; do
    nice -n "$NICE" "$TAAR" sample --net "$NET" --runs 50 --needs "$d" "$EN"
    echo
  done
} >"$RAW/$CH-watermark.txt"

# §12.7: one marked sample and one plain, tested by taar and by python3
{ header "cargo run -q --release -- sample --net $NET [--green 2] --bytes 200 --save lab/out/{marked,plain}.txt \"$START\"; sample --detect; python3 $REF (in code/; $(python3 --version))" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" sample --net "$NET" --green 2 --bytes 200 --save "$N/marked.txt" "$START"
  echo
  nice -n "$NICE" "$TAAR" sample --net "$NET" --bytes 200 --save "$N/plain.txt" "$START"
  echo
  nice -n "$NICE" "$TAAR" sample --detect "$N/marked.txt"
  nice -n "$NICE" "$TAAR" sample --detect "$N/plain.txt"
  python3 "$REF" "$N/marked.txt" "$N/plain.txt"
} >"$RAW/$CH-detect.txt"

# §12.8: text written with no key, tested with many keys
tail -c 73792 "$EN" >"$S/held-out.txt"
{ header "cargo run -q --release -- sample --keys $EN; --key 9 --detect held-out.txt; python3 $REF --key 9 held-out.txt (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" sample --keys "$EN"
  echo
  nice -n "$NICE" "$TAAR" sample --key 9 --detect "$S/held-out.txt" | sed "s|$S/||"
  python3 "$REF" --key 9 "$S/held-out.txt" | sed "s|$S/||"
} >"$RAW/$CH-keys.txt"

# §12.9: the telegram's first line, continued by the network that read the
# novel in capitals
{ header "cargo run -q --release -- sample --net $CAPS (--greedy | --temp T) --bytes 40 \"$TG\" (in code/)" "$CODE/$CAPS"
  nice -n "$NICE" "$TAAR" sample --net "$CAPS" --greedy --bytes 40 "$TG"
  for t in 0.5 1 1.5; do
    echo
    nice -n "$NICE" "$TAAR" sample --net "$CAPS" --temp "$t" --bytes 40 "$TG"
  done
} >"$RAW/$CH-telegram.txt"

# Your turn
{ header "cargo run -q --release -- sample --net $NET --temp 0.7 --top-p 0.9 --bytes 400 \"$START\"; --seed 1 --bytes 400 \"$START\"; --counts 4 --green 2 --bytes 400; --detect (in code/)" "$EN" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" sample --net "$NET" --temp 0.7 --top-p 0.9 --bytes 400 "$START"
  echo
  nice -n "$NICE" "$TAAR" sample --net "$NET" --seed 1 --bytes 400 "$START"
  echo
  nice -n "$NICE" "$TAAR" sample --counts 4 "$EN" --green 2 --bytes 400 --save "$N/counts-marked.txt" "$START"
  nice -n "$NICE" "$TAAR" sample --detect "$N/counts-marked.txt"
} >"$RAW/$CH-yourturn.txt"

cd "$CODE"
{ header "cargo run -q --release -- --version (in code/)"
  nice -n "$NICE" "$TAAR" --version; } >"$RAW/$CH-version.txt"
{ header "cargo test -q --release (in code/)"
  nice -n "$NICE" cargo test -q --release -j "$JOBS" 2>&1 | grep '^test result:' | head -n 1
} >"$RAW/$CH-test.txt"
{ header "cargo run -q --release -- quiz ch12 --key (in code/)" "$CODE/quiz/ch12.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz ch12 --key
} >"$RAW/$CH-quiz-key.txt"

# --- the fixed facts the chapter quotes ---
grep -q '^taar 0\.12\.0$' "$RAW/$CH-version.txt"
grep -q '^test result: ok\.' "$RAW/$CH-test.txt"
grep -q '^ 0.5  0.928  0.046  0.017  0.006  0.002            0.471$' "$RAW/$CH-chai.txt"
grep -q '^ 2.0  0.426  0.201  0.157  0.122  0.095            2.101$' "$RAW/$CH-chai.txt"
grep -q "^Mitali's slip: 1.769 bits a byte of entropy in the draws, 1.320 by the model itself (12 bytes, temperature 1, seed 20130714)$" "$RAW/$CH-show.txt"
grep -q '^0.00                  0.000                     0.891         0.012  17 bytes from byte 8$' "$RAW/$CH-dial.txt"
grep -q '^held-out text (73792 bytes): entropy 1.566, bits a byte by the model 1.825$' "$RAW/$CH-dial.txt"
grep -Eq '^top-p 0\.9 +4\.4 +0\.060 +1\.185 +0\.381 +7098 \(9\.6%\)$' "$RAW/$CH-cuts.txt"
grep -q '^    200            7.09   48/50              -0.74      1         367$' "$RAW/$CH-watermark.txt"
grep -q '^lab/out/marked.txt: 150 green of 209 bytes, z = 6.29$' "$RAW/$CH-detect.txt"
grep -q '^referee (python3, key 19310811): lab/out/marked.txt: 150 green of 209 bytes, z = 6.29$' "$RAW/$CH-detect.txt"
grep -q '^9                            0.590            49.1            64 of 184                           2 of 184$' "$RAW/$CH-keys.txt"
grep -q '^referee (python3, key 9): held-out.txt: 43558 green of 73791 bytes, z = 49.05$' "$RAW/$CH-keys.txt"
grep -q '^MANY HAPPY RETURNS OF THE DAY STOP HIM TO BE A LITTLE AS HER FRIENDS WHICH $' "$RAW/$CH-telegram.txt"
check_private "$RAW/$CH"-*.txt
echo "$CH: all runs match the book ($(rel "$RAW")/$CH-*.txt)"
