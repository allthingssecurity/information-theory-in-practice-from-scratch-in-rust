#!/bin/sh
# Chapter 15, "What one thing tells about another": reruns every run the
# chapter quotes and checks the fixed facts. For verifiers; a reader types
# the chapter's own commands (README.md).
#   sh code/ch15-what-one-thing-tells/run.sh
#   QUICK=1 sh code/ch15-what-one-thing-tells/run.sh
#   DATA=/elsewhere/code/data sh code/ch15-what-one-thing-tells/run.sh
# Writes results/raw/ch15-*.txt. About a minute on the author's Mac: the
# counts take seconds, the matcher under a second, each of the five
# networks of 294 parameters about 7 seconds. QUICK=1 runs every command
# once with few epochs and checks no fixed number.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
CH=ch15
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
# folders from there. A scratch folder with the same names (copies of the
# texts, wherever DATA is, and of the chapter folders this chapter reads)
# makes the output the same. Copies, not links: nothing here can write to
# the texts.
W=$OUT/$CH/code
rm -rf "$W"
mkdir -p "$W/data"
cp "$DATA/english.txt" "$DATA/hindi.txt" "$W/data/"
for d in ch01-the-price-of-a-word ch11-why-hindi-costs-more ch15-what-one-thing-tells; do
  cp -R "$CODE/$d" "$W/$d"
done
cd "$W"
EN=data/english.txt
HI=data/hindi.txt
TG=ch01-the-price-of-a-word/telegram.txt
BEN=ch11-why-hindi-costs-more/bulletin-en.txt
BHI=ch11-why-hindi-costs-more/bulletin-hi.txt
F=ch15-what-one-thing-tells

if [ "${QUICK:-0}" = 1 ]; then
  nice -n "$NICE" "$TAAR" mi "$F/forms.tsv" | tail -n 1
  nice -n "$NICE" "$TAAR" mi --bytes "$EN" | tail -n 1
  nice -n "$NICE" "$TAAR" mi --figures "$BEN" "$BHI" | tail -n 1
  nice -n "$NICE" "$TAAR" match --epochs 30 "$F/words.tsv" | tail -n 1
  nice -n "$NICE" "$TAAR" match --bytes "$EN" | tail -n 1
  nice -n "$NICE" "$TAAR" plane --epochs 50 | tail -n 1
  nice -n "$NICE" "$TAAR" plane --act relu --epochs 50 | tail -n 1
  nice -n "$NICE" "$TAAR" mi --bytes --capitals "$EN" --show "$TG" | tail -n 1
  (cd "$HERE" && python3 byhand.py --answers) | tail -n 3
  echo "$CH: QUICK=1, few epochs; no fixed numbers checked"
  exit 0
fi

