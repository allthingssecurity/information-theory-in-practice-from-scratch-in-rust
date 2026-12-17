#!/bin/sh
# Chapter 10, "Prediction is compression": reruns every run the chapter
# quotes and checks the fixed facts. For verifiers; a reader types the
# chapter's own commands (README.md).
#   sh code/ch10-prediction-is-compression/run.sh
#   QUICK=1 sh code/ch10-prediction-is-compression/run.sh
#   DATA=/elsewhere/code/data sh code/ch10-prediction-is-compression/run.sh
# Writes results/raw/ch10-*.txt. Uses chapter 9's three networks in
# code/lab/out/ (ch09-english.net, ch09-hindi.net, ch09-capitals.net); any
# that is missing is trained first with chapter 9's recipe (seed 20130714;
# all three about 7 minutes on 4 threads). Then about 4 minutes on the
# author's Mac. QUICK=1 trains a 6,000-step English network into
# code/lab/out/ch10/quick/ (about 20 seconds), codes the held-out text and
# the telegram with it, reads both back, and checks no fixed number.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
CH=ch10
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
ln -sfn "$CODE/ch01-the-price-of-a-word" "$W/ch01-the-price-of-a-word"
ln -sfn "$HERE" "$W/ch10-prediction-is-compression"
cd "$W"
EN=data/english.txt
HI=data/hindi.txt
T=ch01-the-price-of-a-word/telegram.txt
REF=ch10-prediction-is-compression/referee.py
S=$OUT/$CH
# the telegram without its line end, as --show reads it
head -c 63 "$T" >"$S/telegram.txt"
# the held-out texts, the last 10% (code/data/README.md)
tail -c 73792 "$EN" >"$S/held-out.txt"
cp "$S/held-out.txt" "$S/english-held-out.txt"

if [ "${QUICK:-0}" = 1 ]; then
  Q=$S/quick
  mkdir -p "$Q"
  nice -n "$NICE" "$TAAR" train --steps 6000 --save "$Q/quick.net" "$EN" | tail -n 1
  nice -n "$NICE" "$TAAR" netzip --net "$Q/quick.net" --encode --held-out "$EN" "$Q/held-out.tz" | tee "$Q/$CH-heldout.txt"
  nice -n "$NICE" "$TAAR" netzip --net "$Q/quick.net" --decode "$Q/held-out.tz" "$Q/held-out.txt" | tee -a "$Q/$CH-heldout.txt"
  tail -c 73792 "$EN" | cmp - "$Q/held-out.txt" && echo "cmp: the same 73792 bytes"
  nice -n "$NICE" "$TAAR" netzip --net "$Q/quick.net" --show "$T" | tail -n 2
  nice -n "$NICE" "$TAAR" netzip --net "$Q/quick.net" --encode "$S/telegram.txt" "$Q/telegram.tz" >/dev/null
  nice -n "$NICE" python3 "$HERE/referee.py" "$Q/quick.net" "$Q/telegram.tz" "$S/telegram.txt"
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
if [ ! -s "$N/ch09-hindi.net" ]; then
  echo "$CH: $N/ch09-hindi.net is missing: training it with chapter 9's recipe" >&2
  nice -n "$NICE" "$TAAR" train --known 16 --steps 40000 --save "$N/ch09-hindi.net" "$HI" | tail -n 1 >&2
fi
NET=$N/ch09-english.net

