#!/bin/sh
# Chapter 13, "KL everywhere": reruns every run the chapter quotes and checks
# the fixed facts. For verifiers; a reader types the chapter's own commands
# (README.md).
#   sh code/ch13-kl-everywhere/run.sh
#   QUICK=1 sh code/ch13-kl-everywhere/run.sh
#   DATA=/elsewhere/code/data sh code/ch13-kl-everywhere/run.sh
# Writes results/raw/ch13-*.txt. Uses chapter 9's networks in code/lab/out/
# (ch09-english.net and ch09-capitals.net); one that is missing is trained
# first with chapter 9's recipe (seed 20130714; about 3 minutes and 1 minute on 4
# threads). Then about 13 minutes on the author's Mac: six students of
# 33,152 parameters (1 to 2.5 minutes each) and six tuned copies (20 seconds
# each). QUICK=1 trains a 6,000-step network into code/lab/out/ch13/quick/,
# runs every command on it with few steps (about 1 minute) and checks no
# fixed number.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
CH=ch13
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/$CH"
cd "$CODE"
if [ ! -s "$DATA/english.txt" ]; then
  echo "$CH: $(rel "$DATA/english.txt") is missing: run sh code/data/fetch.sh" >&2
  exit 1
fi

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
ln -sfn "$HERE" "$W/ch13-kl-everywhere"
ln -sfn "$CODE/ch01-the-price-of-a-word" "$W/ch01-the-price-of-a-word"
cd "$W"
EN=data/english.txt
TG=ch01-the-price-of-a-word/telegram.txt
START="Elizabeth "
S=$OUT/$CH

if [ "${QUICK:-0}" = 1 ]; then
  Q=$S/quick
  mkdir -p "$Q"
  nice -n "$NICE" "$TAAR" train --steps 6000 --save "$Q/quick.net" "$EN" | tail -n 1
  nice -n "$NICE" "$TAAR" distil --teacher "$Q/quick.net" --hard --steps 3000 --save "$Q/hard.net" "$EN" | tail -n 1
  nice -n "$NICE" "$TAAR" distil --teacher "$Q/quick.net" --steps 3000 --save "$Q/soft.net" "$EN" | tail -n 1
  nice -n "$NICE" "$TAAR" distil --teacher "$Q/quick.net" --first 66412 --steps 3000 "$EN" | tail -n 1
  nice -n "$NICE" "$TAAR" kl "$Q/quick.net" "$Q/soft.net" "$EN" | tee "$Q/$CH-kl.txt" | tail -n 1
  nice -n "$NICE" "$TAAR" tune --net "$Q/quick.net" --beta 0 --steps 300 --save "$Q/tuned-0.net" "$EN" | tail -n 1
  nice -n "$NICE" "$TAAR" tune --net "$Q/quick.net" --beta 0.25 --steps 300 "$EN" | tail -n 1
  nice -n "$NICE" "$TAAR" sample --net "$Q/tuned-0.net" --bytes 120 "$START" | head -n 2
  nice -n "$NICE" "$TAAR" distil --teacher "$Q/quick.net" --capitals --steps 300 "$EN" | tail -n 1
  nice -n "$NICE" "$TAAR" kl --whole "$Q/quick.net" "$Q/soft.net" "$TG" | tail -n 1
  (cd "$HERE" && python3 byhand.py --answers) | tail -n 3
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
NET=$N/ch09-english.net
CAPS=$N/ch09-capitals.net

