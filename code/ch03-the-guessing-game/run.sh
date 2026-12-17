#!/bin/sh
# Chapter 3, "The guessing game": reruns every run the chapter quotes and
# checks the fixed facts. For verifiers; a reader types the chapter's own
# commands (README.md).
#   sh code/ch03-the-guessing-game/run.sh
#   DATA=/elsewhere/code/data sh code/ch03-the-guessing-game/run.sh
# Writes results/raw/ch03-*.txt. About half a minute on the author's Mac.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
CH=ch03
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
# texts, wherever DATA is, and to the two chapter folders) makes the output
# the same.
W=$OUT/$CH/code
mkdir -p "$W"
ln -sfn "$DATA" "$W/data"
ln -sfn "$CODE/ch01-the-price-of-a-word" "$W/ch01-the-price-of-a-word"
ln -sfn "$HERE" "$W/ch03-the-guessing-game"
cd "$W"
EN=data/english.txt
HI=data/hindi.txt
T=ch01-the-price-of-a-word/telegram.txt
REF=ch03-the-guessing-game/referee.py

{ header "python3 code/ch03-the-guessing-game/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } >"$RAW/$CH-byhand.txt"

# the wall from chapter 2: one number for the novel, each byte on its own,
# and xz's file of the same novel (bytes: version-dependent)
{ header "cargo run -q --release -- entropy $EN | tail -n 1; xz -9 -T1 -c $EN | wc -c (in code/)" "$EN"
  echo "# version: $(xz --version 2>&1 | head -n 1)"
  nice -n "$NICE" "$TAAR" entropy "$EN" | tail -n 1
  nice -n "$NICE" $XZ_CMD "$EN" | wc -c | tr -d ' '
} >"$RAW/$CH-wall.txt"

for c in STAR Q T; do
  { header "cargo run -q --release -- guess --after $c $EN (in code/)" "$EN"
    nice -n "$NICE" "$TAAR" guess --after "$c" "$EN"
  } >"$RAW/$CH-after-$(echo "$c" | tr 'A-Z' 'a-z').txt"
done

{ header "cargo run -q --release -- entropy --order 3 --letters $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" entropy --order 3 --letters "$EN"
} >"$RAW/$CH-shannon.txt"

for k in 3 1; do
  { header "cargo run -q --release -- guess --order $k --from $EN $T (in code/)" "$EN" "$CODE/$T"
    nice -n "$NICE" "$TAAR" guess --order "$k" --from "$EN" "$T"
  } >"$RAW/$CH-telegram-$k.txt"
done

{ header "cargo run -q --release -- entropy --order 9 --letters $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" entropy --order 9 --letters "$EN"
} >"$RAW/$CH-order9.txt"

{ header "cargo run -q --release -- entropy --order 9 --letters --held-out $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" entropy --order 9 --letters --held-out "$EN"
} >"$RAW/$CH-heldout.txt"

{ header "cargo run -q --release -- entropy --order 3 FILE, for $EN and $HI (in code/)" "$EN" "$HI"
  nice -n "$NICE" "$TAAR" entropy --order 3 "$EN"
  nice -n "$NICE" "$TAAR" entropy --order 3 "$HI"
} >"$RAW/$CH-bytes.txt"

{ header "printf 'GOPAL DADU' | cargo run -q --release -- guess --order 2 --from $EN - (in code/)" "$EN"
  printf 'GOPAL DADU' | nice -n "$NICE" "$TAAR" guess --order 2 --from "$EN" -
} >"$RAW/$CH-yourturn.txt"
{ header "cargo run -q --release -- guess --after TH $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" guess --after TH "$EN"
} >"$RAW/$CH-after-th.txt"

# the referee: python3 counts the same windows with its own tools
{ header "python3 $REF [--letters] [--held-out] K FILE (in code/; $(python3 --version))" "$EN" "$HI"
  python3 "$HERE/referee.py" --letters 3 "$EN"
  python3 "$HERE/referee.py" --letters --held-out 9 "$EN"
  python3 "$HERE/referee.py" 3 "$EN"
  python3 "$HERE/referee.py" 3 "$HI"
} >"$RAW/$CH-referee.txt"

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
{ header "cargo run -q --release -- quiz ch03 --key (in code/)" "$CODE/quiz/ch03.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz ch03 --key
} >"$RAW/$CH-quiz-key.txt"

# --- the fixed facts the chapter quotes ---
grep -q '^taar 0\.3\.0$' "$RAW/$CH-version.txt"
grep -q '^test result: ok\.' "$RAW/$CH-test.txt"
grep -q '^Mitali.s slip: 4.529 bits a byte (order-0 entropy), english.txt, 737914 bytes$' "$RAW/$CH-wall.txt"
grep -q '^    11  11/17          1.545  0.628 bits   T$' "$RAW/$CH-after-star.txt"
grep -q '^     1  1/17          17.000  4.087 bits   V$' "$RAW/$CH-after-star.txt"
grep -q '^   648  648/649        1.002  0.002 bits   U$' "$RAW/$CH-after-q.txt"
grep -q '^    2      490  2.573$' "$RAW/$CH-shannon.txt"
grep -q '^Mitali.s slip: 1.941 bits a letter with 3 letters known' "$RAW/$CH-shannon.txt"
grep -q '^first guess right: 22 of 63' "$RAW/$CH-telegram-3.txt"
grep -q '^The telegram: 63 bytes; 52 guessed, 128.281 bits; 11 never seen' "$RAW/$CH-telegram-3.txt"
grep -q '^    9   342727  0.529$' "$RAW/$CH-order9.txt"
grep -q '^    2     2.575 bits           26 of 69419  2.563 bits$' "$RAW/$CH-heldout.txt"
grep -q '^    9     0.511 bits        34529 of 69419  0.656 bits$' "$RAW/$CH-heldout.txt"
grep -q '^    3     9093  1.972$' "$RAW/$CH-bytes.txt"
grep -q '^    1       97  1.918$' "$RAW/$CH-bytes.txt"
grep -q '2 letters known: 2.573 bits a letter$' "$RAW/$CH-referee.txt"
grep -q '9 letters known: 0.511 bits a letter on the first 90%; held-out: 34529 of 69419 never seen, the others 0.656' "$RAW/$CH-referee.txt"
grep -q '3 bytes known: 1.972 bits a byte$' "$RAW/$CH-referee.txt"
check_private "$RAW/$CH"-*.txt
echo "$CH: all runs match the book ($(rel "$RAW")/$CH-*.txt)"
