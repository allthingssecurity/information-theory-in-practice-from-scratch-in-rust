#!/bin/sh
# Chapter 1, "The price of a word": reruns every run the chapter quotes and
# checks the fixed facts. For verifiers; the chapter never asks a reader to
# run it (a reader types the chapter's own commands, README.md).
#   sh code/ch01-the-price-of-a-word/run.sh
#   DATA=/elsewhere/code/data sh code/ch01-the-price-of-a-word/run.sh
# Writes results/raw/ch01-*.txt. A few seconds on the author's Mac.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
CH=ch01
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/$CH"
cd "$CODE"
if [ ! -s "$DATA/english.txt" ]; then
  echo "$CH: $(rel "$DATA/english.txt") is missing: run sh code/data/fetch.sh" >&2
  exit 1
fi

nice -n "$NICE" cargo build -q --release -j "$JOBS"

# The reader stands in code/ and names data/english.txt and the chapter's
# folder from there. A scratch folder with the same two names (links to the
# texts, wherever DATA is, and to this folder) makes the output the same.
W=$OUT/$CH/code
mkdir -p "$W"
ln -sfn "$DATA" "$W/data"
ln -sfn "$HERE" "$W/ch01-the-price-of-a-word"
cd "$W"
EN=data/english.txt
T=ch01-the-price-of-a-word/telegram.txt

{ header "python3 code/ch01-the-price-of-a-word/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } >"$RAW/$CH-byhand.txt"

{ header "cargo run -q --release -- surprise --lines ch01-the-price-of-a-word/spike.txt (in code/)" \
    "$HERE/spike.txt"
  nice -n "$NICE" "$TAAR" surprise --lines ch01-the-price-of-a-word/spike.txt
} >"$RAW/$CH-spike.txt"

{ header "cargo run -q --release -- surprise --from data/english.txt $T (in code/)" \
    "$EN" "$HERE/telegram.txt"
  nice -n "$NICE" "$TAAR" surprise --from "$EN" "$T"
} >"$RAW/$CH-telegram.txt"

{ header "printf 'MANY HAPPY RETURNS OF THE DAY' | cargo run -q --release -- surprise --from data/english.txt - (in code/)" \
    "$EN"
  printf 'MANY HAPPY RETURNS OF THE DAY' | nice -n "$NICE" "$TAAR" surprise --from "$EN" -
} >"$RAW/$CH-greeting.txt"

{ header "printf 'QUIZ' | cargo run -q --release -- surprise --from data/english.txt - (in code/)" \
    "$EN"
  printf 'QUIZ' | nice -n "$NICE" "$TAAR" surprise --from "$EN" -
} >"$RAW/$CH-yourturn.txt"

cd "$CODE"
{ header "cargo run -q --release -- --version (in code/)"
  nice -n "$NICE" "$TAAR" --version; } >"$RAW/$CH-version.txt"
{ header "cargo test -q --release (in code/)"
  nice -n "$NICE" cargo test -q --release -j "$JOBS" 2>&1 | grep '^test result:' | head -n 1
} >"$RAW/$CH-test.txt"
{ header "cargo run -q --release -- quiz ch01 --key (in code/)" "$CODE/quiz/ch01.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz ch01 --key
} >"$RAW/$CH-quiz-key.txt"

# --- the fixed facts the chapter quotes ---
grep -q '^taar 0\.1\.0$' "$RAW/$CH-version.txt"
grep -q '^test result: ok\.' "$RAW/$CH-test.txt"
grep -q '^  12  12/20    1.667  0.737 bits   ARRIVED SAFELY$' "$RAW/$CH-spike.txt"
grep -q '^   1  1/20    20.000  4.322 bits   FATHER SERIOUS$' "$RAW/$CH-spike.txt"
grep -q '^counted: data/english.txt, 737914 bytes' "$RAW/$CH-telegram.txt"
grep -q '^ 13  E           72582      10.167  3.346 bits$' "$RAW/$CH-telegram.txt"
grep -q '^ 37  5              23   32083.217  14.970 bits$' "$RAW/$CH-telegram.txt"
grep -q '^The telegram: 63 bytes, 292.595 bits by these chances$' "$RAW/$CH-telegram.txt"
grep -q '^The message: 29 bytes, 126.438 bits by these chances$' "$RAW/$CH-greeting.txt"
grep -q '^The message: 4 bytes, 29.471 bits by these chances$' "$RAW/$CH-yourturn.txt"
grep -q 'the 63 surprises added: 292.595 bits' "$RAW/$CH-byhand.txt"
grep -q 'G1.1: log₂(20/12) = log₂ 1.667 = 0.737 bits' "$RAW/$CH-byhand.txt"
grep -q 'G1.3: .* 126.438 bits' "$RAW/$CH-byhand.txt"
grep -q '^0.737 bits: its chance is 12/20' "$RAW/$CH-quiz-key.txt"
check_private "$RAW/$CH"-*.txt
echo "$CH: all runs match the book ($(rel "$RAW")/$CH-*.txt)"