{ header "python3 code/ch10-prediction-is-compression/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } >"$RAW/$CH-byhand.txt"

# §10.4: the held-out texts in files, and back
{ header "cargo run -q --release -- netzip --net $NET --encode --held-out $EN lab/out/held-out.tz; --decode; tail -c 73792 $EN | cmp (in code/; THREADS=$THREADS)" "$EN" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" netzip --net "$NET" --encode --held-out "$EN" "$N/held-out.tz"
  echo
  nice -n "$NICE" "$TAAR" netzip --net "$NET" --decode "$N/held-out.tz" "$N/held-out.txt"
  tail -c 73792 "$EN" | cmp - "$N/held-out.txt" && echo "cmp: the same 73792 bytes"
} >"$RAW/$CH-heldout.txt"

{ header "cargo run -q --release -- netzip --net $N/ch09-hindi.net --encode --held-out $HI lab/out/hindi.tz; --decode; tail -c 110688 $HI | cmp (in code/; THREADS=$THREADS)" "$HI" "$CODE/$N/ch09-hindi.net"
  nice -n "$NICE" "$TAAR" netzip --net "$N/ch09-hindi.net" --encode --held-out "$HI" "$N/hindi.tz"
  echo
  nice -n "$NICE" "$TAAR" netzip --net "$N/ch09-hindi.net" --decode "$N/hindi.tz" "$N/hindi.txt"
  tail -c 110688 "$HI" | cmp - "$N/hindi.txt" && echo "cmp: the same 110688 bytes"
} >"$RAW/$CH-hindi.txt"

# §10.5: two guessers on one ruler: the network and chapter 6's counts, read
# on the first 90% and fixed (chapter 9's "half each", as a file)
{ header "cargo run -q --release -- netzip --net $NET --counts 5 $EN --encode --held-out $EN lab/out/mixed.tz; --decode; cmp; the same for $HI with --counts 7 (in code/; THREADS=$THREADS)" "$EN" "$HI" "$CODE/$NET" "$CODE/$N/ch09-hindi.net"
  nice -n "$NICE" "$TAAR" netzip --net "$NET" --counts 5 "$EN" --encode --held-out "$EN" "$N/mixed.tz" | grep -v '^time'
  nice -n "$NICE" "$TAAR" netzip --net "$NET" --counts 5 "$EN" --decode "$N/mixed.tz" "$N/mixed.txt" | grep '^wrote'
  tail -c 73792 "$EN" | cmp - "$N/mixed.txt" && echo "cmp: the same 73792 bytes"
  nice -n "$NICE" "$TAAR" netzip --net "$NET" --decode "$N/mixed.tz" "$N/mixed-net-only.txt" 2>&1 | sed 's/^/without the counts: /' || true
  echo
  nice -n "$NICE" "$TAAR" netzip --net "$N/ch09-hindi.net" --counts 7 "$HI" --encode --held-out "$HI" "$N/hindi-mixed.tz" | grep -v '^time'
  nice -n "$NICE" "$TAAR" netzip --net "$N/ch09-hindi.net" --counts 7 "$HI" --decode "$N/hindi-mixed.tz" "$N/hindi-mixed.txt" | grep '^wrote'
  tail -c 110688 "$HI" | cmp - "$N/hindi-mixed.txt" && echo "cmp: the same 110688 bytes"
} >"$RAW/$CH-mixed.txt"

# §10.3: 1 thread or 4, the same file; the system's e^x and tanh, not
{ header "THREADS=1 cargo run -q --release -- netzip --net $NET --encode --held-out $EN lab/out/held-out-1.tz; cmp; --encode --held-out --system; --decode (in code/)" "$EN" "$CODE/$NET"
  THREADS=1 nice -n "$NICE" "$TAAR" netzip --net "$NET" --encode --held-out "$EN" "$N/held-out-1.tz" |
    grep -e '^coded text' -e '^wrote' -e '^time'
  cmp "$N/held-out.tz" "$N/held-out-1.tz" && echo "cmp: held-out.tz and held-out-1.tz are the same file"
  echo
  nice -n "$NICE" "$TAAR" netzip --net "$NET" --encode --held-out --system "$EN" "$N/held-out-sys.tz" |
    grep -v -e '^time' -e '^with the network'
  cmp "$N/held-out.tz" "$N/held-out-sys.tz" || true
  nice -n "$NICE" "$TAAR" netzip --net "$NET" --decode "$N/held-out-sys.tz" "$N/held-out-sys.txt" | grep '^wrote'
  cmp "$S/held-out.txt" "$N/held-out-sys.txt" 2>&1 | sed "s|$S/||" || true
  # macOS's cmp says "differ: char 43", GNU's "differ: byte 43"
  at=$(cmp "$S/held-out.txt" "$N/held-out-sys.txt" 2>/dev/null | sed -n 's/.* differ: [a-z]* \([0-9]*\),.*/\1/p') || true
  printf 'from byte %s, the text: ' "$at"
  tail -c "+$at" "$S/held-out.txt" | head -c 40 | tr '\n' '/'
  printf '\nfrom byte %s, read back: ' "$at"
  tail -c "+$at" "$N/held-out-sys.txt" | head -c 40 | tr '\n' '/'
  echo
} >"$RAW/$CH-same.txt"

# §10.4: the referees on the same held-out bytes: chapter 6's counts, read on
# the first 90% and fixed (chapters 7 and 8), and the compressors, on the
# held-out text alone and as what a whole file costs over its first 90%
head -c 664122 "$EN" >"$S/english-first90.txt"
head -c 996191 "$HI" >"$S/hindi-first90.txt"
tail -c 110688 "$HI" >"$S/hindi-held-out.txt"
{ header "cargo run -q --release -- xent --order K --held-out TEXT TEXT; gzip/bzip2/xz on the held-out text alone, and on the whole text less its first 90% (in code/)" "$EN" "$HI"
  echo "# version: $(gzip --version 2>&1 | head -n 1); $(bzip2 --help 2>&1 | head -n 1); $(xz --version | head -n 1)"
  for k in 4 5; do
    nice -n "$NICE" "$TAAR" xent --order "$k" --held-out "$EN" "$EN" | grep -e '^coded' -e '^Mitali'
  done
  nice -n "$NICE" "$TAAR" xent --order 7 --held-out "$HI" "$HI" | grep -e '^coded' -e '^Mitali'
  for f in english:73792 hindi:110688; do
    t=${f%%:*}
    n=${f##*:}
    for c in "$GZIP_CMD" "$BZIP2_CMD" "$XZ_CMD"; do
      whole=$(nice -n "$NICE" $c "data/$t.txt" | wc -c | tr -d ' ')
      first=$(nice -n "$NICE" $c "$S/$t-first90.txt" | wc -c | tr -d ' ')
      alone=$(nice -n "$NICE" $c "$S/$t-held-out.txt" 2>/dev/null | wc -c | tr -d ' ')
      awk -v t="$t" -v c="${c%% -c}" -v n="$n" -v w="$whole" -v f="$first" -v a="$alone" 'BEGIN {
        printf "%s held-out, %s: alone %d bytes (%.3f bits a byte); whole %d - first 90%% %d = %d bytes (%.3f bits a byte)\n",
          t, c, a, a * 8 / n, w, f, w - f, (w - f) * 8 / n }'
    done
  done
} >"$RAW/$CH-referees.txt"

# §10.5 and §10.6: the whole novel, coded and read back, timed
{ header "cargo run -q --release -- netzip --net $NET --encode $EN lab/out/english.tz; --decode lab/out/english.tz lab/out/english.tz.txt; cmp (in code/; THREADS=$THREADS)" "$EN" "$CODE/$NET"
  timed_header "$RUNS"
  timeit "$RUNS" "$TAAR" netzip --net "$NET" --encode "$EN" "$N/english.tz"
  echo
  timeit "$RUNS" "$TAAR" netzip --net "$NET" --decode "$N/english.tz" "$N/english.tz.txt"
  cmp "$EN" "$N/english.tz.txt" && echo "cmp: the same 737914 bytes"
} >"$RAW/$CH-novel.txt"

{ header "gzip/bzip2/xz -c $EN, then -d -c; ctx --encode / --decode $EN, timed (in code/)" "$EN"
  timed_header "$RUNS"
  for c in "$GZIP_CMD" "$BZIP2_CMD" "$XZ_CMD"; do
    tool=${c%% *}
    $c "$EN" >"$S/english.$tool"
    echo "# $c, then $tool -d -c"
    timeit "$RUNS" sh -c "$c \"\$1\" >/dev/null" sh "$EN" | grep '^# wall'
    timeit "$RUNS" sh -c "$tool -d -c \"\$1\" >/dev/null" sh "$S/english.$tool" | grep '^# wall'
  done
  echo "# taar ctx --encode, then --decode (chapter 6)"
  timeit "$RUNS" "$TAAR" ctx --encode "$EN" "$N/english.ctx" | grep '^# wall'
  timeit "$RUNS" "$TAAR" ctx --decode "$N/english.ctx" "$N/english.ctx.txt" | grep '^# wall'
} >"$RAW/$CH-speed.txt"

# §10.6: what the far end must hold: the model and the coded text
mdl() {
  printf '%-30s %8s %8s %8s  %s\n' "$1" "model" "coded" "sum" "bits a byte"
  shift
  _n=$1
  shift
  for _row in "$@"; do
    echo "$_row" | awk -F: -v n="$_n" '{ m = $2 + 0; c = $3 + 0
      printf "%-30s %8d %8d %8d  %.3f\n", $1, m, c, m + c, (m + c) * 8 / n }'
  done
}
xz -9 -T1 -c "$S/held-out.txt" >"$S/held-out.xz"
{ header "wc -c of the networks, the coded texts and the referees' files (in code/)" "$EN" "$CODE/$NET"
  mdl "the novel, 737914 bytes" 737914 \
    "gzip -9:0:$(wc -c <"$S/english.gzip")" \
    "bzip2 -9:0:$(wc -c <"$S/english.bzip2")" \
    "xz -9:0:$(wc -c <"$S/english.xz")" \
    "chapter 6, learns as it goes:0:$(wc -c <"$N/english.ctx")" \
    "chapter 9's network:$(wc -c <"$NET"):$(wc -c <"$N/english.tz")"
  echo
  nice -n "$NICE" "$TAAR" ctx --encode "$S/held-out.txt" "$S/held-out.ctx" >/dev/null
  table=$(nice -n "$NICE" "$TAAR" ctx --fixed 5 "$S/english-first90.txt" | sed -n 's/^  the table: \([0-9]*\) bytes.*/\1/p')
  mdl "the held-out text, 73792 bytes" 73792 \
    "xz -9, alone:0:$(wc -c <"$S/held-out.xz")" \
    "chapter 6, learns as it goes:0:$(wc -c <"$S/held-out.ctx")" \
    "the network:$(wc -c <"$NET"):$(wc -c <"$N/held-out.tz")" \
    "the network and the counts:$(( $(wc -c <"$NET") + table )):$(wc -c <"$N/mixed.tz")"
  echo "the counts' table, up to 5 bytes known, read on the first 90%: $table bytes (ctx --fixed 5, as chapter 9 measured it)"
  echo "the programs themselves (gzip, bzip2, xz, taar) are counted in no row"
} >"$RAW/$CH-mdl.txt"

