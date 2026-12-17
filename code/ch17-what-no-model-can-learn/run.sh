#!/bin/sh
# Chapter 17, "What no model can learn, and the close": reruns every run
# the chapter quotes and checks the fixed facts. For verifiers; a reader
# types the chapter's own commands (README.md).
#   sh code/ch17-what-no-model-can-learn/run.sh
#   QUICK=1 sh code/ch17-what-no-model-can-learn/run.sh
#   DATA=/elsewhere/code/data sh code/ch17-what-no-model-can-learn/run.sh
# Writes results/raw/ch17-*.txt. About a minute on the author's Mac: each
# learning curve reads seven slices of a novel with nine models (a few
# seconds), the bill learns chapter 11's 4,000 merges (about ten seconds),
# and the tests take the rest. QUICK=1 runs every command once on short
# texts and checks no fixed number.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
CH=ch17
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

# The reader stands in code/ and names data/english.txt, lab/out/ and the
# chapters' folders from there. A scratch folder with the same names
# (copies of the texts, wherever DATA is, and of the chapter folders this
# chapter reads) makes the output the same. Copies, not links: nothing
# here can write to the texts.
W=$OUT/$CH/code
rm -rf "$W"
mkdir -p "$W/data" "$W/lab/out"
cp "$DATA/english.txt" "$DATA/hindi.txt" "$W/data/"
for d in ch01-the-price-of-a-word ch11-why-hindi-costs-more; do
  cp -R "$CODE/$d" "$W/$d"
done
cd "$W"
EN=data/english.txt
HI=data/hindi.txt
BEN=ch11-why-hindi-costs-more/bulletin-en.txt
BHI=ch11-why-hindi-costs-more/bulletin-hi.txt

# sizes: one file through the taar coder and the three compressors, bytes
sizes() {
  nice -n "$NICE" "$TAAR" ctx --encode "$1" "$1.ctx" >/dev/null
  printf '%-22s %8s %8s %8s %8s %8s\n' "$(basename "$1")" \
    "$(wc -c <"$1" | tr -d ' ')" "$(wc -c <"$1.ctx" | tr -d ' ')" \
    "$($GZIP_CMD "$1" | wc -c | tr -d ' ')" \
    "$($BZIP2_CMD "$1" | wc -c | tr -d ' ')" \
    "$($XZ_CMD "$1" | wc -c | tr -d ' ')"
}
sizes_head() {
  printf '%-22s %8s %8s %8s %8s %8s\n' file bytes "taar ctx" "gzip -9" \
    "bzip2 -9" "xz -9"
}

if [ "${QUICK:-0}" = 1 ]; then
  head -c 60000 "$EN" >lab/out/en-short.txt
  nice -n "$NICE" "$TAAR" print --tosses 2000 lab/out/tosses.txt | tail -n 1
  nice -n "$NICE" "$TAAR" floor --orders 3 lab/out/tosses.txt | tail -n 1
  nice -n "$NICE" "$TAAR" floor --orders 3 lab/out/en-short.txt | tail -n 1
  nice -n "$NICE" "$TAAR" print --pi 100 lab/out/pi.txt | tail -n 1
  nice -n "$NICE" "$TAAR" print --noise 1000 lab/out/noise.bin | tail -n 1
  sizes_head
  sizes lab/out/noise.bin
  nice -n "$NICE" "$TAAR" bill --rate 35.22 lab/out/en-short.txt "$BEN" | tail -n 1
  (cd "$HERE" && python3 byhand.py --answers) | tail -n 3
  echo "$CH: QUICK=1, short texts; no fixed numbers checked"
  exit 0
fi

