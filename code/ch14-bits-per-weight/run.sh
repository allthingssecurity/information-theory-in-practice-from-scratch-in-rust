#!/bin/sh
# Chapter 14, "Bits per weight": reruns every run the chapter quotes and
# checks the fixed facts. For verifiers; a reader types the chapter's own
# commands (README.md).
#   sh code/ch14-bits-per-weight/run.sh
#   QUICK=1 sh code/ch14-bits-per-weight/run.sh
#   DATA=/elsewhere/code/data sh code/ch14-bits-per-weight/run.sh
# Writes results/raw/ch14-*.txt. Uses chapter 9's networks in code/lab/out/
# (ch09-english.net, ch09-capitals.net, ch09-hindi.net) and chapter 10's
# small one (small.net, 64 hidden numbers); any that is missing is trained
# first with its chapter's recipe (seed 20130714; about 3, 1, 3 and 1 minutes on
# 4 threads). Then about 3 minutes on the author's Mac. QUICK=1 trains a
# 6,000-step English network into code/lab/out/ch14/quick/ and runs every
# command on it (about 1 minute), and checks no fixed number.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
CH=ch14
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/$CH"
cd "$CODE"
for t in english hindi; do
  if [ ! -s "$DATA/$t.txt" ]; then
    echo "$CH: $(rel "$DATA/$t.txt") is missing: run sh code/data/fetch.sh" >&2
    exit 1
  fi
done

nice -n "$NICE" cargo build -q --release -j "$JOBS"
export THREADS

# The reader stands in code/ and names data/english.txt, lab/out/ and the
# chapters' folders from there. A scratch folder with the same names (links
# to the texts, wherever DATA is, to code/lab and to the chapter folders)
# makes the output the same.
W=$OUT/$CH/code
mkdir -p "$W"
ln -sfn "$DATA" "$W/data"
ln -sfn "$CODE/lab" "$W/lab"
ln -sfn "$HERE" "$W/ch14-bits-per-weight"
ln -sfn "$CODE/ch01-the-price-of-a-word" "$W/ch01-the-price-of-a-word"
cd "$W"
EN=data/english.txt
HI=data/hindi.txt
TG=ch01-the-price-of-a-word/telegram.txt
S=$OUT/$CH

if [ "${QUICK:-0}" = 1 ]; then
  Q=$S/quick
  mkdir -p "$Q"
  nice -n "$NICE" "$TAAR" train --steps 6000 --save "$Q/quick.net" "$EN" | tail -n 1
  nice -n "$NICE" "$TAAR" quant --bits 4 --show 200 "$Q/quick.net" | tail -n 1
  nice -n "$NICE" "$TAAR" quant "$Q/quick.net" "$EN" | tee "$Q/$CH-table.txt" | tail -n 1
  nice -n "$NICE" "$TAAR" quant --bits 1.58 --biggest "$Q/quick.net" "$EN" | tail -n 1
  nice -n "$NICE" "$TAAR" quant --bits 4 --save "$Q/q4" "$Q/quick.net" | tail -n 1
  nice -n "$NICE" "$TAAR" kl "$Q/quick.net" "$Q/q4.net" "$EN" | tail -n 1
  nice -n "$NICE" "$TAAR" quant --bits 4 --codes "$Q/quick.net" | tail -n 2
  nice -n "$NICE" "$TAAR" quant --bits 4 --mdl "$Q/quick.net" "$EN" | tail -n 1
  nice -n "$NICE" "$TAAR" train --load "$Q/q4.net" --show "$TG" | tail -n 1
  (cd "$HERE" && python3 byhand.py --answers) | tail -n 3
  echo "$CH: QUICK=1, a 6,000-step network; outputs in $(rel "$Q") (no fixed numbers checked)"
  exit 0
fi

# the networks of chapters 9 and 10, trained again (the same recipe, the
# same weights) only where they are missing
N=lab/out
train() {
  _net=$1
  _text=$2
  shift 2
  if [ ! -s "$N/$_net" ]; then
    echo "$CH: $N/$_net is missing: training it with its chapter's recipe" >&2
    nice -n "$NICE" "$TAAR" train "$@" --save "$N/$_net" "$_text" | tail -n 1 >&2
  fi
}
train ch09-english.net "$EN"
train ch09-capitals.net "$EN" --capitals --steps 20000
train ch09-hindi.net "$HI" --known 16 --steps 40000
train small.net "$EN" --hidden 64
NET=$N/ch09-english.net
CAPS=$N/ch09-capitals.net