# §10.7: the telegram in slow motion, by chapter 9's network that read the
# novel in capitals; python3 reads taar's file back, two ways
{ header "cargo run -q --release -- netzip --net lab/out/ch09-capitals.net --show $T (in code/)" "$CODE/$T" "$CODE/$N/ch09-capitals.net"
  nice -n "$NICE" "$TAAR" netzip --net "$N/ch09-capitals.net" --show "$T"
} >"$RAW/$CH-telegram.txt"
nice -n "$NICE" "$TAAR" netzip --net "$N/ch09-capitals.net" --encode "$S/telegram.txt" "$N/telegram.tz" >/dev/null
{ header "cargo run -q --release -- netzip --net lab/out/ch09-capitals.net --encode telegram.txt lab/out/telegram.tz; python3 $REF lab/out/ch09-capitals.net lab/out/telegram.tz telegram.txt (in code/; $(python3 --version))" "$CODE/$T" "$CODE/$N/ch09-capitals.net"
  echo "# telegram.txt: the telegram's 63 bytes without the line end (head -c 63)"
  wc -c <"$N/telegram.tz" | awk '{ print "telegram.tz: " $1 " bytes" }'
  nice -n "$NICE" python3 "$HERE/referee.py" "$N/ch09-capitals.net" "$N/telegram.tz" "$S/telegram.txt"
} >"$RAW/$CH-referee.txt"

