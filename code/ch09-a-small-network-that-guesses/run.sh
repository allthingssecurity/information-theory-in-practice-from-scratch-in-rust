#!/bin/sh
# Chapter 9, "A small network that guesses": reruns every run the chapter
# quotes and checks the fixed facts. For verifiers; a reader types the
# chapter's own commands (README.md).
#   sh code/ch09-a-small-network-that-guesses/run.sh
#   QUICK=1 sh code/ch09-a-small-network-that-guesses/run.sh
#   DATA=/elsewhere/code/data sh code/ch09-a-small-network-that-guesses/run.sh
# Writes results/raw/ch09-*.txt and the trained networks into code/lab/out/
# (not in git; chapter 10 reads ch09-english.net). About 12 minutes on the
# author's Mac: five trainings on 4 threads. QUICK=1 trains the English
# network for 6,000 steps (about half a minute) and nothing else, into
# code/lab/out/ch09/quick/, and checks no fixed number.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
CH=ch09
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
THREADS=$THREADS
export THREADS

# The reader stands in code/ and names data/english.txt, lab/out/ and the
# chapters' folders from there. A scratch folder with the same names (links
# to the texts, wherever DATA is, to code/lab and to the chapter folders)
# makes the output the same.
W=$OUT/$CH/code
mkdir -p "$W"
ln -sfn "$DATA" "$W/data"
ln -sfn "$CODE/lab" "$W/lab"
ln -sfn "$CODE/ch01-the-price-of-a-word" "$W/ch01-the-price-of-a-word"
ln -sfn "$HERE" "$W/ch09-a-small-network-that-guesses"
cd "$W"
EN=data/english.txt
HI=data/hindi.txt
T=ch01-the-price-of-a-word/telegram.txt
REF=ch09-a-small-network-that-guesses/referee.py

if [ "${QUICK:-0}" = 1 ]; then
  Q=$OUT/$CH/quick
  mkdir -p "$Q"
  nice -n "$NICE" "$TAAR" train --steps 6000 --save "$Q/ch09-english.net" "$EN" | tee "$Q/$CH-english.txt"
  nice -n "$NICE" "$TAAR" train --load "$Q/ch09-english.net" --against 5 "$EN" | tee "$Q/$CH-against.txt"
  echo "$CH: QUICK=1, 6,000 steps; outputs in $(rel "$Q") (no fixed numbers checked)"
  exit 0
fi

