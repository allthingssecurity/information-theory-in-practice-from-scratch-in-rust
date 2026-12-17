#!/bin/sh
# Chapter 6, "A model and a coder": reruns every run the chapter quotes and
# checks the fixed facts. For verifiers; a reader types the chapter's own
# commands (README.md).
#   sh code/ch06-a-model-and-a-coder/run.sh
#   DATA=/elsewhere/code/data sh code/ch06-a-model-and-a-coder/run.sh
# Writes results/raw/ch06-*.txt. About two minutes on the author's Mac.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
CH=ch06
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

# The reader stands in code/ and names data/english.txt, the chapters'
# folders and lab/out/ from there. A scratch folder with the same names
# (links to the texts, wherever DATA is, and to the chapter folders; its own
# lab/out/) makes the output the same.
W=$OUT/$CH/code
rm -rf "$W/lab/out"
mkdir -p "$W/lab/out"
ln -sfn "$DATA" "$W/data"
ln -sfn "$CODE/ch01-the-price-of-a-word" "$W/ch01-the-price-of-a-word"
ln -sfn "$HERE" "$W/ch06-a-model-and-a-coder"
cd "$W"
EN=data/english.txt
HI=data/hindi.txt
T=ch01-the-price-of-a-word/telegram.txt
REF=ch06-a-model-and-a-coder/referee.py

sha() {
  if command -v shasum >/dev/null 2>&1; then shasum -a 256 "$@"; else sha256sum "$@"; fi
}

{ header "python3 code/ch06-a-model-and-a-coder/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } >"$RAW/$CH-byhand.txt"

# the wall from chapter 5: the coder spends what order-0 counts say
{ header "cargo run -q --release -- arith --encode $EN lab/out/english-arith.taar | tail -n 1 (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" arith --encode "$EN" lab/out/english-arith.taar | tail -n 1
} >"$RAW/$CH-wall.txt"

{ header "cargo run -q --release -- ctx --encode $EN lab/out/english.ctx (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" ctx --encode "$EN" lab/out/english.ctx
} >"$RAW/$CH-novel.txt"

{ header "cargo run -q --release -- ctx --decode lab/out/english.ctx lab/out/english.ctx.txt (in code/)"
  nice -n "$NICE" "$TAAR" ctx --decode lab/out/english.ctx lab/out/english.ctx.txt
} >"$RAW/$CH-decode.txt"

{ header "shasum -a 256 $EN lab/out/english.ctx.txt (in code/; sha256sum on Linux)" "$EN"
  sha "$EN" lab/out/english.ctx.txt
  cmp -s "$EN" lab/out/english.ctx.txt && echo "# cmp: the two files are the same"
} >"$RAW/$CH-sha.txt"

{ header "cargo run -q --release -- ctx --encode / --decode $EN, timed (in code/)" "$EN"
  timed_header "$RUNS"
  echo "# encode"
  timeit "$RUNS" "$TAAR" ctx --encode "$EN" lab/out/t.ctx | grep '^# wall'
  echo "# decode"
  timeit "$RUNS" "$TAAR" ctx --decode lab/out/t.ctx lab/out/t.ctx.txt | grep '^# wall'
} >"$RAW/$CH-time.txt"

version() {
  case $1 in
    gzip) gzip --version 2>&1 | head -n 1 ;;
    bzip2) bzip2 --help 2>&1 | head -n 1 ;;
    xz) xz --version 2>&1 | head -n 1 ;;
  esac
}
{ header "gzip -9 -c FILE | wc -c, bzip2 -9 -c FILE | wc -c, xz -9 -T1 -c FILE | wc -c (in code/)" "$EN" "$HI"
  for c in "$GZIP_CMD" "$BZIP2_CMD" "$XZ_CMD"; do
    tool=${c%% *}
    if command -v "$tool" >/dev/null 2>&1; then
      echo "# version: $(version "$tool")"
    fi
  done
  for f in "$EN" "$HI"; do
    for c in "$GZIP_CMD" "$BZIP2_CMD" "$XZ_CMD"; do
      tool=${c%% *}
      if command -v "$tool" >/dev/null 2>&1; then
        printf '%-17s %-18s %s\n' "$f" "$c" "$(nice -n "$NICE" $c "$f" | wc -c | tr -d ' ')"
      else
        printf '%-17s %-18s %s\n' "$f" "$c" "not installed"
      fi
    done
  done
} >"$RAW/$CH-compressors.txt"

