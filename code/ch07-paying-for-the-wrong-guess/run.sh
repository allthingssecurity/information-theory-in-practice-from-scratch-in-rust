#!/bin/sh
# Chapter 7, "Paying for the wrong guess": reruns every run the chapter
# quotes and checks the fixed facts. For verifiers; a reader types the
# chapter's own commands (README.md).
#   sh code/ch07-paying-for-the-wrong-guess/run.sh
#   DATA=/elsewhere/code/data sh code/ch07-paying-for-the-wrong-guess/run.sh
# Writes results/raw/ch07-*.txt. About a minute on the author's Mac.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
CH=ch07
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
ln -sfn "$HERE" "$W/ch07-paying-for-the-wrong-guess"
cd "$W"
EN=data/english.txt
HI=data/hindi.txt
T=ch01-the-price-of-a-word/telegram.txt
F=ch07-paying-for-the-wrong-guess/family.txt
M=ch07-paying-for-the-wrong-guess/market.txt
REF=ch07-paying-for-the-wrong-guess/referee.py

{ header "python3 code/ch07-paying-for-the-wrong-guess/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } >"$RAW/$CH-byhand.txt"

# the wall from chapter 6: the longer the context, the thinner the rows
{ header "cargo run -q --release -- ctx --orders 8 $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" ctx --orders 8 "$EN"
} >"$RAW/$CH-wall.txt"

{ header "cargo run -q --release -- xent --lines $M $F (in code/)" "$CODE/$M" "$CODE/$F"
  nice -n "$NICE" "$TAAR" xent --lines "$M" "$F"
} >"$RAW/$CH-family.txt"

{ header "cargo run -q --release -- xent --lines $F $M (in code/)" "$CODE/$F" "$CODE/$M"
  nice -n "$NICE" "$TAAR" xent --lines "$F" "$M"
} >"$RAW/$CH-market.txt"

{ header "cargo run -q --release -- xent $HI $EN (in code/)" "$HI" "$EN"
  nice -n "$NICE" "$TAAR" xent "$HI" "$EN"
} >"$RAW/$CH-unseen.txt"

{ header "cargo run -q --release -- xent --order 0 $HI $EN; xent --order 0 $EN $HI (in code/)" "$HI" "$EN"
  nice -n "$NICE" "$TAAR" xent --order 0 "$HI" "$EN"
  echo
  nice -n "$NICE" "$TAAR" xent --order 0 "$EN" "$HI"
} >"$RAW/$CH-novels.txt"

{ header "cargo run -q --release -- xent --order 4 --held-out BOOK TEXT, for the four pairs of $EN and $HI (in code/)" "$EN" "$HI"
  for b in "$EN" "$HI"; do
    for t in "$EN" "$HI"; do
      echo "# xent --order 4 --held-out $b $t"
      nice -n "$NICE" "$TAAR" xent --order 4 --held-out "$b" "$t"
      echo
    done
  done
} >"$RAW/$CH-frozen.txt"

# the same held-out bytes as files of their own, chapter 6's model starting
# empty: what Rohan's frozen model saves
{ header "tail -c 73792 $EN > lab/out/english-held-out.txt; tail -c 110688 $HI > lab/out/hindi-held-out.txt; cargo run -q --release -- ctx --encode lab/out/english-held-out.txt lab/out/english-held-out.ctx; the same for hindi-held-out.txt (in code/)" "$EN" "$HI"
  mkdir -p lab/out
  tail -c 73792 "$EN" >lab/out/english-held-out.txt
  tail -c 110688 "$HI" >lab/out/hindi-held-out.txt
  nice -n "$NICE" "$TAAR" ctx --encode lab/out/english-held-out.txt lab/out/english-held-out.ctx
  echo
  nice -n "$NICE" "$TAAR" ctx --encode lab/out/hindi-held-out.txt lab/out/hindi-held-out.ctx
} >"$RAW/$CH-alone.txt"

{ header "cargo run -q --release -- xent --capitals $EN $T (in code/)" "$EN" "$CODE/$T"
  nice -n "$NICE" "$TAAR" xent --capitals "$EN" "$T"
  echo
  echo "# xent --capitals $HI $T"
  nice -n "$NICE" "$TAAR" xent --capitals "$HI" "$T"
} >"$RAW/$CH-telegram.txt"

{ header "cargo run -q --release -- xent --untrained --nats $EN; xent --untrained --nats $HI (in code/)" "$EN" "$HI"
  nice -n "$NICE" "$TAAR" xent --untrained --nats "$EN"
  echo
  nice -n "$NICE" "$TAAR" xent --untrained --nats "$HI"
} >"$RAW/$CH-untrained.txt"

{ header "cargo run -q --release -- xent --order 4 --held-out --nats $EN $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" xent --order 4 --held-out --nats "$EN" "$EN"
} >"$RAW/$CH-loss.txt"

# Your turn: the frozen model with 8 bytes known
{ header "cargo run -q --release -- xent --order 8 --held-out --nats $EN $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" xent --order 8 --held-out --nats "$EN" "$EN"
} >"$RAW/$CH-yourturn.txt"

{ header "python3 $REF --lines / --capitals / --order 4 (in code/; $(python3 --version))" "$CODE/$M" "$CODE/$F" "$EN" "$HI" "$CODE/$T"
  python3 "$HERE/referee.py" --lines "$M" "$F"
  python3 "$HERE/referee.py" --lines "$F" "$M"
  python3 "$HERE/referee.py" --capitals "$EN" "$T"
  nice -n "$NICE" python3 "$HERE/referee.py" --order 4 "$EN" "$EN"
  nice -n "$NICE" python3 "$HERE/referee.py" --order 4 "$EN" "$HI"
} >"$RAW/$CH-referee.txt"

cd "$CODE"
{ header "cargo run -q --release -- --version (in code/)"
  nice -n "$NICE" "$TAAR" --version; } >"$RAW/$CH-version.txt"
{ header "cargo test -q --release (in code/)"
  nice -n "$NICE" cargo test -q --release -j "$JOBS" 2>&1 | grep '^test result:' | head -n 1
} >"$RAW/$CH-test.txt"
{ header "cargo run -q --release -- quiz ch07 --key (in code/)" "$CODE/quiz/ch07.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz ch07 --key
} >"$RAW/$CH-quiz-key.txt"
{ header "cargo run -q --release -- quiz part3-review --key (in code/)" "$CODE/quiz/part3-review.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz part3-review --key
} >"$RAW/$CH-quiz-part3-key.txt"

# --- the fixed facts the chapter quotes ---
grep -q '^taar 0\.7\.0$' "$RAW/$CH-version.txt"
grep -q '^test result: ok\.' "$RAW/$CH-test.txt"
grep -q '^    8    338856   180535 (24.5%)   0.602 bits a byte   2.261 bits a byte$' "$RAW/$CH-wall.txt"
grep -q '^cross-entropy: 2.250 bits a message' "$RAW/$CH-family.txt"
grep -q '^KL divergence: 0.500 bits a message' "$RAW/$CH-family.txt"
grep -q '^coded with the book.s counts: 20 binary digits; with its own counts: 16; 4 more$' "$RAW/$CH-family.txt"
grep -q '^read back with the book.s counts: 8 messages, the same as the text$' "$RAW/$CH-family.txt"
grep -q '^cross-entropy: 2.375 bits a message' "$RAW/$CH-market.txt"
grep -q '^KL divergence: 0.625 bits a message' "$RAW/$CH-market.txt"
grep -q '^cross-entropy: no finite number: 48 of the text.s 96 different bytes never appear in hindi.txt$' "$RAW/$CH-unseen.txt"
grep -q '^coded with the model.s chances: 9971822 binary digits' "$RAW/$CH-novels.txt"
grep -q '^cross-entropy: 13.514 bits a byte' "$RAW/$CH-novels.txt"
grep -q '^KL divergence: 8.985 bits a byte' "$RAW/$CH-novels.txt"
grep -q '^cross-entropy: 14.697 bits a byte' "$RAW/$CH-novels.txt"
grep -q '^KL divergence: 11.110 bits a byte' "$RAW/$CH-novels.txt"
[ "$(grep -c '^read back: .*the same as the text$' "$RAW/$CH-novels.txt")" = 2 ]
grep -q '^cross-entropy: 1.837 bits a byte' "$RAW/$CH-frozen.txt"
grep -q '^cross-entropy: 14.779 bits a byte' "$RAW/$CH-frozen.txt"
grep -q '^cross-entropy: 10.773 bits a byte' "$RAW/$CH-frozen.txt"
grep -q '^cross-entropy: 1.334 bits a byte' "$RAW/$CH-frozen.txt"
grep -q '^coded with the model.s chances: 1635897 binary digits' "$RAW/$CH-frozen.txt"
[ "$(grep -c '^read back: .*the same as the text$' "$RAW/$CH-frozen.txt")" = 4 ]
grep -q '^coded text: 182382 binary digits in 22798 bytes' "$RAW/$CH-alone.txt"
grep -q '^    1     7379  3.431$' "$RAW/$CH-alone.txt"
grep -q '^   10     7380  2.238$' "$RAW/$CH-alone.txt"
grep -q '^coded text: 156169 binary digits in 19522 bytes' "$RAW/$CH-alone.txt"
grep -q '^    1    11068  1.610$' "$RAW/$CH-alone.txt"
grep -q '^  15      1  0.016   5.977 bits         0   never seen       no number  5$' "$RAW/$CH-telegram.txt"
grep -q '^   3      5  0.079   3.655 bits         7   17.271 bits      +13.615  A$' "$RAW/$CH-telegram.txt"
grep -q '^entropy:       4.004 bits a byte .*252.276 bits in all$' "$RAW/$CH-telegram.txt"
grep -q '^cross-entropy: 4.644 bits a byte .*292.595 bits in all$' "$RAW/$CH-telegram.txt"
grep -q '^KL divergence: 0.640 bits a byte .*40.319 bits in all$' "$RAW/$CH-telegram.txt"
grep -q '^coded with the book.s counts: 294 binary digits; with its own counts: 253; 41 more$' "$RAW/$CH-telegram.txt"
grep -q '^  15      1  0.016   5.977 bits        23   14.970 bits       +8.992  5$' "$RAW/$CH-telegram.txt"
grep -q '^cross-entropy: no finite number: 3 of the text.s 21 different bytes never appear in hindi.txt$' "$RAW/$CH-telegram.txt"
[ "$(grep -c '^loss: 8.000 × 0.6931 = 5.545 nats a byte' "$RAW/$CH-untrained.txt")" = 2 ]
grep -q '^loss on the text it read: 1.105 nats a byte; on the held-out text: 1.274$' "$RAW/$CH-loss.txt"
grep -q '^loss on the text it read: 0.473 nats a byte; on the held-out text: 1.435$' "$RAW/$CH-yourturn.txt"
grep -q '^referee: 8 symbols; entropy 1.750 bits a message (14.000 in all), cross-entropy 2.250 (18.000 in all), KL divergence 0.500' "$RAW/$CH-referee.txt"
grep -q '^referee: 63 symbols; entropy 4.004 bits a byte (252.276 in all), cross-entropy 4.644 (292.595 in all), KL divergence 0.640 (40.319 in all)$' "$RAW/$CH-referee.txt"
grep -q '^referee: order 4, read 664122 bytes, fixed; the held-out 73792 bytes: 135579.6 bits' "$RAW/$CH-referee.txt"
grep -q '^referee: order 4, read 664122 bytes, fixed; the held-out 110688 bytes: 1635895.1 bits' "$RAW/$CH-referee.txt"
grep -q 'the surprises add to 135579.6 bits$' "$RAW/$CH-frozen.txt"
grep -q 'the surprises add to 1635895.1 bits$' "$RAW/$CH-frozen.txt"
grep -q '^§7.2 the family.s day by the merchants. book: 18 bits, 2.250 bits a form' "$RAW/$CH-byhand.txt"
grep -q '^§7.5 the English held-out 73,792 bytes: 182,382 digits starting empty.*0.634 saved' "$RAW/$CH-byhand.txt"
check_private "$RAW/$CH"-*.txt
echo "$CH: all runs match the book ($(rel "$RAW")/$CH-*.txt)"