{ header "python3 code/ch13-kl-everywhere/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } >"$RAW/$CH-byhand.txt"

# §13.2: Rohan's student, trained on the bytes that came; then measured
# against the teacher
{ header "cargo run -q --release -- distil --teacher $NET --hard --save $N/ch13-hard.net $EN (in code/)" "$EN" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" distil --teacher "$NET" --hard --save "$N/ch13-hard.net" "$EN"
} >"$RAW/$CH-hard.txt"
{ header "cargo run -q --release -- kl $NET $N/ch13-hard.net $EN (in code/)" "$EN" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" kl "$NET" "$N/ch13-hard.net" "$EN"
} >"$RAW/$CH-kl-hard.txt"

# §13.3: the same student trained on the teacher's chances
{ header "cargo run -q --release -- distil --teacher $NET --save $N/ch13-soft.net $EN (in code/)" "$EN" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" distil --teacher "$NET" --save "$N/ch13-soft.net" "$EN"
} >"$RAW/$CH-soft.txt"
{ header "cargo run -q --release -- kl $NET $N/ch13-soft.net $EN (in code/)" "$EN" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" kl "$NET" "$N/ch13-soft.net" "$EN"
} >"$RAW/$CH-kl-soft.txt"

# §13.4: a tenth of the training text, both ways
{ header "cargo run -q --release -- distil --teacher $NET [--hard] --first 66412 --save $N/ch13-{hard,soft}-tenth.net $EN (in code/)" "$EN" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" distil --teacher "$NET" --hard --first 66412 --save "$N/ch13-hard-tenth.net" "$EN"
  echo
  nice -n "$NICE" "$TAAR" distil --teacher "$NET" --first 66412 --save "$N/ch13-soft-tenth.net" "$EN"
} >"$RAW/$CH-tenth.txt"

# §13.4: a softer teacher, temperature 2
{ header "cargo run -q --release -- distil --teacher $NET --temperature 2 --save $N/ch13-soft-t2.net $EN (in code/)" "$EN" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" distil --teacher "$NET" --temperature 2 --save "$N/ch13-soft-t2.net" "$EN"
} >"$RAW/$CH-t2.txt"

# §13.7: the network tuned toward the house words, without the leash and
# with β = 0.25
{ header "cargo run -q --release -- tune --net $NET --beta 0 --save $N/ch13-tuned-0.net $EN (in code/)" "$EN" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" tune --net "$NET" --beta 0 --save "$N/ch13-tuned-0.net" "$EN"
} >"$RAW/$CH-tune-0.txt"
{ header "cargo run -q --release -- tune --net $NET --beta 0.25 --save $N/ch13-tuned-0.25.net $EN (in code/)" "$EN" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" tune --net "$NET" --beta 0.25 --save "$N/ch13-tuned-0.25.net" "$EN"
} >"$RAW/$CH-tune-0.25.txt"
{ header "cargo run -q --release -- tune --net $NET --beta B $EN, B = 0.1, 0.5, 1 (in code/)" "$EN" "$CODE/$NET"
  for b in 0.1 0.5 1; do
    nice -n "$NICE" "$TAAR" tune --net "$NET" --beta "$b" --save "$N/ch13-tuned-$b.net" "$EN"
    echo
  done
} >"$RAW/$CH-sweep.txt"

# §13.7: what each copy writes, the same seed
{ header "cargo run -q --release -- sample --net NET --bytes 240 \"$START\", NET = $NET and $N/ch13-tuned-{0,0.1,0.25}.net (in code/)" "$CODE/$NET"
  for f in "$NET" "$N/ch13-tuned-0.net" "$N/ch13-tuned-0.1.net" "$N/ch13-tuned-0.25.net"; do
    echo "== $f"
    nice -n "$NICE" "$TAAR" sample --net "$f" --bytes 240 "$START"
    echo
  done
} >"$RAW/$CH-samples.txt"

# §13.8: the tuned copy judged against the original, in both orders
{ header "cargo run -q --release -- kl $NET $N/ch13-tuned-0.25.net $EN; the same with the two networks swapped (in code/)" "$EN" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" kl "$NET" "$N/ch13-tuned-0.25.net" "$EN"
  echo
  nice -n "$NICE" "$TAAR" kl "$N/ch13-tuned-0.25.net" "$NET" "$EN"
} >"$RAW/$CH-judge.txt"

# §13.9: a student of the capitals network, and the telegram priced by both
{ header "cargo run -q --release -- distil --teacher $CAPS --capitals --save $N/ch13-capitals.net $EN; kl --whole $CAPS $N/ch13-capitals.net $TG (in code/)" "$EN" "$CODE/$TG" "$CODE/$CAPS"
  nice -n "$NICE" "$TAAR" distil --teacher "$CAPS" --capitals --save "$N/ch13-capitals.net" "$EN"
  echo
  nice -n "$NICE" "$TAAR" kl --whole "$CAPS" "$N/ch13-capitals.net" "$TG"
} >"$RAW/$CH-telegram.txt"

# Your turn
{ header "cargo run -q --release -- distil --teacher $NET --temperature 2 --first 66412 $EN; tune --net $NET --beta 0.25 --words darcy $EN (in code/)" "$EN" "$CODE/$NET"
  nice -n "$NICE" "$TAAR" distil --teacher "$NET" --temperature 2 --first 66412 "$EN"
  echo
  nice -n "$NICE" "$TAAR" tune --net "$NET" --beta 0.25 --words darcy "$EN"
} >"$RAW/$CH-yourturn.txt"

cd "$CODE"
{ header "cargo run -q --release -- --version (in code/)"
  nice -n "$NICE" "$TAAR" --version; } >"$RAW/$CH-version.txt"
{ header "cargo test -q --release (in code/)"
  nice -n "$NICE" cargo test -q --release -j "$JOBS" 2>&1 | grep '^test result:' | head -n 1
} >"$RAW/$CH-test.txt"
{ header "cargo run -q --release -- quiz ch13 --key (in code/)" "$CODE/quiz/ch13.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz ch13 --key
} >"$RAW/$CH-quiz-key.txt"

# --- the fixed facts the chapter quotes ---
grep -q '^taar 0\.13\.0$' "$RAW/$CH-version.txt"
grep -q '^test result: ok\.' "$RAW/$CH-test.txt"
grep -qxF 'Mitali'\''s slip: 2.044 bits a byte (held-out, a student of 33152 parameters, the bytes that came), english.txt last 10%, 73792 bytes; KL(teacher ‖ student) 0.542 bits a byte' "$RAW/$CH-hard.txt"
grep -qxF 'Mitali'\''s slip: 2.056 bits a byte (held-out, a student of 33152 parameters, the teacher'\''s chances at temperature 1), english.txt last 10%, 73792 bytes; KL(teacher ‖ student) 0.514 bits a byte' "$RAW/$CH-soft.txt"
grep -qxF 'Mitali'\''s slip: 3.030 bits a byte (held-out, a student of 33152 parameters, the bytes that came), english.txt last 10%, 73792 bytes; KL(teacher ‖ student) 1.502 bits a byte' "$RAW/$CH-tenth.txt"
grep -qxF 'Mitali'\''s slip: 2.264 bits a byte (held-out, a student of 33152 parameters, the teacher'\''s chances at temperature 1), english.txt last 10%, 73792 bytes; KL(teacher ‖ student) 0.707 bits a byte' "$RAW/$CH-tenth.txt"
grep -qxF 'Mitali'\''s slip: 2.099 bits a byte (held-out, a student of 33152 parameters, the teacher'\''s chances at temperature 2), english.txt last 10%, 73792 bytes; KL(teacher ‖ student) 0.568 bits a byte' "$RAW/$CH-t2.txt"
grep -qxF 'Mitali'\''s slip: reward 0.2310 a byte, KL(tuned ‖ original) 4.7288 bits a byte (β = 0), 9.507 bits a byte on english.txt held-out, 73792 bytes' "$RAW/$CH-tune-0.txt"
grep -qxF 'the best rows, worked out (original × 2^(reward / β)): reward 0.0609 a byte, KL 0.1262 bits a byte, reward − β × KL +0.0294, 1.903 bits a byte' "$RAW/$CH-tune-0.25.txt"
grep -qxF 'Mitali'\''s slip: reward 0.0597 a byte, KL(tuned ‖ original) 0.1231 bits a byte (β = 0.25), 1.900 bits a byte on english.txt held-out, 73792 bytes' "$RAW/$CH-tune-0.25.txt"
grep -qxF 'Mitali'\''s slip: reward 0.1636 a byte, KL(tuned ‖ original) 0.7958 bits a byte (β = 0.1), 2.548 bits a byte on english.txt held-out, 73792 bytes' "$RAW/$CH-sweep.txt"
grep -qxF 'Mitali'\''s slip: reward 0.0259 a byte, KL(tuned ‖ original) 0.0190 bits a byte (β = 0.5), 1.838 bits a byte on english.txt held-out, 73792 bytes' "$RAW/$CH-sweep.txt"
grep -qxF 'Mitali'\''s slip: reward 0.0158 a byte, KL(tuned ‖ original) 0.0035 bits a byte (β = 1), 1.827 bits a byte on english.txt held-out, 73792 bytes' "$RAW/$CH-sweep.txt"
grep -qxF 'the same first guess: 89.6% of the bytes' "$RAW/$CH-judge.txt"
grep -qxF 'Mitali'\''s slip: 2.058 bits a byte (held-out, a student of 33152 parameters, the teacher'\''s chances at temperature 1), english.txt last 10%, 73792 bytes; KL(teacher ‖ student) 0.353 bits a byte' "$RAW/$CH-telegram.txt"
grep -qxF 'bits a byte on the text: first 4.421, second 4.112' "$RAW/$CH-telegram.txt"
grep -qxF 'Mitali'\''s slip: 0.8174 bits a byte (KL(ch09-capitals.net ‖ ch13-capitals.net)), telegram.txt whole, 56 bytes; 4.421 and 4.112 bits a byte on the text' "$RAW/$CH-telegram.txt"
grep -qxF 'Mitali'\''s slip: 2.267 bits a byte (held-out, a student of 33152 parameters, the teacher'\''s chances at temperature 2), english.txt last 10%, 73792 bytes; KL(teacher ‖ student) 0.720 bits a byte' "$RAW/$CH-yourturn.txt"
grep -qxF 'Mitali'\''s slip: reward 0.0434 a byte, KL(tuned ‖ original) 0.0953 bits a byte (β = 0.25), 1.883 bits a byte on english.txt held-out, 73792 bytes' "$RAW/$CH-yourturn.txt"
grep -qxF 'the same first guess: 72.1% of the bytes' "$RAW/$CH-kl-hard.txt"
grep -qxF 'KL(second ‖ first): 0.7547 bits a byte, 0.5231 nats (weighed by the second'\''s chances)' "$RAW/$CH-kl-soft.txt"
grep -qxF 'Elizabeth news, rative news. Nethy news necessarily ray near rather never ray. You news returned, news? rationally rain news naxkneman long respect recomprehend raid news. As newhims news, ratural resentment ray repeatedly news return towards' "$RAW/$CH-samples.txt"
grep -qF '§13.7 held-out positions where some byte earns 1: 18100 of 73792' "$RAW/$CH-byhand.txt"
check_private "$RAW/$CH"-*.txt
echo "$CH: all runs match the book ($(rel "$RAW")/$CH-*.txt)"