{ header "python3 code/ch09-a-small-network-that-guesses/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } >"$RAW/$CH-byhand.txt"

# §9.3: the toy on Gopal dadu's register, and Rohan's bigger steps
{ header "cargo run -q --release -- train --toy; train --toy --rate 10 (in code/)"
  nice -n "$NICE" "$TAAR" train --toy
  echo
  nice -n "$NICE" "$TAAR" train --toy --rate 10
} >"$RAW/$CH-toy.txt"

# §9.6: the byte guesser, five minutes or less on 4 threads
{ header "cargo run -q --release -- train --save lab/out/ch09-english.net $EN (in code/; THREADS=$THREADS)" "$EN"
  nice -n "$NICE" "$TAAR" train --save lab/out/ch09-english.net "$EN"
} >"$RAW/$CH-english.txt"

# §9.7: the held-out bytes, network against counts
{ header "cargo run -q --release -- train --load lab/out/ch09-english.net --against 5 $EN; --against 4 (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" train --load lab/out/ch09-english.net --against 5 "$EN"
  echo
  nice -n "$NICE" "$TAAR" train --load lab/out/ch09-english.net --against 4 "$EN"
} >"$RAW/$CH-against.txt"

# §9.8: a longer window, 16 bytes known, on the novel and on सेवासदन
{ header "cargo run -q --release -- train --known 16 --save lab/out/ch09-english16.net $EN (in code/; THREADS=$THREADS)" "$EN"
  nice -n "$NICE" "$TAAR" train --known 16 --save lab/out/ch09-english16.net "$EN"
} >"$RAW/$CH-window.txt"

# §9.8: सेवासदन, 16 bytes known
{ header "cargo run -q --release -- train --known 16 --steps 40000 --save lab/out/ch09-hindi.net $HI (in code/; THREADS=$THREADS)" "$HI"
  nice -n "$NICE" "$TAAR" train --known 16 --steps 40000 --save lab/out/ch09-hindi.net "$HI"
  echo
  nice -n "$NICE" "$TAAR" train --load lab/out/ch09-hindi.net --against 7 "$HI"
} >"$RAW/$CH-hindi.txt"

# §9.9: the telegram, by the network as trained and by one trained on the
# novel in capitals; python3's referee runs the saved network again
{ header "cargo run -q --release -- train --capitals --steps 20000 --save lab/out/ch09-capitals.net $EN; train --load NET --show $T (in code/; THREADS=$THREADS)" "$EN" "$CODE/$T"
  nice -n "$NICE" "$TAAR" train --load lab/out/ch09-english.net --show "$T"
  echo
  nice -n "$NICE" "$TAAR" train --capitals --steps 20000 --save lab/out/ch09-capitals.net "$EN"
  echo
  nice -n "$NICE" "$TAAR" train --load lab/out/ch09-capitals.net --show "$T"
} >"$RAW/$CH-telegram.txt"

{ header "python3 $REF lab/out/ch09-english.net $T; ... ch09-capitals.net $T (in code/; $(python3 --version))" "$CODE/$T"
  python3 "$HERE/referee.py" lab/out/ch09-english.net "$T"
  python3 "$HERE/referee.py" lab/out/ch09-capitals.net "$T"
} >"$RAW/$CH-referee.txt"

# Your turn 2: Rohan's few weeks of bulletins, the first 66,412 bytes only
{ header "cargo run -q --release -- train --first 66412 --steps 6000 $EN (in code/; THREADS=$THREADS)" "$EN"
  nice -n "$NICE" "$TAAR" train --first 66412 --steps 6000 "$EN"
} >"$RAW/$CH-yourturn.txt"

# the counting tables' sizes the chapter compares with (chapter 6's --fixed,
# on the training part only: the first 664,122 bytes)
head -c 664122 "$EN" >"$OUT/$CH/english-first90.txt"
{ header "head -c 664122 $EN > first90.txt; cargo run -q --release -- ctx --fixed 4 first90.txt; --fixed 5 (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" ctx --fixed 4 "$OUT/$CH/english-first90.txt" | grep -e 'the counts:' -e 'the table:'
  nice -n "$NICE" "$TAAR" ctx --fixed 5 "$OUT/$CH/english-first90.txt" | grep -e 'the counts:' -e 'the table:'
} >"$RAW/$CH-tables.txt"

cd "$CODE"
{ header "cargo run -q --release -- --version (in code/)"
  nice -n "$NICE" "$TAAR" --version; } >"$RAW/$CH-version.txt"
{ header "cargo test -q --release (in code/)"
  nice -n "$NICE" cargo test -q --release -j "$JOBS" 2>&1 | grep '^test result:' | head -n 1
} >"$RAW/$CH-test.txt"
{ header "cargo run -q --release -- quiz ch09 --key (in code/)" "$CODE/quiz/ch09.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz ch09 --key
} >"$RAW/$CH-quiz-key.txt"

# --- the fixed facts the chapter quotes ---
grep -q '^taar 0\.9\.0$' "$RAW/$CH-version.txt"
grep -q '^test result: ok\.' "$RAW/$CH-test.txt"
grep -q '^    5          0.776   ' "$RAW/$CH-toy.txt"
grep -q '^    5          1.505   ' "$RAW/$CH-toy.txt"
grep -q '^  60000     23.13   1.505 bits a byte  1.825 bits a byte ' "$RAW/$CH-english.txt"
grep -q '^the whole training text: 1.502 bits a byte; the held-out text: 1.825; the gap: 0.323$' "$RAW/$CH-english.txt"
grep -q '^loss on the held-out text: 1.825 × 0.6931 = 1.265 nats a byte$' "$RAW/$CH-english.txt"
grep -q '^saved: lab/out/ch09-english.net, 674849 bytes$' "$RAW/$CH-english.txt"
grep -q '^  the 5 bytes before, never this byte after them     5232    7.165    5.429    5.695$' "$RAW/$CH-against.txt"
grep -q '^  all (bits a byte)                                 73792    1.799    1.825    1.698$' "$RAW/$CH-against.txt"
grep -q '^the whole training text: 1.453 bits a byte; the held-out text: 1.961; the gap: 0.508$' "$RAW/$CH-window.txt"
grep -q '^the whole training text: 0.838 bits a byte; the held-out text: 0.975; the gap: 0.137$' "$RAW/$CH-hindi.txt"
grep -q '^  all (bits a byte)                                110688    1.070    0.975    0.959$' "$RAW/$CH-hindi.txt"
grep -q '^The telegram: 63 bytes, 616.051 bits ' "$RAW/$CH-telegram.txt"
grep -q '^The telegram: 63 bytes, 261.444 bits ' "$RAW/$CH-telegram.txt"
grep -q '^ 41  D      0.0000  19.778 bits  space (0.932)$' "$RAW/$CH-telegram.txt"
grep -q '^referee: telegram.txt, 63 bytes, 616.051 bits ' "$RAW/$CH-referee.txt"
grep -q '^referee: telegram.txt, 63 bytes, 261.444 bits ' "$RAW/$CH-referee.txt"
grep -q '^  the table: 596534 bytes ' "$RAW/$CH-tables.txt"
grep -q '^  the table: 1305959 bytes ' "$RAW/$CH-tables.txt"
grep -q '^the whole training text: 1.524 bits a byte; the held-out text: 2.593; the gap: 1.068$' "$RAW/$CH-yourturn.txt"
grep -q 'total 168,704$' "$RAW/$CH-byhand.txt"
check_private "$RAW/$CH"-*.txt
echo "$CH: all runs match the book ($(rel "$RAW")/$CH-*.txt)"