{ header "python3 code/ch14-bits-per-weight/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } >"$RAW/$CH-byhand.txt"

# §14.2: one block of 32 weights on the 4-bit grid
{ header "cargo run -q --release -- quant --bits 4 --show 200 $NET (in code/)" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" quant --bits 4 --show 200 "$NET"
} >"$RAW/$CH-show.txt"

# §14.3: every setting on the held-out text, and the 4-bit copy measured
# again with chapter 13's own tool
{ header "cargo run -q --release -- quant $NET $EN (in code/; THREADS=$THREADS)" "$EN" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" quant "$NET" "$EN"
} >"$RAW/$CH-table.txt"
{ header "cargo run -q --release -- quant --bits 4 --save $N/q4 $NET; kl $NET $N/q4.net $EN; xz/bzip2 on the files (in code/; THREADS=$THREADS)" "$EN" "$CODE/$NET"
  echo "# version: $(bzip2 --help 2>&1 | head -n 1); $(xz --version | head -n 1)"
  nice -n "$NICE" "$TAAR" quant --bits 4 --save "$N/q4" "$NET"
  echo
  nice -n "$NICE" "$TAAR" kl "$NET" "$N/q4.net" "$EN"
  echo
  for f in "$NET" "$N/q4.tq" "$N/q4.tqc"; do
    for c in "$BZIP2_CMD" "$XZ_CMD"; do
      printf '%s, %s: %s bytes\n' "$f" "${c%% -c}" "$(nice -n "$NICE" $c "$f" | wc -c | tr -d ' ')"
    done
  done
  # the 4-bit file in its two parts: 19 bytes of header, 5,272 scales of 2
  # bytes, then the packed codes
  tail -c +20 "$N/q4.tq" | head -c 10544 >"$S/q4-scales.bin"
  tail -c +10564 "$N/q4.tq" >"$S/q4-codes.bin"
  for part in scales codes; do
    printf 'the %s alone, %s bytes; %s: %s bytes\n' "$part" "$(wc -c <"$S/q4-$part.bin" | tr -d ' ')" \
      "${XZ_CMD%% -c}" "$(nice -n "$NICE" $XZ_CMD "$S/q4-$part.bin" | wc -c | tr -d ' ')"
  done
} >"$RAW/$CH-save.txt"

# §14.5: Rohan's ternary, the biggest weight as the scale
{ header "cargo run -q --release -- quant --bits 1.58 --biggest $NET $EN (in code/; THREADS=$THREADS)" "$EN" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" quant --bits 1.58 --biggest "$NET" "$EN"
} >"$RAW/$CH-biggest.txt"

# §14.4: the far end's sum, every setting, the whole novel coded
{ header "cargo run -q --release -- quant --mdl $NET $EN (in code/; THREADS=$THREADS)" "$EN" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" quant --mdl "$NET" "$EN"
} >"$RAW/$CH-mdl.txt"

# §14.6: the codes, counted and coded by chapter 5's coder
{ header "cargo run -q --release -- quant --bits 4 --codes $NET; quant --codes $NET (in code/)" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" quant --bits 4 --codes "$NET"
  echo
  nice -n "$NICE" "$TAAR" quant --codes "$NET"
} >"$RAW/$CH-codes.txt"

# §14.7: the telegram, priced by the capitals network as trained and at
# each setting
{ header "cargo run -q --release -- quant --bits B --save $N/caps-B $CAPS; train --load NET --show $TG (in code/)" "$CODE/$TG" "$CODE/$CAPS"
  nice -n "$NICE" "$TAAR" quant --bits 4 --save "$N/caps-4" "$CAPS"
  echo
  echo "== $CAPS"
  nice -n "$NICE" "$TAAR" train --load "$CAPS" --show "$TG"
  echo
  echo "== $N/caps-4.net"
  nice -n "$NICE" "$TAAR" train --load "$N/caps-4.net" --show "$TG"
  for b in 8 2 1.58; do
    nice -n "$NICE" "$TAAR" quant --bits "$b" --save "$N/caps-$b" "$CAPS" >/dev/null
    echo
    echo "== $N/caps-$b.net"
    nice -n "$NICE" "$TAAR" train --load "$N/caps-$b.net" --show "$TG" | tail -n 1
  done
} >"$RAW/$CH-telegram.txt"

# Your turn: 3 bits; the small network's sum against xz; the Hindi network
{ header "cargo run -q --release -- quant --bits 3 --save $N/q3 $NET; kl $NET $N/q3.net $EN (in code/; THREADS=$THREADS)" "$EN" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" quant --bits 3 --save "$N/q3" "$NET"
  echo
  nice -n "$NICE" "$TAAR" kl "$NET" "$N/q3.net" "$EN"
} >"$RAW/$CH-three.txt"
{ header "cargo run -q --release -- quant [--bits B] --mdl $N/small.net $EN, B = 5, 6, 7; $XZ_CMD $EN (in code/; THREADS=$THREADS)" "$EN" "$CODE/$N/small.net"
  nice -n "$NICE" "$TAAR" quant --mdl "$N/small.net" "$EN"
  for b in 5 6 7; do
    echo
    nice -n "$NICE" "$TAAR" quant --bits "$b" --mdl "$N/small.net" "$EN" | tail -n 2
  done
  echo
  printf '%s %s: %s bytes\n' "${XZ_CMD%% -c}" "$EN" "$(nice -n "$NICE" $XZ_CMD "$EN" | wc -c | tr -d ' ')"
} >"$RAW/$CH-small.txt"
{ header "cargo run -q --release -- quant $N/ch09-hindi.net $HI (in code/; THREADS=$THREADS)" "$HI" "$CODE/$N/ch09-hindi.net"
  nice -n "$NICE" "$TAAR" quant "$N/ch09-hindi.net" "$HI"
} >"$RAW/$CH-hindi.txt"

cd "$CODE"
{ header "cargo run -q --release -- --version (in code/)"
  nice -n "$NICE" "$TAAR" --version; } >"$RAW/$CH-version.txt"
{ header "cargo test -q --release (in code/)"
  nice -n "$NICE" cargo test -q --release -j "$JOBS" 2>&1 | grep '^test result:' | head -n 1
} >"$RAW/$CH-test.txt"
{ header "cargo run -q --release -- quiz ch14 --key (in code/)" "$CODE/quiz/ch14.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz ch14 --key
} >"$RAW/$CH-quiz-key.txt"

# --- the fixed facts the chapter quotes ---
grep -q '^taar 0\.14\.0$' "$RAW/$CH-version.txt"
grep -q '^test result: ok\.' "$RAW/$CH-test.txt"
grep -q '^4 bits                    4\.501       94915     1\.963  +0\.139     0\.1629  0\.120$' "$RAW/$CH-table.txt"
grep -q '^1\.58 bits                 2\.101       44304     5\.134  +3\.310     3\.5286  0\.300$' "$RAW/$CH-table.txt"
grep -q '^KL(first ‖ second): 0\.1629 bits a byte' "$RAW/$CH-save.txt"
grep -q '^read back: both files give the same codes and scales$' "$RAW/$CH-save.txt"
grep -q '^the codes alone, 84352 bytes; xz -9 -T1: 80660 bytes$' "$RAW/$CH-save.txt"
grep -q '^1\.58, biggest .* 8\.744  +6\.919     7\.1413  0\.740$' "$RAW/$CH-biggest.txt"
grep -q "^Mitali's slip: the smallest sum is 252510 bytes, at 4 bits" "$RAW/$CH-mdl.txt"
grep -q '^4 bits         16                  3\.783         84352        79864       90427          4\.288$' "$RAW/$CH-codes.txt"
grep -q '^The telegram: 63 bytes, 268\.149 bits' "$RAW/$CH-telegram.txt"
grep -q "^Mitali's slip: the smallest sum is 212010 bytes, at 6 bits" "$RAW/$CH-small.txt"
check_private "$RAW/$CH"-*.txt
echo "$CH: all runs match the book ($(rel "$RAW")/$CH-*.txt)"
