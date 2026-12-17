#!/bin/sh
# Chapter 4, "A code you cannot misread": reruns every run the chapter quotes
# and checks the fixed facts. For verifiers; a reader types the chapter's own
# commands (README.md).
#   sh code/ch04-a-code-you-cannot-misread/run.sh
#   DATA=/elsewhere/code/data sh code/ch04-a-code-you-cannot-misread/run.sh
# Writes results/raw/ch04-*.txt. Under a minute on the author's Mac.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
CH=ch04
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
ln -sfn "$HERE" "$W/ch04-a-code-you-cannot-misread"
cd "$W"
EN=data/english.txt
HI=data/hindi.txt
T=ch01-the-price-of-a-word/telegram.txt
S=ch01-the-price-of-a-word/spike.txt
REF=ch04-a-code-you-cannot-misread/referee.py

{ header "python3 code/ch04-a-code-you-cannot-misread/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } >"$RAW/$CH-byhand.txt"

# the wall from chapter 3: a number for the novel, and no file
{ header "cargo run -q --release -- entropy --order 3 $EN | tail -n 1 (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" entropy --order 3 "$EN" | tail -n 1
} >"$RAW/$CH-wall.txt"

{ header "cargo run -q --release -- huff --lines $S (in code/)" "$CODE/$S"
  nice -n "$NICE" "$TAAR" huff --lines "$S"
} >"$RAW/$CH-spike.txt"

{ header "cargo run -q --release -- huff $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" huff "$EN"
} >"$RAW/$CH-novel.txt"

{ header "cargo run -q --release -- huff --capitals $EN $T (in code/)" "$EN" "$CODE/$T"
  nice -n "$NICE" "$TAAR" huff --capitals "$EN" "$T"
} >"$RAW/$CH-telegram.txt"

{ header "cargo run -q --release -- huff --encode $EN lab/out/english.taar (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" huff --encode "$EN" lab/out/english.taar
} >"$RAW/$CH-encode.txt"

{ header "cargo run -q --release -- huff --decode lab/out/english.taar lab/out/english.out.txt (in code/)"
  nice -n "$NICE" "$TAAR" huff --decode lab/out/english.taar lab/out/english.out.txt
} >"$RAW/$CH-decode.txt"

{ header "shasum -a 256 $EN lab/out/english.out.txt (in code/; sha256sum on Linux)" "$EN"
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$EN" lab/out/english.out.txt
  else
    sha256sum "$EN" lab/out/english.out.txt
  fi
  cmp -s "$EN" lab/out/english.out.txt && echo "# cmp: the two files are the same"
} >"$RAW/$CH-sha.txt"

# one binary digit flipped in the coded text: no error, a different text
FLIP="import sys; d = bytearray(open(sys.argv[1], 'rb').read()); d[299999] ^= 1; open(sys.argv[2], 'wb').write(d); print('flipped: one binary digit of byte 300000 of', sys.argv[1], 'into', sys.argv[2])"
DIFF="import sys; a = open(sys.argv[1], 'rb').read(); b = open(sys.argv[2], 'rb').read(); d = [i for i, (x, y) in enumerate(zip(a, b)) if x - y]; print(f'bytes that differ: {len(d)} of {len(a)}, the first is byte {d[0] + 1}'); print('the novel: ', a[d[0] - 20:d[0] + 10].decode()); print('read back: ', b[d[0] - 20:d[0] + 10].decode())"
{ header "python3 -c ... lab/out/english.taar lab/out/flip.taar; cargo run -q --release -- huff --decode lab/out/flip.taar lab/out/flip.txt; python3 -c ... $EN lab/out/flip.txt (in code/; README step 6)" "$EN"
  python3 -c "$FLIP" lab/out/english.taar lab/out/flip.taar
  nice -n "$NICE" "$TAAR" huff --decode lab/out/flip.taar lab/out/flip.txt
  python3 -c "$DIFF" "$EN" lab/out/flip.txt
} >"$RAW/$CH-flip.txt"

{ header "cargo run -q --release -- huff --encode / --decode $EN, timed (in code/)" "$EN"
  timed_header "$RUNS"
  echo "# encode"
  timeit "$RUNS" "$TAAR" huff --encode "$EN" lab/out/t.taar | grep '^# wall'
  echo "# decode"
  timeit "$RUNS" "$TAAR" huff --decode lab/out/t.taar lab/out/t.out.txt | grep '^# wall'
} >"$RAW/$CH-time.txt"

{ header "python3 $REF $EN lab/out/english.taar (in code/; $(python3 --version))" "$EN"
  python3 "$HERE/referee.py" "$EN" lab/out/english.taar
  python3 "$HERE/referee.py" "$HI"
} >"$RAW/$CH-referee.txt"

{ header "cargo run -q --release -- huff --rank $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" huff --rank "$EN"
} >"$RAW/$CH-rank.txt"

{ header "cargo run -q --release -- huff --order 4 $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" huff --order 4 "$EN"
} >"$RAW/$CH-orders.txt"

{ header "cargo run -q --release -- huff $HI; huff --chars $HI; huff --order 3 $HI (in code/)" "$HI"
  nice -n "$NICE" "$TAAR" huff "$HI" | tail -n 4
  nice -n "$NICE" "$TAAR" huff --chars "$HI" | tail -n 4
  nice -n "$NICE" "$TAAR" huff --order 3 "$HI"
} >"$RAW/$CH-hindi.txt"

version() {
  case $1 in
    gzip) gzip --version 2>&1 | head -n 1 ;;
    bzip2) bzip2 --help 2>&1 | head -n 1 ;;
    xz) xz --version 2>&1 | head -n 1 ;;
  esac
}
{ header "gzip -9 -c FILE | wc -c, bzip2 -9 -c FILE | wc -c, xz -9 -T1 -c FILE | wc -c (in code/)" "$EN"
  for c in "$GZIP_CMD" "$BZIP2_CMD" "$XZ_CMD"; do
    tool=${c%% *}
    if command -v "$tool" >/dev/null 2>&1; then
      echo "# version: $(version "$tool")"
    fi
  done
  for c in "$GZIP_CMD" "$BZIP2_CMD" "$XZ_CMD"; do
    tool=${c%% *}
    if command -v "$tool" >/dev/null 2>&1; then
      printf '%-17s %-18s %s\n' "$EN" "$c" "$(nice -n "$NICE" $c "$EN" | wc -c | tr -d ' ')"
    else
      printf '%-17s %-18s %s\n' "$EN" "$c" "not installed"
    fi
  done
} >"$RAW/$CH-compressors.txt"