{ header "python3 $REF data/english.txt; python3 $REF --capitals $EN $T (in code/; $(python3 --version))" "$EN" "$CODE/$T"
  nice -n "$NICE" python3 "$HERE/referee.py" "$EN"
  nice -n "$NICE" python3 "$HERE/referee.py" --capitals "$EN" "$T"
} >"$RAW/$CH-referee.txt"

{ header "cargo run -q --release -- ctx --orders 8 $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" ctx --orders 8 "$EN"
} >"$RAW/$CH-orders.txt"

{ header "cargo run -q --release -- ctx --orders 12 $HI; ctx --order 9 --encode / --decode $HI (in code/)" "$HI"
  nice -n "$NICE" "$TAAR" ctx --orders 12 "$HI"
  echo
  nice -n "$NICE" "$TAAR" ctx --order 9 --encode "$HI" lab/out/hindi.ctx | tail -n 2
  nice -n "$NICE" "$TAAR" ctx --decode lab/out/hindi.ctx lab/out/hindi.ctx.txt
  cmp -s "$HI" lab/out/hindi.ctx.txt && echo "# cmp: the two files are the same"
} >"$RAW/$CH-hindi.txt"

{ header "cargo run -q --release -- ctx --capitals --from $EN $T (in code/)" "$EN" "$CODE/$T"
  nice -n "$NICE" "$TAAR" ctx --capitals --from "$EN" "$T"
} >"$RAW/$CH-telegram.txt"

{ header "cargo run -q --release -- ctx $T (in code/)" "$CODE/$T"
  nice -n "$NICE" "$TAAR" ctx "$T" | tail -n 3
} >"$RAW/$CH-telegram-alone.txt"

{ header "cargo run -q --release -- ctx --fixed 3 $EN; ctx --fixed 4 $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" ctx --fixed 3 "$EN"
  echo
  nice -n "$NICE" "$TAAR" ctx --fixed 4 "$EN"
} >"$RAW/$CH-fixed.txt"

# Your turn: the telegram with 2 and 6 bytes known, and Gopal dadu's name
{ header "cargo run -q --release -- ctx --order 2 / --order 6 --capitals --from $EN $T; printf 'GOPAL DADU' | ctx --capitals --from $EN - (in code/)" "$EN" "$CODE/$T"
  nice -n "$NICE" "$TAAR" ctx --order 2 --capitals --from "$EN" "$T" | tail -n 1
  nice -n "$NICE" "$TAAR" ctx --order 6 --capitals --from "$EN" "$T" | tail -n 1
  echo
  printf 'GOPAL DADU' | nice -n "$NICE" "$TAAR" ctx --capitals --from "$EN" -
} >"$RAW/$CH-yourturn.txt"

cd "$CODE"
{ header "cargo run -q --release -- --version (in code/)"
  nice -n "$NICE" "$TAAR" --version; } >"$RAW/$CH-version.txt"
{ header "cargo test -q --release (in code/)"
  nice -n "$NICE" cargo test -q --release -j "$JOBS" 2>&1 | grep '^test result:' | head -n 1
} >"$RAW/$CH-test.txt"
{ header "cargo run -q --release -- quiz ch06 --key (in code/)" "$CODE/quiz/ch06.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz ch06 --key
} >"$RAW/$CH-quiz-key.txt"

