#!/bin/sh
# Chapter 5, "Fractions of a bit": reruns every run the chapter quotes and
# checks the fixed facts. For verifiers; a reader types the chapter's own
# commands (README.md).
#   sh code/ch05-fractions-of-a-bit/run.sh
#   DATA=/elsewhere/code/data sh code/ch05-fractions-of-a-bit/run.sh
# Writes results/raw/ch05-*.txt. About a minute on the author's Mac.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
CH=ch05
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/$CH"
cd "$CODE"
for t in english hindi; do
  if [ ! -s "$DATA/$t.txt" ]; then
    echo "$CH: $(rel "$DATA/$t.txt") is missing: run sh code/data/fetch.sh" >&2
    exit 1
  fi
done

nice -n "$NICE" cargo build -q --release -j "$JOBS" --bins --examples
FLOATS=$CARGO_TARGET_DIR/release/examples/ch05_floats

# The reader stands in code/ and names data/english.txt, the chapters'
# folders and lab/out/ from there. A scratch folder with the same names
# (links to the texts, wherever DATA is, and to the chapter folders; its own
# lab/out/) makes the output the same.
W=$OUT/$CH/code
rm -rf "$W/lab/out"
mkdir -p "$W/lab/out"
ln -sfn "$DATA" "$W/data"
ln -sfn "$CODE/ch01-the-price-of-a-word" "$W/ch01-the-price-of-a-word"
ln -sfn "$HERE" "$W/ch05-fractions-of-a-bit"
cd "$W"
EN=data/english.txt
HI=data/hindi.txt
T=ch01-the-price-of-a-word/telegram.txt
E8=ch05-fractions-of-a-bit/eight.txt
AQ=ch05-fractions-of-a-bit/afterq.txt
REF=ch05-fractions-of-a-bit/referee.py