cd "$CODE"
{ header "cargo run -q --release -- --version (in code/)"
  nice -n "$NICE" "$TAAR" --version; } >"$RAW/$CH-version.txt"
{ header "cargo test -q --release (in code/)"
  nice -n "$NICE" cargo test -q --release -j "$JOBS" 2>&1 | grep '^test result:' | head -n 1
} >"$RAW/$CH-test.txt"
{ header "cargo run -q --release -- quiz ch04 --key (in code/)" "$CODE/quiz/ch04.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz ch04 --key
} >"$RAW/$CH-quiz-key.txt"
{ header "cargo run -q --release -- quiz part2-review --key (in code/)" "$CODE/quiz/part2-review.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz part2-review --key
} >"$RAW/$CH-part2-review-key.txt"

# --- the fixed facts the chapter quotes ---
grep -q '^taar 0\.4\.0$' "$RAW/$CH-version.txt"
grep -q '^test result: ok\.' "$RAW/$CH-test.txt"
grep -q '^Mitali.s slip: 1.972 bits a byte with 3 bytes known' "$RAW/$CH-wall.txt"
grep -q '^average code length: 1.700 binary digits a message' "$RAW/$CH-spike.txt"
grep -q '^   1       12   0.737 bits        1  0         ARRIVED SAFELY$' "$RAW/$CH-spike.txt"
grep -q '^average code length: 4.565 binary digits a byte' "$RAW/$CH-novel.txt"
grep -q '^average surprise:    4.529 bits a byte' "$RAW/$CH-novel.txt"
grep -q '^Kraft.s sum: 1.000 (96 codewords' "$RAW/$CH-novel.txt"
grep -q '^The telegram: 63 bytes, 297 binary digits by this code (292.595 bits' "$RAW/$CH-telegram.txt"
grep -q '^read back: MANY HAPPY RETURNS OF THE DAY STOP 15 TODAY STOP BLESSINGS DADU$' "$RAW/$CH-telegram.txt"
grep -q '^coded text: 3368730 binary digits in 421092 bytes' "$RAW/$CH-encode.txt"
grep -q '^wrote: lab/out/english.taar, 421361 bytes$' "$RAW/$CH-encode.txt"
grep -q '^Mitali.s slip: 4.568 bits a byte (Huffman code, table included)' "$RAW/$CH-encode.txt"
grep -q '^wrote: lab/out/english.out.txt, 737914 bytes$' "$RAW/$CH-decode.txt"
grep -q '^# cmp: the two files are the same$' "$RAW/$CH-sha.txt"
grep -q '^ec5006ab5edb.*lab/out/english.out.txt$' "$RAW/$CH-sha.txt"
grep -q '^wrote: lab/out/flip.txt, 737914 bytes$' "$RAW/$CH-flip.txt"
grep -q '^bytes that differ: 2 of 737914, the first is byte 525736$' "$RAW/$CH-flip.txt"
grep -q '^referee: Huffman 4.565 binary digits a byte (3368730 digits)' "$RAW/$CH-referee.txt"
grep -q 'the same SHA-256 as data/english.txt$' "$RAW/$CH-referee.txt"
grep -q '^average code length: 2.481 binary digits a byte (codewords by rank)' "$RAW/$CH-rank.txt"
grep -q '^Kraft.s sum: 5.531' "$RAW/$CH-rank.txt"
grep -q '^read back: 737914 bytes, differs from english.txt from byte 1 on$' "$RAW/$CH-rank.txt"
grep -q '^    3     9093  1.972 bits a byte  2.190 digits a byte      0.218$' "$RAW/$CH-orders.txt"
grep -q '^    1       97  1.918 bits a byte  2.207 digits a byte      0.289$' "$RAW/$CH-hindi.txt"
grep -q '^average code length: 4.927 binary digits a character' "$RAW/$CH-hindi.txt"
grep -q '^§4.6 the file: 421092 + 256 (the code table) + 13' "$RAW/$CH-byhand.txt"
check_private "$RAW/$CH"-*.txt
echo "$CH: all runs match the book ($(rel "$RAW")/$CH-*.txt)"