# --- the fixed facts the chapter quotes ---
grep -q '^taar 0\.6\.0$' "$RAW/$CH-version.txt"
grep -q '^test result: ok\.' "$RAW/$CH-test.txt"
grep -q '^Mitali.s slip: 4.534 bits a byte (arithmetic coding, table included)' "$RAW/$CH-wall.txt"
grep -q '^coded text: 1459339 binary digits in 182418 bytes; the surprises add to 1459337.6 bits$' "$RAW/$CH-novel.txt"
grep -q '^    1    73791  2.507$' "$RAW/$CH-novel.txt"
grep -q '^   10    73792  1.822$' "$RAW/$CH-novel.txt"
grep -q '^wrote: lab/out/english.ctx, 182432 bytes$' "$RAW/$CH-novel.txt"
grep -q '^Mitali.s slip: 1.978 bits a byte (order-4 model learned as it goes' "$RAW/$CH-novel.txt"
grep -q '^wrote: lab/out/english.ctx.txt, 737914 bytes$' "$RAW/$CH-decode.txt"
grep -q '^# cmp: the two files are the same$' "$RAW/$CH-sha.txt"
grep -q '^ec5006ab5edb.*lab/out/english.ctx.txt$' "$RAW/$CH-sha.txt"
grep -q '^referee: data/english.txt, 737914 bytes learned as they come, order 4: 1465048.3 bits' "$RAW/$CH-referee.txt"
grep -q '^referee: the telegram, 63 bytes, 208.069 bits by the same whole-number counts' "$RAW/$CH-referee.txt"
grep -q '^    4     33587    59066 ( 8.0%)   1.562 bits a byte   1.978 bits a byte$' "$RAW/$CH-orders.txt"
grep -q '^    8    338856   180535 (24.5%)   0.602 bits a byte   2.261 bits a byte$' "$RAW/$CH-orders.txt"
grep -q '^    9     94180    45183 ( 4.1%)  ' "$RAW/$CH-hindi.txt"
grep -q '1.100 bits a byte$' "$RAW/$CH-hindi.txt"
grep -q '^# cmp: the two files are the same$' "$RAW/$CH-hindi.txt"
grep -q '^ 41  "_TO"     D             0     4637  16.000 bits  new here$' "$RAW/$CH-telegram.txt"
grep -q '^read back: 63 bytes, the same as the message$' "$RAW/$CH-telegram.txt"
grep -q '^The telegram: 63 bytes, 210 binary digits (208.069 bits by these chances)$' "$RAW/$CH-telegram.txt"
grep -q '^The telegram: 63 bytes, 373 binary digits' "$RAW/$CH-telegram-alone.txt"
grep -q '^  the table: 213400 bytes' "$RAW/$CH-fixed.txt"
grep -q '^  together: 395252 bytes, 4.285 bits a byte$' "$RAW/$CH-fixed.txt"
grep -q '^  together: 764599 bytes, 8.289 bits a byte$' "$RAW/$CH-fixed.txt"
grep -q '^learned as it goes, no table: 200309 bytes, 2.172 bits a byte$' "$RAW/$CH-fixed.txt"
# gzip's size is version-dependent: the book quotes Apple gzip 487.40.2's;
# GNU gzip 1.14 (Ubuntu 26.04) writes 264512 bytes
case $(version gzip) in
  "Apple gzip 487.40.2") grep -q '^data/english.txt  gzip -9 -c  *264633$' "$RAW/$CH-compressors.txt" ;;
  "gzip 1.14") grep -q '^data/english.txt  gzip -9 -c  *264512$' "$RAW/$CH-compressors.txt" ;;
esac
grep -q '^§6.2 the eight forms learned as they come: 6.255 bits' "$RAW/$CH-byhand.txt"
check_private "$RAW/$CH"-*.txt
echo "$CH: all runs match the book ($(rel "$RAW")/$CH-*.txt)"
