#!/bin/sh
# Chapter 8, "What perplexity means": reruns every run the chapter quotes and
# checks the fixed facts. For verifiers; a reader types the chapter's own
# commands (README.md).
#   sh code/ch08-what-perplexity-means/run.sh
#   DATA=/elsewhere/code/data sh code/ch08-what-perplexity-means/run.sh
# Writes results/raw/ch08-*.txt. Under a minute on the author's Mac.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
CH=ch08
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

# The reader stands in code/ and names data/english.txt and the chapters'
# folders from there. A scratch folder with the same names (links to the
# texts, wherever DATA is, and to the chapter folders) makes the output the
# same.
W=$OUT/$CH/code
mkdir -p "$W"
ln -sfn "$DATA" "$W/data"
ln -sfn "$CODE/ch01-the-price-of-a-word" "$W/ch01-the-price-of-a-word"
ln -sfn "$HERE" "$W/ch08-what-perplexity-means"
cd "$W"
EN=data/english.txt
HI=data/hindi.txt
T=ch01-the-price-of-a-word/telegram.txt
REF=ch08-what-perplexity-means/referee.py

{ header "python3 code/ch08-what-perplexity-means/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } >"$RAW/$CH-byhand.txt"

# the wall from chapter 7: a held-out loss in nats a byte
{ header "cargo run -q --release -- xent --order 4 --held-out --nats $EN $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" xent --order 4 --held-out --nats "$EN" "$EN"
} >"$RAW/$CH-wall.txt"

{ header "cargo run -q --release -- ppl --orders 8 $EN $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" ppl --orders 8 "$EN" "$EN"
} >"$RAW/$CH-orders.txt"

{ header "cargo run -q --release -- ppl --orders 8 $HI $HI (in code/)" "$HI"
  nice -n "$NICE" "$TAAR" ppl --orders 8 "$HI" "$HI"
} >"$RAW/$CH-hindi-orders.txt"

{ header "cargo run -q --release -- ppl --order 4 --held-out $EN $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" ppl --order 4 --held-out "$EN" "$EN"
} >"$RAW/$CH-english.txt"

{ header "cargo run -q --release -- ppl --order 4 --held-out $HI $HI (in code/)" "$HI"
  nice -n "$NICE" "$TAAR" ppl --order 4 --held-out "$HI" "$HI"
} >"$RAW/$CH-hindi.txt"

{ header "cargo run -q --release -- ppl --words $EN $EN; ppl --words $HI $HI (in code/)" "$EN" "$HI"
  nice -n "$NICE" "$TAAR" ppl --words "$EN" "$EN"
  echo
  nice -n "$NICE" "$TAAR" ppl --words "$HI" "$HI"
} >"$RAW/$CH-words.txt"

{ header "cargo run -q --release -- ppl --order 4 --capitals --show $EN $T (in code/)" "$EN" "$CODE/$T"
  nice -n "$NICE" "$TAAR" ppl --order 4 --capitals --show "$EN" "$T"
} >"$RAW/$CH-telegram.txt"

{ header "cargo run -q --release -- ppl --loss 1.917 --bytes-a-piece 2.2; ppl --loss 2.965 --bytes-a-piece 5.6 (in code/)"
  nice -n "$NICE" "$TAAR" ppl --loss 1.917 --bytes-a-piece 2.2
  echo
  nice -n "$NICE" "$TAAR" ppl --loss 2.965 --bytes-a-piece 5.6
} >"$RAW/$CH-brochures.txt"

{ header "cargo run -q --release -- ppl --ppl 6.8 --bytes-a-piece 3.409 (in code/)"
  nice -n "$NICE" "$TAAR" ppl --ppl 6.8 --bytes-a-piece 3.409
} >"$RAW/$CH-practitioners.txt"

# Your turn 2
{ header "cargo run -q --release -- ppl --loss 2.31 --bytes-a-piece 4 (in code/)"
  nice -n "$NICE" "$TAAR" ppl --loss 2.31 --bytes-a-piece 4
} >"$RAW/$CH-yourturn.txt"

# the referees: python3's own cutting and word model, and wc -w on the
# held-out text. On the Mac, LC_ALL=C (its wc, in a UTF-8 locale, splits some
# Devanagari words); on Linux, plain wc -w (GNU wc with LC_ALL=C reads a byte
# of the letter tha as a space; section 8.4 and warstories-ch08.md)
if [ "$(uname -s)" = Darwin ]; then WC="env LC_ALL=C wc -w"; else WC="wc -w"; fi
{ header "python3 $REF --cuts / --words; tail -c N TEXT | $WC (in code/; $(python3 --version))" "$EN" "$HI"
  python3 "$HERE/referee.py" --cuts "$EN"
  python3 "$HERE/referee.py" --cuts "$HI"
  python3 "$HERE/referee.py" --words "$EN" "$EN"
  python3 "$HERE/referee.py" --words "$HI" "$HI"
  echo "wc -w, english.txt held-out: $(tail -c 73792 "$EN" | $WC | tr -d ' ')"
  echo "wc -w, hindi.txt held-out: $(tail -c 110688 "$HI" | $WC | tr -d ' ')"
} >"$RAW/$CH-referee.txt"

# the telegram's dear words in the novel (section 8.6)
{ header "grep -o -i -w WORD data/english.txt | wc -l (in code/)" "$EN"
  for w in today to-day dadu blessings stop; do
    echo "$w: $(grep -o -i -w "$w" "$EN" | wc -l | tr -d ' ')"
  done
} >"$RAW/$CH-novel-words.txt"

cd "$CODE"
{ header "cargo run -q --release -- --version (in code/)"
  nice -n "$NICE" "$TAAR" --version; } >"$RAW/$CH-version.txt"
{ header "cargo test -q --release (in code/)"
  nice -n "$NICE" cargo test -q --release -j "$JOBS" 2>&1 | grep '^test result:' | head -n 1
} >"$RAW/$CH-test.txt"
{ header "cargo run -q --release -- quiz ch08 --key (in code/)" "$CODE/quiz/ch08.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz ch08 --key
} >"$RAW/$CH-quiz-key.txt"

# --- the fixed facts the chapter quotes ---
grep -q '^taar 0\.8\.0$' "$RAW/$CH-version.txt"
grep -q '^test result: ok\.' "$RAW/$CH-test.txt"
grep -q '^loss on the text it read: 1.105 nats a byte; on the held-out text: 1.274$' "$RAW/$CH-wall.txt"
grep -q '^    0        4.576               23.85        24.95' "$RAW/$CH-orders.txt"
grep -q '^    4        1.837                3.57         3.64        1464$' "$RAW/$CH-orders.txt"
grep -q '^    5        1.799                3.48         3.54        1257$' "$RAW/$CH-orders.txt"
grep -q '^    8        2.070                4.20         4.28' "$RAW/$CH-orders.txt"
grep -q '^    7        1.070                2.10         6.63' "$RAW/$CH-hindi-orders.txt"
grep -q '^the surprises add to 135579.586 bits: 1.837 bits a byte, 1.274 nats' "$RAW/$CH-english.txt"
grep -q '^words           12893          5.723        10.516        1464$' "$RAW/$CH-english.txt"
grep -q '^the surprises add to 147695.202 bits: 1.334 bits a byte' "$RAW/$CH-hindi.txt"
grep -q '^bytes          110688          1.000         1.334        2.52$' "$RAW/$CH-hindi.txt"
grep -q '^characters      43402          2.550         3.403       10.58$' "$RAW/$CH-hindi.txt"
grep -q '^words            8850         12.507        16.689      105655$' "$RAW/$CH-hindi.txt"
grep -q '^the surprises add to 184554.529 bits$' "$RAW/$CH-words.txt"
grep -q '^tokens          29340          2.515         6.290       78.25$' "$RAW/$CH-words.txt"
grep -q '^bytes           73792          1.000         2.501        5.66$' "$RAW/$CH-words.txt"
grep -q '^the surprises add to 166166.727 bits$' "$RAW/$CH-words.txt"
grep -q '^the surprises add to 209.478 bits: 3.325 bits a byte' "$RAW/$CH-telegram.txt"
grep -q '^  9  TODAY_                 6   34.448$' "$RAW/$CH-telegram.txt"
grep -q '^words              12          5.250        17.457      179920$' "$RAW/$CH-telegram.txt"
grep -q '^bits a byte: 2.766 / 2.200 = 1.257$' "$RAW/$CH-brochures.txt"
grep -q '^bits a byte: 4.278 / 5.600 = 0.764$' "$RAW/$CH-brochures.txt"
grep -q '^bits a byte: 2.766 / 3.409 = 0.811$' "$RAW/$CH-practitioners.txt"
grep -q '^bits a byte: 3.333 / 4.000 = 0.833$' "$RAW/$CH-yourturn.txt"
grep -q '^referee: data/english.txt held-out: 73792 bytes, 72760 characters, 12893 words$' "$RAW/$CH-referee.txt"
grep -q '^referee: data/hindi.txt held-out: 110688 bytes, 43402 characters, 8850 words$' "$RAW/$CH-referee.txt"
grep -q '184554.529 bits, 2.501 bits a byte' "$RAW/$CH-referee.txt"
grep -q '166166.727 bits, 1.501 bits a byte' "$RAW/$CH-referee.txt"
grep -q '^wc -w, english.txt held-out: 12893$' "$RAW/$CH-referee.txt"
grep -q '^wc -w, hindi.txt held-out: 8850$' "$RAW/$CH-referee.txt"
grep -q '^§8.1 the spike of 20, 1.671 bits a form .*2^1.671 = 3.18$' "$RAW/$CH-byhand.txt"
grep -q '^today: 0$' "$RAW/$CH-novel-words.txt"
grep -q '^to-day: 9$' "$RAW/$CH-novel-words.txt"
check_private "$RAW/$CH"-*.txt
echo "$CH: all runs match the book ($(rel "$RAW")/$CH-*.txt)"
