#!/bin/sh
# Chapter 11, "Why Hindi costs more": reruns every run the chapter quotes and
# checks the fixed facts. For verifiers; a reader types the chapter's own
# commands (README.md).
#   sh code/ch11-why-hindi-costs-more/run.sh
#   DATA=/elsewhere/code/data sh code/ch11-why-hindi-costs-more/run.sh
#   TIKTOKEN_PYTHON=../tiktoken-venv/bin/python FLORES=../flores200_dataset \
#     sh code/ch11-why-hindi-costs-more/run.sh
# Writes results/raw/ch11-*.txt. About a minute on the author's Mac. The
# tiktoken referee runs only where TIKTOKEN_PYTHON (or python3) can import
# tiktoken (code/referees/tiktoken/README.md); without it, the step says so
# and the saved results/raw/ch11-tiktoken.txt is left as it is. If
# TIKTOKEN_PYTHON is set and cannot import tiktoken, run.sh stops.
set -e
# the paths given are from where run.sh was started; run.sh changes folder
abs() { case $1 in /*) echo "$1" ;; *) echo "$(cd "$(dirname "$1")" && pwd)/$(basename "$1")" ;; esac; }
if [ -n "${TIKTOKEN_PYTHON:-}" ]; then
  [ -e "$TIKTOKEN_PYTHON" ] || { echo "ch11: TIKTOKEN_PYTHON=$TIKTOKEN_PYTHON does not exist" >&2; exit 1; }
  TIKTOKEN_PYTHON=$(abs "$TIKTOKEN_PYTHON")
fi
if [ -n "${FLORES:-}" ]; then
  [ -d "$FLORES" ] || { echo "ch11: FLORES=$FLORES is not a folder" >&2; exit 1; }
  FLORES=$(cd "$FLORES" && pwd)
fi
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
CH=ch11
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
# folders from there; a scratch folder with the same names makes the output
# the same.
W=$OUT/$CH/code
mkdir -p "$W"
ln -sfn "$DATA" "$W/data"
ln -sfn "$CODE/ch01-the-price-of-a-word" "$W/ch01-the-price-of-a-word"
ln -sfn "$HERE" "$W/ch11-why-hindi-costs-more"
ln -sfn "$CODE/referees" "$W/referees"
cd "$W"
EN=data/english.txt
HI=data/hindi.txt
C=ch11-why-hindi-costs-more
T=ch01-the-price-of-a-word/telegram.txt

{ header "python3 code/$C/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } >"$RAW/$CH-byhand.txt"

# section 11.2: the example worked by hand, and the exercise
{ header "cargo run -q --release -- bpe --merges 10 --train $C/stop.txt --show $C/stop.txt; the same for send.txt (in code/)" "$C/stop.txt" "$C/send.txt"
  nice -n "$NICE" "$TAAR" bpe --merges 10 --train "$C/stop.txt" --show "$C/stop.txt"
  echo
  nice -n "$NICE" "$TAAR" bpe --merges 20 --train "$C/send.txt" --show "$C/send.txt"
} >"$RAW/$CH-byhand-bpe.txt"

# section 11.4: learned from English only
{ header "cargo run -q --release -- bpe --merges 4000 --train $EN --held-out --sweep $EN $HI (in code/)" "$EN" "$HI"
  nice -n "$NICE" "$TAAR" bpe --merges 4000 --train "$EN" --held-out --sweep "$EN" "$HI"
} >"$RAW/$CH-english-only.txt"
{ header "cargo run -q --release -- bpe --merges 16000 --train $EN --held-out --sweep $EN $HI (in code/)" "$EN" "$HI"
  nice -n "$NICE" "$TAAR" bpe --merges 16000 --train "$EN" --held-out --sweep "$EN" "$HI"
} >"$RAW/$CH-bigger.txt"

# section 11.5: learned from both novels; the merges saved for the referee
{ header "cargo run -q --release -- bpe --merges 4000 --train $EN --train $HI --held-out --sweep $EN $HI (in code/)" "$EN" "$HI"
  nice -n "$NICE" "$TAAR" bpe --merges 4000 --train "$EN" --train "$HI" --held-out --sweep "$EN" "$HI"
} >"$RAW/$CH-both.txt"
nice -n "$NICE" "$TAAR" bpe --merges 4000 --train "$EN" --train "$HI" --held-out \
  --save merges-both.txt "$EN" >/dev/null
nice -n "$NICE" "$TAAR" bpe --merges 4000 --train "$EN" --held-out \
  --save merges-english.txt "$EN" >/dev/null

# the referee: python3 learns the same merges with code of its own
{ header "python3 $C/referee.py --merges 4000 --train $EN [--train $HI] --held-out --save referee-*.txt $EN $HI, then cmp with taar's merges-*.txt (in code/; $(python3 --version))" "$EN" "$HI"
  python3 "$HERE/referee.py" --merges 4000 --train "$EN" --held-out \
    --save referee-english.txt "$EN" "$HI"
  if cmp -s referee-english.txt merges-english.txt; then
    echo "merges, English only: the same 4000 as taar's"
  else
    echo "merges, English only: DIFFERENT from taar's"
  fi
  python3 "$HERE/referee.py" --merges 4000 --train "$EN" --train "$HI" --held-out \
    --save referee-both.txt "$EN" "$HI"
  if cmp -s referee-both.txt merges-both.txt; then
    echo "merges, both novels: the same 4000 as taar's"
  else
    echo "merges, both novels: DIFFERENT from taar's"
  fi
} >"$RAW/$CH-referee.txt"

# compressors on the held-out tails alone (section 11.5)
{ header "tail -c N TEXT | gzip -9 / xz -9 / bzip2 -9 | wc -c (in code/; $(gzip --version 2>&1 | head -n 1); $(xz --version 2>/dev/null | head -n 1); bzip2 1.0.8)" "$EN" "$HI"
  for f in "$EN:73792" "$HI:110688"; do
    p=${f%%:*}; n=${f##*:}
    printf '%s, last %s bytes:' "$p" "$n"
    for c in "$GZIP_CMD" "$XZ_CMD" "$BZIP2_CMD"; do
      if command -v "${c%% *}" >/dev/null 2>&1; then
        printf ' %s %s' "${c%% *}" "$(tail -c "$n" "$p" | nice -n "$NICE" $c | wc -c | tr -d ' ')"
      fi
    done
    echo
  done
} >"$RAW/$CH-gzip.txt"

# section 11.6: GPT-4o's sentence and तार, by taar's tokenizer that read both
{ header "cargo run -q --release -- bpe --merges 4000 --train $EN --train $HI --show $C/gpt-4o-hi.txt $C/gpt-4o-en.txt $C/taar.txt (in code/)" "$EN" "$HI" "$C/gpt-4o-hi.txt" "$C/gpt-4o-en.txt" "$C/taar.txt"
  nice -n "$NICE" "$TAAR" bpe --merges 4000 --train "$EN" --train "$HI" --show "$C/gpt-4o-hi.txt" "$C/gpt-4o-en.txt" "$C/taar.txt"
  echo
  echo "grep -o 'तार' $HI | wc -l"
  grep -o 'तार' "$HI" | wc -l | tr -d ' '
} >"$RAW/$CH-gpt-4o.txt"

# section 11.7: the bulletin pair, by taar's two tokenizers (each learned
# from the whole novels)
{ header "cargo run -q --release -- bpe --merges 4000 --train $EN [--train $HI] $C/bulletin-en.txt $C/bulletin-hi.txt (in code/)" "$EN" "$HI" "$C/bulletin-en.txt" "$C/bulletin-hi.txt"
  nice -n "$NICE" "$TAAR" bpe --merges 4000 --train "$EN" "$C/bulletin-en.txt" "$C/bulletin-hi.txt"
  echo
  nice -n "$NICE" "$TAAR" bpe --merges 4000 --train "$EN" --train "$HI" "$C/bulletin-en.txt" "$C/bulletin-hi.txt"
} >"$RAW/$CH-bulletins.txt"

# section 11.8: the telegram, in English and in Hindi
{ header "cargo run -q --release -- bpe --merges 4000 --train $EN [--train $HI] --show $T $C/telegram-hi.txt (in code/)" "$EN" "$HI" "$T" "$C/telegram-hi.txt"
  nice -n "$NICE" "$TAAR" bpe --merges 4000 --train "$EN" --show "$T" "$C/telegram-hi.txt"
  echo
  nice -n "$NICE" "$TAAR" bpe --merges 4000 --train "$EN" --train "$HI" --show "$T" "$C/telegram-hi.txt"
} >"$RAW/$CH-telegram.txt"

# section 11.9: the bulletins' bits by chapter 6's model, each novel read
{ header "cargo run -q --release -- ppl --order 4 $EN $C/bulletin-en.txt; ppl --order 4 $HI $C/bulletin-hi.txt (in code/)" "$EN" "$HI" "$C/bulletin-en.txt" "$C/bulletin-hi.txt"
  nice -n "$NICE" "$TAAR" ppl --order 4 "$EN" "$C/bulletin-en.txt"
  echo
  nice -n "$NICE" "$TAAR" ppl --order 4 "$HI" "$C/bulletin-hi.txt"
} >"$RAW/$CH-bulletin-bits.txt"

# Your turn 3: learned from the Hindi novel only
{ header "cargo run -q --release -- bpe --merges 4000 --train $HI --held-out $EN $HI (in code/)" "$EN" "$HI"
  nice -n "$NICE" "$TAAR" bpe --merges 4000 --train "$HI" --held-out "$EN" "$HI"
} >"$RAW/$CH-yourturn.txt"

# the public referee, optional: tiktoken in a venv outside the checkout
PY=${TIKTOKEN_PYTHON:-python3}
if "$PY" -c "import tiktoken" 2>/dev/null; then
  { header "python referees/tiktoken/count.py ... (in code/; $("$PY" --version), tiktoken from code/referees/tiktoken/README.md)" "$EN" "$HI" "$C/bulletin-en.txt" "$C/bulletin-hi.txt" "$T" "$C/telegram-hi.txt"
    nice -n "$NICE" "$PY" referees/tiktoken/count.py --held-out "$EN" "$HI"
    echo
    nice -n "$NICE" "$PY" referees/tiktoken/count.py "$EN" "$HI" "$C/bulletin-en.txt" "$C/bulletin-hi.txt"
    echo
    nice -n "$NICE" "$PY" referees/tiktoken/count.py --show "$T" "$C/telegram-hi.txt" "$C/gpt-4o-hi.txt" "$C/gpt-4o-en.txt" "$C/taar.txt"
  } >"$RAW/$CH-tiktoken.txt"
  grep -q '^tiktoken 0\.14\.0$' "$RAW/$CH-tiktoken.txt"
  grep -q '^  cl100k_base: 220 tokens' "$RAW/$CH-tiktoken.txt"
  grep -q '^  cl100k_base: 1041 tokens' "$RAW/$CH-tiktoken.txt"
  grep -q '^  o200k_base: 339 tokens' "$RAW/$CH-tiktoken.txt"
  grep -q '^  cl100k_base: 90 tokens' "$RAW/$CH-tiktoken.txt"
  grep -q '^  o200k_base: 31 tokens' "$RAW/$CH-tiktoken.txt"
  # Petrov and colleagues' FLORES-200 sentences, where FLORES names the
  # unpacked flores200_dataset folder (code/referees/tiktoken/README.md)
  if [ -n "${FLORES:-}" ] && [ -d "$FLORES/dev" ]; then
    ln -sfn "$FLORES" flores200_dataset
    { header "python referees/tiktoken/flores.py ../../flores200_dataset (in code/; $("$PY" --version); FLORES-200 from dl.fbaipublicfiles.com/nllb/flores200_dataset.tar.gz)" flores200_dataset/dev/eng_Latn.dev flores200_dataset/dev/hin_Deva.dev flores200_dataset/devtest/eng_Latn.devtest flores200_dataset/devtest/hin_Deva.devtest
      nice -n "$NICE" "$PY" referees/tiktoken/flores.py flores200_dataset
    } >"$RAW/$CH-flores.txt"
    grep -q '^  cl100k_base: English 25801 tokens, Hindi 123680: 4.794 times$' "$RAW/$CH-flores.txt"
  else
    echo "$CH: FLORES is not set: the FLORES-200 step is skipped; results/raw/$CH-flores.txt is the saved run" >&2
  fi
elif [ -n "${TIKTOKEN_PYTHON:-}" ]; then
  echo "$CH: TIKTOKEN_PYTHON=$PY cannot import tiktoken (code/referees/tiktoken/README.md)" >&2
  exit 1
else
  echo "$CH: tiktoken is not installed for $PY: the referee step is skipped" \
    "(code/referees/tiktoken/README.md); results/raw/$CH-tiktoken.txt is the saved run" >&2
fi

cd "$CODE"
{ header "cargo run -q --release -- --version (in code/)"
  nice -n "$NICE" "$TAAR" --version; } >"$RAW/$CH-version.txt"
{ header "cargo test -q --release (in code/)"
  nice -n "$NICE" cargo test -q --release -j "$JOBS" 2>&1 | grep '^test result:' | head -n 1
} >"$RAW/$CH-test.txt"
{ header "cargo run -q --release -- quiz ch11 --key (in code/)" "$CODE/quiz/ch11.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz ch11 --key
} >"$RAW/$CH-quiz-key.txt"
{ header "cargo run -q --release -- quiz part4-review --key (in code/)" "$CODE/quiz/part4-review.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz part4-review --key
} >"$RAW/$CH-part4-review-key.txt"

# --- the fixed facts the chapter quotes ---
grep -q '^taar 0\.11\.0$' "$RAW/$CH-version.txt"
grep -q '^test result: ok\.' "$RAW/$CH-test.txt"
grep -q '^stop.txt: 7 tokens$' "$RAW/$CH-byhand-bpe.txt"
grep -q '^  TO|_|TOP|_|STOP|_|STOP$' "$RAW/$CH-byhand-bpe.txt"
grep -q '^send.txt: 5 tokens$' "$RAW/$CH-byhand-bpe.txt"
grep -q '^the first merges: e_  th  er  d_  t_  in  s_  ,_  an  __$' "$RAW/$CH-english-only.txt"
grep -q '^  17263 tokens: 4.275 bytes a token, 4.215 characters a token, 1.339 tokens a word$' "$RAW/$CH-english-only.txt"
grep -q '^  109947 tokens: 1.007 bytes a token, 0.395 characters a token' "$RAW/$CH-english-only.txt"
grep -q '^  as a code, 12.055 bits a token: 2.820 bits a byte; read back: the same 73792 bytes$' "$RAW/$CH-english-only.txt"
grep -q '^   4000           4.215           0.395$' "$RAW/$CH-english-only.txt"
grep -q '^learned: 11440 merges' "$RAW/$CH-bigger.txt"
grep -q '^  11440           4.897           0.395$' "$RAW/$CH-bigger.txt"
grep -q '^the first merges: ‹224 164›  ‹224 165›  ा  े  क  e_' "$RAW/$CH-both.txt"
grep -q '^  19278 tokens: 3.828 bytes a token, 3.774 characters a token' "$RAW/$CH-both.txt"
grep -q '^  14221 tokens: 7.783 bytes a token, 3.052 characters a token' "$RAW/$CH-both.txt"
grep -q '^merges, English only: the same 4000 as taar' "$RAW/$CH-referee.txt"
grep -q '^merges, both novels: the same 4000 as taar' "$RAW/$CH-referee.txt"
grep -q '^  351 tokens: ' "$RAW/$CH-bulletins.txt"
grep -q '^  2590 tokens: ' "$RAW/$CH-bulletins.txt"
grep -q '^  377 tokens: ' "$RAW/$CH-bulletins.txt"
grep -q '^  467 tokens: ' "$RAW/$CH-bulletins.txt"
grep -q '^  71015 tokens: 1.039 bytes a token, 1.025 characters a token' "$RAW/$CH-yourturn.txt"
grep -q '^  12029 tokens: 9.202 bytes a token, 3.608 characters a token' "$RAW/$CH-yourturn.txt"
grep -q '^gpt-4o-hi.txt: 33 tokens$' "$RAW/$CH-gpt-4o.txt"
grep -q '^taar.txt: 1 token$' "$RAW/$CH-gpt-4o.txt"
grep -q '^76$' "$RAW/$CH-gpt-4o.txt"
grep -q '^telegram.txt: 62 tokens$' "$RAW/$CH-telegram.txt"
grep -q '^telegram-hi.txt: 156 tokens$' "$RAW/$CH-telegram.txt"
grep -q '^telegram-hi.txt: 29 tokens$' "$RAW/$CH-telegram.txt"
grep -q '^the surprises add to 3679.650 bits' "$RAW/$CH-bulletin-bits.txt"
grep -q '^the surprises add to 4405.614 bits' "$RAW/$CH-bulletin-bits.txt"
grep -q '^§11.2 16 bytes became 7 tokens' "$RAW/$CH-byhand.txt"
grep -q '^§11.7 characters × tokens a character: 1.278 × 3.703 = 4.732$' "$RAW/$CH-byhand.txt"
grep -q '^§11.9 bits a token, cl100k_base: English 3679.65 / 220 = 16.73, Hindi 4405.614 / 1,041 = 4.23; 16.73 / 4.23 = 3.95 times$' "$RAW/$CH-byhand.txt"
check_private "$RAW/$CH"-*.txt
echo "$CH: all runs match the book ($(rel "$RAW")/$CH-*.txt)"