{ header "python3 code/ch15-what-one-thing-tells/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } >"$RAW/$CH-byhand.txt"

# opening: chapter 7's tool on the two bulletins
{ header "cargo run -q --release -- xent $BEN $BHI (in code/)" "$CODE/$BEN" "$CODE/$BHI"
  nice -n "$NICE" "$TAAR" xent "$BEN" "$BHI"
} >"$RAW/$CH-wall.txt"

# §15.2: sixteen forms, a town and a message each
{ header "cargo run -q --release -- mi $F/forms.tsv (in code/)" "$CODE/$F/forms.tsv"
  nice -n "$NICE" "$TAAR" mi "$F/forms.tsv"
} >"$RAW/$CH-forms.txt"

# §15.3: the byte before and the byte after, both novels, and the novel
# shuffled
{ header "cargo run -q --release -- mi --bytes TEXT, TEXT = $EN and $HI (in code/)" "$EN" "$HI"
  nice -n "$NICE" "$TAAR" mi --bytes "$EN"
  echo
  nice -n "$NICE" "$TAAR" mi --bytes "$HI"
} >"$RAW/$CH-bytes.txt"
{ header "cargo run -q --release -- mi --bytes --shuffle $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" mi --bytes --shuffle "$EN"
} >"$RAW/$CH-shuffled.txt"

# §15.4: the bulletins' figures, line by line
{ header "cargo run -q --release -- mi --figures $BEN $BHI (in code/)" "$CODE/$BEN" "$CODE/$BHI"
  nice -n "$NICE" "$TAAR" mi --figures "$BEN" "$BHI"
} >"$RAW/$CH-figures.txt"

# §15.6: the word matcher, trained on albums of 8; the counts as a matcher
{ header "cargo run -q --release -- match $F/words.tsv (in code/)" "$CODE/$F/words.tsv"
  nice -n "$NICE" "$TAAR" match "$F/words.tsv"
} >"$RAW/$CH-match.txt"
{ header "cargo run -q --release -- match --bytes $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" match --bytes "$EN"
} >"$RAW/$CH-match-bytes.txt"
# the byte pairs counted on the held-out tenth alone (the last 73,792 bytes,
# code/data/README.md), the text the albums above were cut from
mkdir -p lab/out
tail -c 73792 "$EN" >lab/out/heldout.txt
{ header "mkdir -p lab/out; tail -c 73792 $EN > lab/out/heldout.txt; cargo run -q --release -- mi --bytes lab/out/heldout.txt (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" mi --bytes lab/out/heldout.txt
} >"$RAW/$CH-heldout.txt"

# §15.8: the lamps, tanh and ReLU, and the same tanh network read finer
{ header "cargo run -q --release -- plane (in code/)"
  nice -n "$NICE" "$TAAR" plane
} >"$RAW/$CH-plane-tanh.txt"
{ header "cargo run -q --release -- plane --act relu (in code/)"
  nice -n "$NICE" "$TAAR" plane --act relu
} >"$RAW/$CH-plane-relu.txt"
{ header "cargo run -q --release -- plane --bins B, B = 300 and 3000; plane --act relu --bins 100 (in code/)"
  for b in 300 3000; do
    nice -n "$NICE" "$TAAR" plane --bins "$b"
    echo
  done
  nice -n "$NICE" "$TAAR" plane --act relu --bins 100
} >"$RAW/$CH-plane-bins.txt"

# §15.9: the telegram, pair by pair
{ header "cargo run -q --release -- mi --bytes --capitals $EN --show $TG (in code/)" "$EN" "$CODE/$TG"
  nice -n "$NICE" "$TAAR" mi --bytes --capitals "$EN" --show "$TG"
} >"$RAW/$CH-telegram.txt"

# Your turn 3: a matcher trained on albums of 2
{ header "cargo run -q --release -- match --album 2 $F/words.tsv (in code/)" "$CODE/$F/words.tsv"
  nice -n "$NICE" "$TAAR" match --album 2 "$F/words.tsv"
} >"$RAW/$CH-yourturn.txt"

cd "$CODE"
{ header "cargo run -q --release -- --version (in code/)"
  nice -n "$NICE" "$TAAR" --version; } >"$RAW/$CH-version.txt"
{ header "cargo test -q --release (in code/)"
  nice -n "$NICE" cargo test -q --release -j "$JOBS" 2>&1 | grep '^test result:' | head -n 1
} >"$RAW/$CH-test.txt"
{ header "cargo run -q --release -- quiz ch15 --key (in code/)" "$CODE/quiz/ch15.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz ch15 --key
} >"$RAW/$CH-quiz-key.txt"

# --- the fixed facts the chapter quotes ---
grep -q '^taar 0\.15\.0$' "$RAW/$CH-version.txt"
grep -q '^test result: ok\.' "$RAW/$CH-test.txt"
grep -q '^cross-entropy: no finite number: 44 of the text' "$RAW/$CH-wall.txt"
grep -q "^Mitali's slip: 0\.500 bits a pair (I(town; message)" "$RAW/$CH-forms.txt"
grep -q '^H(message | town): 1\.000 bits' "$RAW/$CH-forms.txt"
grep -q "^Mitali's slip: 1\.040 bits a byte .*english\.txt, 737914 bytes" "$RAW/$CH-bytes.txt"
grep -q "^Mitali's slip: 1\.669 bits a byte .*hindi\.txt, 1106879 bytes" "$RAW/$CH-bytes.txt"
grep -q "^Mitali's slip: 0\.005 bits a byte .*english\.txt shuffled" "$RAW/$CH-shuffled.txt"
grep -q "^Mitali's slip: 3\.189 bits a line" "$RAW/$CH-figures.txt"
grep -q '^      8    3\.000    0\.006 bits    2\.994 bits$' "$RAW/$CH-match.txt"
grep -q "^Mitali's slip: 7\.784 bits shown on albums of 256" "$RAW/$CH-match.txt"
grep -q "^Mitali's slip: 1\.050 bits shown on albums of 256" "$RAW/$CH-match-bytes.txt"
grep -q "^Mitali's slip: 1\.102 bits a byte .*heldout\.txt, 73792 bytes" "$RAW/$CH-heldout.txt"
grep -q "^Mitali's slip: 0\.949 bits a byte .*english\.txt, 737914 bytes" "$RAW/$CH-telegram.txt"
grep -q "^Mitali's slip: I(X;T) of layer 5 at epoch 3000: 2\.42 bits in 30 bins (tanh); 12\.00" "$RAW/$CH-plane-tanh.txt"
grep -q '^      7  0\.561 bits  12\.00 12\.00 11\.98 11\.14  9\.96' "$RAW/$CH-plane-tanh.txt"
grep -q "^Mitali's slip: I(X;T) of layer 5 at epoch 3000: 4\.20 bits in 30 bins (ReLU)" "$RAW/$CH-plane-relu.txt"
grep -q "^Mitali's slip: I(X;T) of layer 5 at epoch 3000: 5\.71 bits in 300 bins" "$RAW/$CH-plane-bins.txt"
grep -q "^Mitali's slip: I(X;T) of layer 5 at epoch 3000: 9\.55 bits in 3000 bins" "$RAW/$CH-plane-bins.txt"
grep -q "^Mitali's slip: the byte before told 48\.355 bits about the byte after, over 61 pairs" "$RAW/$CH-telegram.txt"
grep -q "^Mitali's slip: 7\.634 bits shown on albums of 256" "$RAW/$CH-yourturn.txt"
check_private "$RAW/$CH"-*.txt
echo "$CH: all runs match the book ($(rel "$RAW")/$CH-*.txt)"