{ header "python3 code/ch17-what-no-model-can-learn/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } >"$RAW/$CH-byhand.txt"

# §17.1: a season of tosses, printed from a seed, and its learning curve
{ header "cargo run -q --release -- print --tosses 40000 lab/out/tosses.txt; floor lab/out/tosses.txt (in code/)"
  nice -n "$NICE" "$TAAR" print --tosses 40000 lab/out/tosses.txt
  echo
  nice -n "$NICE" "$TAAR" floor lab/out/tosses.txt
} >"$RAW/$CH-tosses.txt"

# §17.2: the novel's learning curve and the fitted floor
{ header "cargo run -q --release -- floor $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" floor "$EN"
} >"$RAW/$CH-novel.txt"

# §17.4: three short programs and what the compressors make of their texts
{ header "cargo run -q --release -- print --pi 10000 lab/out/pi.txt; print --noise 100000 lab/out/noise.bin; then taar ctx --encode, $GZIP_CMD, $BZIP2_CMD, $XZ_CMD on each, bytes (in code/)"
  nice -n "$NICE" "$TAAR" print --pi 10000 lab/out/pi.txt
  nice -n "$NICE" "$TAAR" print --noise 100000 lab/out/noise.bin
  echo
  sizes_head
  sizes lab/out/tosses.txt
  sizes lab/out/pi.txt
  sizes lab/out/noise.bin
} >"$RAW/$CH-programs.txt"

# §17.5: the 7 a.m. bulletin, through every measure, and the compressors
{ header "cargo run -q --release -- bill --rate 35.22 $EN $BEN $HI $BHI (in code/)" "$EN" "$HI" "$CODE/$BEN" "$CODE/$BHI"
  nice -n "$NICE" "$TAAR" bill --rate 35.22 "$EN" "$BEN" "$HI" "$BHI"
  echo
  cp "$BEN" "$BHI" lab/out/
  sizes_head
  sizes lab/out/bulletin-en.txt
  sizes lab/out/bulletin-hi.txt
} >"$RAW/$CH-bill.txt"

# Your turn 2 and 3: the Hindi novel's curve; twice the digits of π
{ header "cargo run -q --release -- floor $HI (in code/)" "$HI"
  nice -n "$NICE" "$TAAR" floor "$HI"
} >"$RAW/$CH-hindi.txt"
{ header "cargo run -q --release -- print --pi 20000 lab/out/pi2.txt; then the same compressors (in code/)"
  nice -n "$NICE" "$TAAR" print --pi 20000 lab/out/pi2.txt
  echo
  sizes_head
  sizes lab/out/pi2.txt
} >"$RAW/$CH-yourturn.txt"

cd "$CODE"
{ header "cargo run -q --release -- --version (in code/)"
  nice -n "$NICE" "$TAAR" --version; } >"$RAW/$CH-version.txt"
{ header "cargo test -q --release (in code/)"
  nice -n "$NICE" cargo test -q --release -j "$JOBS" 2>&1 | grep '^test result:' | head -n 1
} >"$RAW/$CH-test.txt"
{ header "cargo run -q --release -- quiz ch17 --key (in code/)" "$CODE/quiz/ch17.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz ch17 --key
} >"$RAW/$CH-quiz-key.txt"

# --- the fixed facts the chapter quotes ---
grep -q '^taar 0\.17\.0$' "$RAW/$CH-version.txt"
grep -q '^test result: ok\.' "$RAW/$CH-test.txt"
grep -q '^wrote: lab/out/tosses\.txt, 680000 bytes' "$RAW/$CH-tosses.txt"
grep -q '^the program: fn tosses in taar/src/printer\.rs, 9 lines, 294 bytes' "$RAW/$CH-tosses.txt"
grep -q '^ *9562   1/64  .*0\.064$' "$RAW/$CH-tosses.txt"
grep -q '^ *612000    all  .*0\.065$' "$RAW/$CH-tosses.txt"
grep -q '^ *41507   1/16           3        2\.645$' "$RAW/$CH-novel.txt"
grep -q '^ *166030    1/4           4        2\.077$' "$RAW/$CH-novel.txt"
grep -q '^ *664122    all           5        1\.799$' "$RAW/$CH-novel.txt"
grep -q 'five largest sizes: E = 1\.577 bits a byte, B = 372\.8, β = 0\.551' "$RAW/$CH-novel.txt"
grep -q 'all seven sizes: E = 1\.153 bits a byte' "$RAW/$CH-novel.txt"
grep -q '^the program: fn pi in taar/src/printer\.rs, 24 lines, 638 bytes' "$RAW/$CH-programs.txt"
grep -q '^the program: fn noise in taar/src/printer\.rs, 4 lines, 137 bytes' "$RAW/$CH-programs.txt"
grep -q '^wrote: lab/out/pi\.txt, 10000 bytes, starting 31415926535897932384626433832795' "$RAW/$CH-programs.txt"
grep -q '^tosses\.txt  *680000  *5516 ' "$RAW/$CH-programs.txt"
grep -q '^pi\.txt  *10000  *5215 ' "$RAW/$CH-programs.txt"
grep -q '^noise\.bin  *100000  *110703 ' "$RAW/$CH-programs.txt"
grep -q '^bits, by the model  *3679\.650  *4405\.614$' "$RAW/$CH-bill.txt"
grep -q '^  as a file (bytes)  *461  *551$' "$RAW/$CH-bill.txt"
grep -q '^with Hamming(7,4) (digits)  *6447  *7714$' "$RAW/$CH-bill.txt"
grep -q '^tokens (taar.s BPE)  *377  *467$' "$RAW/$CH-bill.txt"
grep -q '^  read back  *the same  *the same$' "$RAW/$CH-bill.txt"
grep -q '^bulletin-en\.txt  *799  *495 ' "$RAW/$CH-bill.txt"
grep -q '^bulletin-hi\.txt  *2593  *679 ' "$RAW/$CH-bill.txt"
grep -q 'about 2\.1 million' "$RAW/$CH-byhand.txt"
grep -q '= 414,928, about 415,000' "$RAW/$CH-byhand.txt"
grep -q '= ₹10,525 a month' "$RAW/$CH-byhand.txt"
grep -q '= ₹4,591 a month' "$RAW/$CH-byhand.txt"
grep -q '= 7\.591 nats a token' "$RAW/$CH-byhand.txt"
grep -q '= 3\.303 bits a byte' "$RAW/$CH-byhand.txt"
grep -q '2^3\.303 = 9\.87' "$RAW/$CH-byhand.txt"
grep -q "^Mitali's slip: 1\.070 bits a byte .*E = 0\.902 (five sizes)" "$RAW/$CH-hindi.txt"
grep -q '^the program: fn pi in taar/src/printer\.rs, 24 lines, 638 bytes' "$RAW/$CH-yourturn.txt"
check_private "$RAW/$CH"-*.txt
echo "$CH: all runs match the book ($(rel "$RAW")/$CH-*.txt)"