{ header "python3 code/ch05-fractions-of-a-bit/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } >"$RAW/$CH-byhand.txt"

# the wall from chapter 4: whole digits waste more as the counts get sharper
{ header "cargo run -q --release -- huff --order 4 $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" huff --order 4 "$EN"
} >"$RAW/$CH-wall.txt"

{ header "cargo run -q --release -- arith --lines $E8 (in code/)" "$CODE/$E8"
  nice -n "$NICE" "$TAAR" arith --lines "$E8"
} >"$RAW/$CH-eight.txt"

{ header "cargo run -q --release --example ch05_floats (in code/)" "$EN" "$CODE/$T"
  TAAR_DATA=$DATA nice -n "$NICE" "$FLOATS"
} >"$RAW/$CH-floats.txt"

{ header "cargo run -q --release -- arith --capitals $EN $T (in code/)" "$EN" "$CODE/$T"
  nice -n "$NICE" "$TAAR" arith --capitals "$EN" "$T"
} >"$RAW/$CH-telegram.txt"

{ header "cargo run -q --release -- arith --encode $EN lab/out/english-arith.taar (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" arith --encode "$EN" lab/out/english-arith.taar
} >"$RAW/$CH-novel.txt"

{ header "cargo run -q --release -- arith --decode lab/out/english-arith.taar lab/out/english.out.txt (in code/)"
  nice -n "$NICE" "$TAAR" arith --decode lab/out/english-arith.taar lab/out/english.out.txt
} >"$RAW/$CH-decode.txt"

{ header "shasum -a 256 $EN lab/out/english.out.txt (in code/; sha256sum on Linux)" "$EN"
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$EN" lab/out/english.out.txt
  else
    sha256sum "$EN" lab/out/english.out.txt
  fi
  cmp -s "$EN" lab/out/english.out.txt && echo "# cmp: the two files are the same"
} >"$RAW/$CH-sha.txt"

{ header "cargo run -q --release -- arith --encode / --decode $EN, timed (in code/)" "$EN"
  timed_header "$RUNS"
  echo "# encode"
  timeit "$RUNS" "$TAAR" arith --encode "$EN" lab/out/t-arith.taar | grep '^# wall'
  echo "# decode"
  timeit "$RUNS" "$TAAR" arith --decode lab/out/t-arith.taar lab/out/t.out.txt | grep '^# wall'
} >"$RAW/$CH-time.txt"

{ header "python3 $REF $EN (in code/; $(python3 --version))" "$EN"
  nice -n "$NICE" python3 "$HERE/referee.py" "$EN"
} >"$RAW/$CH-referee.txt"

{ header "cargo run -q --release -- huff $AQ; arith $AQ (in code/)" "$CODE/$AQ"
  nice -n "$NICE" "$TAAR" huff "$AQ" | tail -n 5
  echo
  nice -n "$NICE" "$TAAR" arith "$AQ"
  echo
  nice -n "$NICE" "$TAAR" arith --encode "$AQ" lab/out/afterq-arith.taar | tail -n 2
  nice -n "$NICE" "$TAAR" huff --encode "$AQ" lab/out/afterq.taar | tail -n 2
} >"$RAW/$CH-afterq.txt"

{ header "cargo run -q --release -- arith --encode / --decode $HI (in code/)" "$HI"
  nice -n "$NICE" "$TAAR" arith --encode "$HI" lab/out/hindi-arith.taar
  nice -n "$NICE" "$TAAR" arith --decode lab/out/hindi-arith.taar lab/out/hindi.out.txt
  cmp -s "$HI" lab/out/hindi.out.txt && echo "# cmp: the two files are the same"
} >"$RAW/$CH-hindi.txt"

cd "$CODE"
{ header "cargo run -q --release -- --version (in code/)"
  nice -n "$NICE" "$TAAR" --version; } >"$RAW/$CH-version.txt"
{ header "cargo test -q --release (in code/)"
  nice -n "$NICE" cargo test -q --release -j "$JOBS" 2>&1 | grep '^test result:' | head -n 1
} >"$RAW/$CH-test.txt"
{ header "cargo run -q --release -- quiz ch05 --key (in code/)" "$CODE/quiz/ch05.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz ch05 --key
} >"$RAW/$CH-quiz-key.txt"

# --- the fixed facts the chapter quotes ---
grep -q '^taar 0\.5\.0$' "$RAW/$CH-version.txt"
grep -q '^test result: ok\.' "$RAW/$CH-test.txt"
grep -q '^    4    33587  1.562 bits a byte  1.892 digits a byte      0.330$' "$RAW/$CH-wall.txt"
grep -q '^the wire: 01011$' "$RAW/$CH-eight.txt"
grep -q '^Mitali.s slip: 5 binary digits for 8 messages' "$RAW/$CH-eight.txt"
grep -q '^read back:    MANY HAPPY U' "$RAW/$CH-floats.txt"
grep -q 'width 8.317888004048667e-89$' "$RAW/$CH-floats.txt"
grep -q '^read back: differs from the telegram from letter 12 on$' "$RAW/$CH-floats.txt"
grep -q '^ 11  space     123079   2.584 bits      51.900      51  00$' "$RAW/$CH-telegram.txt"
grep -q '^Mitali.s slip: 294 binary digits for 63 bytes' "$RAW/$CH-telegram.txt"
grep -q '^read back: 63 bytes, the same as the message$' "$RAW/$CH-telegram.txt"
grep -q '^coded text: 3341903 binary digits in 417738 bytes' "$RAW/$CH-novel.txt"
grep -q '^the surprises add to 3341902.6 bits: the coded text is 0.4 binary digits more$' "$RAW/$CH-novel.txt"
grep -q '^wrote: lab/out/english-arith.taar, 418225 bytes$' "$RAW/$CH-novel.txt"
grep -q '^Mitali.s slip: 4.534 bits a byte (arithmetic coding, table included)' "$RAW/$CH-novel.txt"
grep -q '^wrote: lab/out/english.out.txt, 737914 bytes$' "$RAW/$CH-decode.txt"
grep -q '^# cmp: the two files are the same$' "$RAW/$CH-sha.txt"
grep -q '^ec5006ab5edb.*lab/out/english.out.txt$' "$RAW/$CH-sha.txt"
grep -q '^referee: coded text 3341903 binary digits, 417738 bytes$' "$RAW/$CH-referee.txt"
grep -q '^referee: read back: the same text$' "$RAW/$CH-referee.txt"
grep -q '^the wire: 011010010110$' "$RAW/$CH-afterq.txt"
grep -q '^Mitali.s slip: 1.000 bits a byte (Huffman code' "$RAW/$CH-afterq.txt"
grep -q '^wrote: lab/out/afterq-arith.taar, 19 bytes$' "$RAW/$CH-afterq.txt"
grep -q '^wrote: lab/out/hindi-arith.taar, 496699 bytes$' "$RAW/$CH-hindi.txt"
grep -q '^# cmp: the two files are the same$' "$RAW/$CH-hindi.txt"
grep -q '^§5.5 the wire: 01011 (5 binary digits)$' "$RAW/$CH-byhand.txt"
check_private "$RAW/$CH"-*.txt
echo "$CH: all runs match the book ($(rel "$RAW")/$CH-*.txt)"