# Your turn 1: a smaller network, and the far end's sum again
{ header "cargo run -q --release -- train --hidden 64 --save lab/out/small.net $EN; netzip --net lab/out/small.net --encode $EN lab/out/small.tz; --held-out (in code/; THREADS=$THREADS)" "$EN"
  nice -n "$NICE" "$TAAR" train --hidden 64 --save "$N/small.net" "$EN" | grep -e '^network' -e '^saved' -e '^Mitali'
  nice -n "$NICE" "$TAAR" netzip --net "$N/small.net" --encode "$EN" "$N/small.tz" | grep -e '^wrote' -e '^with the network'
  nice -n "$NICE" "$TAAR" netzip --net "$N/small.net" --encode --held-out "$EN" "$N/small-held-out.tz" | grep '^Mitali'
} >"$RAW/$CH-yourturn.txt"

cd "$CODE"
{ header "cargo run -q --release -- --version (in code/)"
  nice -n "$NICE" "$TAAR" --version; } >"$RAW/$CH-version.txt"
{ header "cargo test -q --release (in code/)"
  nice -n "$NICE" cargo test -q --release -j "$JOBS" 2>&1 | grep '^test result:' | head -n 1
} >"$RAW/$CH-test.txt"
{ header "cargo run -q --release -- quiz ch10 --key (in code/)" "$CODE/quiz/ch10.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz ch10 --key
} >"$RAW/$CH-quiz-key.txt"

