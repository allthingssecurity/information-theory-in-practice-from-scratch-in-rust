#!/bin/sh
# Chapter 2, "Average surprise": reruns every run the chapter quotes and
# checks the fixed facts. For verifiers; a reader types the chapter's own
# commands (README.md).
#   sh code/ch02-average-surprise/run.sh
#   DATA=/elsewhere/code/data sh code/ch02-average-surprise/run.sh
# Writes results/raw/ch02-*.txt. A few seconds on the author's Mac.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
CH=ch02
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
ln -sfn "$HERE" "$W/ch02-average-surprise"
cd "$W"
EN=data/english.txt
HI=data/hindi.txt
T=ch01-the-price-of-a-word/telegram.txt
S=ch01-the-price-of-a-word/spike.txt

{ header "python3 code/ch02-average-surprise/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } >"$RAW/$CH-byhand.txt"

# the wall: chapter 1's meter gives totals, which grow with the text
{ header "cargo run -q --release -- surprise --from data/english.txt $T; printf 'MANY HAPPY RETURNS OF THE DAY' | ... - (in code/)" \
    "$EN" "$CODE/$T"
  nice -n "$NICE" "$TAAR" surprise --from "$EN" "$T" | tail -n 2
  printf 'MANY HAPPY RETURNS OF THE DAY' | nice -n "$NICE" "$TAAR" surprise --from "$EN" - | tail -n 1
} >"$RAW/$CH-wall.txt"

{ header "cargo run -q --release -- entropy --lines $S (in code/)" "$CODE/$S"
  nice -n "$NICE" "$TAAR" entropy --lines "$S"
} >"$RAW/$CH-spike.txt"

{ header "cargo run -q --release -- entropy $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" entropy "$EN"
} >"$RAW/$CH-novel.txt"

{ header "cargo run -q --release -- entropy --capitals $EN $T (in code/)" \
    "$EN" "$CODE/$T"
  nice -n "$NICE" "$TAAR" entropy --capitals "$EN" "$T"
} >"$RAW/$CH-capitals.txt"

{ header "printf 'ARRIVED SAFELY' | cargo run -q --release -- entropy --capitals $EN - (in code/)" "$EN"
  printf 'ARRIVED SAFELY' | nice -n "$NICE" "$TAAR" entropy --capitals "$EN" - | tail -n 2
} >"$RAW/$CH-arrived.txt"

{ header "cargo run -q --release -- entropy --chars $HI (in code/)" "$HI"
  nice -n "$NICE" "$TAAR" entropy --chars "$HI"
} >"$RAW/$CH-hindi-chars.txt"

{ header "cargo run -q --release -- entropy --chars $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" entropy --chars "$EN"
} >"$RAW/$CH-english-chars.txt"

{ header "cargo run -q --release -- entropy $HI (in code/)" "$HI"
  nice -n "$NICE" "$TAAR" entropy "$HI"
} >"$RAW/$CH-hindi-bytes.txt"

{ header "printf 'तार' | cargo run -q --release -- entropy --chars $HI - (in code/)" "$HI"
  printf 'तार' | nice -n "$NICE" "$TAAR" entropy --chars "$HI" - | tail -n 2
} >"$RAW/$CH-taar-word.txt"

# the referees: python3 counts the same texts with its own tools, and the
# compressors squeeze them (sizes in bytes: version-dependent)
{ header "python3 ch02-average-surprise/referee.py [--capitals | --chars] FILE (in code/; $(python3 --version))" \
    "$EN" "$HI"
  python3 "$HERE/referee.py" "$EN"
  python3 "$HERE/referee.py" --capitals "$EN"
  python3 "$HERE/referee.py" --chars "$EN"
  python3 "$HERE/referee.py" "$HI"
  python3 "$HERE/referee.py" --chars "$HI"
} >"$RAW/$CH-referee.txt"

version() {
  case $1 in
    gzip) gzip --version 2>&1 | head -n 1 ;;
    bzip2) bzip2 --help 2>&1 | head -n 1 ;;
    xz) xz --version 2>&1 | head -n 1 ;;
  esac
}
{ header "gzip -9 -c FILE | wc -c, bzip2 -9 -c FILE | wc -c, xz -9 -T1 -c FILE | wc -c (in code/)" \
    "$EN" "$HI"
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

cd "$CODE"
{ header "cargo run -q --release -- --version (in code/)"
  nice -n "$NICE" "$TAAR" --version; } >"$RAW/$CH-version.txt"
{ header "cargo test -q --release (in code/)"
  nice -n "$NICE" cargo test -q --release -j "$JOBS" 2>&1 | grep '^test result:' | head -n 1
} >"$RAW/$CH-test.txt"
{ header "cargo run -q --release -- quiz ch02 --key (in code/)" "$CODE/quiz/ch02.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz ch02 --key
} >"$RAW/$CH-quiz-key.txt"

# --- the fixed facts the chapter quotes ---
grep -q '^taar 0\.2\.0$' "$RAW/$CH-version.txt"
grep -q '^test result: ok\.' "$RAW/$CH-test.txt"
grep -q '^The telegram: 63 bytes, 292.595 bits by these chances$' "$RAW/$CH-wall.txt"
grep -q '^The message: 29 bytes, 126.438 bits by these chances$' "$RAW/$CH-wall.txt"
grep -q '^Mitali.s slip: 1.671 bits a message (entropy), spike.txt, 20 messages$' "$RAW/$CH-spike.txt"
grep -q '^counted: data/english.txt, 737914 bytes, 96 different$' "$RAW/$CH-novel.txt"
grep -q '^   1   123079  0.167   2.584 bits       0.431 bits  space$' "$RAW/$CH-novel.txt"
grep -q '^equally likely: 96 different bytes would be log₂ 96 = 6.585 bits a byte$' "$RAW/$CH-novel.txt"
grep -q '^Mitali.s slip: 4.529 bits a byte (order-0 entropy), english.txt, 737914 bytes$' "$RAW/$CH-novel.txt"
grep -q '^Mitali.s slip: 4.410 bits a byte (order-0 entropy), english.txt, 737914 bytes$' "$RAW/$CH-capitals.txt"
grep -q '^The telegram: 63 bytes, 292.595 bits by these chances (4.644 bits a byte)$' "$RAW/$CH-capitals.txt"
grep -q '^The message: 14 bytes, 63.514 bits by these chances (4.537 bits a byte)$' "$RAW/$CH-arrived.txt"
grep -q '433989 characters in 1106879 bytes (2.550 bytes a character), 122 different$' "$RAW/$CH-hindi-chars.txt"
grep -q '^Mitali.s slip: 4.893 bits a character (order-0 entropy), hindi.txt, 433989 characters in 1106879 bytes (1.919 bits a byte)$' "$RAW/$CH-hindi-chars.txt"
grep -q '^Mitali.s slip: 4.475 bits a character (order-0 entropy), english.txt, 728714 characters in 737914 bytes (4.419 bits a byte)$' "$RAW/$CH-english-chars.txt"
grep -q '^   1   335977  0.304   1.720 bits       0.522 bits  byte 224$' "$RAW/$CH-hindi-bytes.txt"
grep -q '^Mitali.s slip: 3.586 bits a byte (order-0 entropy), hindi.txt, 1106879 bytes$' "$RAW/$CH-hindi-bytes.txt"
grep -q '^The message: 3 characters (9 bytes), 13.622 bits by these chances (4.541 bits a character)$' "$RAW/$CH-taar-word.txt"
grep -q 'english.txt, bytes, 737914 bytes, 96 different: 4.529 bits a byte$' "$RAW/$CH-referee.txt"
grep -q 'english.txt, capitals, 737914 bytes, 71 different: 4.410 bits a byte$' "$RAW/$CH-referee.txt"
grep -q 'hindi.txt, chars, 433989 characters, 122 different: 4.893 bits a character$' "$RAW/$CH-referee.txt"
grep -q 'hindi.txt, bytes, 1106879 bytes, 97 different: 3.586 bits a byte$' "$RAW/$CH-referee.txt"
grep -q '1.875 bits a form' "$RAW/$CH-byhand.txt"
grep -q 'added: 1.671 bits a form (the rounded rows add to 1.670)' "$RAW/$CH-byhand.txt"
grep -q '= 0.311 + 0.500 = 0.811 bits' "$RAW/$CH-byhand.txt"
grep -q '358.1 bits; the meter added 292.595: 65.5 bits too many' "$RAW/$CH-byhand.txt"
grep -q '= 9.147 bits a character, against 4.893' "$RAW/$CH-byhand.txt"
grep -q '^1.875 bits a form' "$RAW/$CH-quiz-key.txt"
check_private "$RAW/$CH"-*.txt
echo "$CH: all runs match the book ($(rel "$RAW")/$CH-*.txt)"