# --- the fixed facts the chapter quotes ---
grep -q '^taar 0\.10\.0$' "$RAW/$CH-version.txt"
grep -q '^test result: ok\.' "$RAW/$CH-test.txt"
grep -q '^wrote: lab/out/held-out.tz, 16892 bytes$' "$RAW/$CH-heldout.txt"
grep -q '^cmp: the same 73792 bytes$' "$RAW/$CH-heldout.txt"
grep -q '^wrote: lab/out/hindi.tz, 13579 bytes$' "$RAW/$CH-hindi.txt"
grep -q '^cmp: the same 110688 bytes$' "$RAW/$CH-hindi.txt"
grep -q '^wrote: lab/out/mixed.tz, 15709 bytes$' "$RAW/$CH-mixed.txt"
grep -q '^wrote: lab/out/hindi-mixed.tz, 13320 bytes$' "$RAW/$CH-mixed.txt"
grep -q '^without the counts: taar netzip: coded with another guesser' "$RAW/$CH-mixed.txt"
grep -q '^cmp: held-out.tz and held-out-1.tz are the same file$' "$RAW/$CH-same.txt"
# where the --system file first reads wrong depends on the system's maths
# library (byte 43 on the author's Mac and on Ubuntu 26.04 arm64)
grep -q -E 'differ: (char|byte) [0-9]+,' "$RAW/$CH-same.txt"
grep -q '^from byte [0-9][0-9]*, read back: ' "$RAW/$CH-same.txt"
grep -q '^wrote: lab/out/english.tz, 141969 bytes$' "$RAW/$CH-novel.txt"
grep -q '^cmp: the same 737914 bytes$' "$RAW/$CH-novel.txt"
grep -q '^The telegram: 63 bytes, 257 binary digits (261.444 bits' "$RAW/$CH-telegram.txt"
grep -q "^referee (32 bits, taar's e^x and tanh): 63 bytes read back, the same as telegram.txt$" "$RAW/$CH-referee.txt"
grep -q '^referee (64 bits, math.exp and math.tanh): 63 bytes read back, different from telegram.txt from byte 13' "$RAW/$CH-referee.txt"
check_private "$RAW/$CH"-*.txt
echo "$CH: all runs match the book ($(rel "$RAW")/$CH-*.txt)"
