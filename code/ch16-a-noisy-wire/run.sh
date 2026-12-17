#!/bin/sh
# Chapter 16, "A noisy wire": reruns every run the chapter quotes and checks
# the fixed facts. For verifiers; a reader types the chapter's own commands
# (README.md).
#   sh code/ch16-a-noisy-wire/run.sh
#   QUICK=1 sh code/ch16-a-noisy-wire/run.sh
#   DATA=/elsewhere/code/data sh code/ch16-a-noisy-wire/run.sh
# Writes results/raw/ch16-*.txt. About 5 minutes on the author's Mac: the
# wire and the codes take seconds, the telegram sent 10,000 times about 15
# seconds, and each of the four trainings of chapter 10's small network
# (64 hidden numbers, 60,000 steps) about a minute. QUICK=1 runs every
# command once, the trainings for 3,000 steps, and checks no fixed number.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
CH=ch16
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/$CH"
cd "$CODE"
if [ ! -s "$DATA/english.txt" ]; then
  echo "$CH: $(rel "$DATA/english.txt") is missing: run sh code/data/fetch.sh" >&2
  exit 1
fi

nice -n "$NICE" cargo build -q --release -j "$JOBS"

# The reader stands in code/ and names data/english.txt and the chapters'
# folders from there. A scratch folder with the same names (copies, not
# links: nothing here can write to the texts) makes the output the same.
W=$OUT/$CH/code
rm -rf "$W"
mkdir -p "$W/data" "$W/lab/out"
cp "$DATA/english.txt" "$W/data/"
for d in ch01-the-price-of-a-word ch11-why-hindi-costs-more; do
  cp -R "$CODE/$d" "$W/$d"
done
cd "$W"
EN=data/english.txt
TG=ch01-the-price-of-a-word/telegram.txt
BEN=ch11-why-hindi-costs-more/bulletin-en.txt
L=lab/out

if [ "${QUICK:-0}" = 1 ]; then
  nice -n "$NICE" "$TAAR" ctx --encode "$BEN" "$L/bulletin.ctx" | tail -n 1
  nice -n "$NICE" "$TAAR" wire --at 2000 "$L/bulletin.ctx" "$L/bulletin-hit.ctx" | tail -n 1
  nice -n "$NICE" "$TAAR" wire --capacity | tail -n 1
  nice -n "$NICE" "$TAAR" wire --codes --digits 10000 | tail -n 1
  nice -n "$NICE" "$TAAR" wire --code hamming "$BEN" "$L/bulletin-hamming.txt" | tail -n 1
  nice -n "$NICE" "$TAAR" wire --compare "$BEN" "$L/bulletin-hamming.txt" | head -n 1
  nice -n "$NICE" "$TAAR" wire --telegram --from "$EN" --trials 100 "$TG" | tail -n 2
  for m in --full --forget ""; do
    nice -n "$NICE" "$TAAR" wire --signs $m --hidden 64 --steps 3000 "$EN" | tail -n 1
  done
  (cd "$HERE" && python3 byhand.py --answers) | tail -n 3
  echo "$CH: QUICK=1, short trainings; no fixed numbers checked"
  exit 0
fi

{ header "python3 code/ch16-a-noisy-wire/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } >"$RAW/$CH-byhand.txt"

# opening: the bulletin coded by chapter 6's model, one binary digit
# flipped, read back; the plain bulletin with the same digit flipped
{ header "cargo run -q --release -- ctx --encode $BEN $L/bulletin.ctx; wire --at 2000 ...; ctx --decode ...; wire --compare ... (in code/)" "$CODE/$BEN"
  nice -n "$NICE" "$TAAR" ctx --encode "$BEN" "$L/bulletin.ctx" | tail -n 2
  nice -n "$NICE" "$TAAR" wire --at 2000 "$L/bulletin.ctx" "$L/bulletin-hit.ctx"
  nice -n "$NICE" "$TAAR" ctx --decode "$L/bulletin-hit.ctx" "$L/bulletin-hit.txt"
  nice -n "$NICE" "$TAAR" wire --compare "$BEN" "$L/bulletin-hit.txt"
  echo
  echo "--- the bulletin as it arrived:"
  cat "$L/bulletin-hit.txt"
  echo
  echo "--- the plain bulletin, the same digit flipped:"
  nice -n "$NICE" "$TAAR" wire --at 2000 "$BEN" "$L/bulletin-plain-hit.txt"
  nice -n "$NICE" "$TAAR" wire --compare "$BEN" "$L/bulletin-plain-hit.txt"
} >"$RAW/$CH-wall.txt"

# §16.1: the telegram, one digit flipped, plain and coded; 15 becomes 17
{ header "cargo run -q --release -- wire --telegram --from $EN --at 140 $TG; wire --at 295 $TG ... (in code/)" "$EN" "$CODE/$TG"
  nice -n "$NICE" "$TAAR" wire --telegram --from "$EN" --at 140 "$TG"
  echo
  nice -n "$NICE" "$TAAR" wire --at 295 "$TG" "$L/telegram-295.txt"
  cat "$L/telegram-295.txt"
} >"$RAW/$CH-flip.txt"

# §16.1: the novel, plain and coded by chapter 6's model, digit 800,000
# flipped in each
{ header "cargo run -q --release -- wire --at 800000 on $EN and on its ctx file; ctx --decode; wire --compare (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" wire --at 800000 "$EN" "$L/novel-hit.txt"
  nice -n "$NICE" "$TAAR" wire --compare "$EN" "$L/novel-hit.txt"
  echo
  nice -n "$NICE" "$TAAR" ctx --encode "$EN" "$L/novel.ctx" | tail -n 2
  nice -n "$NICE" "$TAAR" wire --at 800000 "$L/novel.ctx" "$L/novel-hit.ctx"
  nice -n "$NICE" "$TAAR" ctx --decode "$L/novel-hit.ctx" "$L/novel-hit-ctx.txt"
  nice -n "$NICE" "$TAAR" wire --compare "$EN" "$L/novel-hit-ctx.txt"
} >"$RAW/$CH-novel.txt"

# §16.4: capacity, 1 − H(p)
{ header "cargo run -q --release -- wire --capacity (in code/)"
  nice -n "$NICE" "$TAAR" wire --capacity
} >"$RAW/$CH-capacity.txt"

# §16.5 to §16.8: every code against the same wire, p = 0.01 and p = 0.1
{ header "cargo run -q --release -- wire --codes; wire --codes --flip 0.1 (in code/)"
  nice -n "$NICE" "$TAAR" wire --codes
  echo
  nice -n "$NICE" "$TAAR" wire --codes --flip 0.1
} >"$RAW/$CH-codes.txt"

# §16.3 and §16.7: the bulletin through Hamming(7,4) and through a check digit
{ header "cargo run -q --release -- wire --code C $BEN ..., C = none, parity, hamming (in code/)" "$CODE/$BEN"
  for c in none parity hamming; do
    nice -n "$NICE" "$TAAR" wire --code "$c" "$BEN" "$L/bulletin-$c.txt"
    nice -n "$NICE" "$TAAR" wire --compare "$BEN" "$L/bulletin-$c.txt" | head -n 2
    echo
  done
} >"$RAW/$CH-bulletin.txt"

# §16.9: the telegram sent 10,000 times, five ways
{ header "cargo run -q --release -- wire --telegram --from $EN $TG (in code/)" "$EN" "$CODE/$TG"
  nice -n "$NICE" "$TAAR" wire --telegram --from "$EN" "$TG"
} >"$RAW/$CH-telegram.txt"

# §16.10: chapter 10's small network, its slopes sent three ways
for m in full forget memory; do
  case $m in full) f=--full ;; forget) f=--forget ;; memory) f= ;; esac
  { header "cargo run -q --release -- wire --signs ${f:+$f }--hidden 64 $EN (in code/)" "$EN"
    nice -n "$NICE" "$TAAR" wire --signs $f --hidden 64 "$EN"
  } >"$RAW/$CH-signs-$m.txt"
done

# Your turn 3: no memory, a block of 32
{ header "cargo run -q --release -- wire --signs --forget --block 32 --hidden 64 $EN (in code/)" "$EN"
  nice -n "$NICE" "$TAAR" wire --signs --forget --block 32 --hidden 64 "$EN"
  echo
  nice -n "$NICE" "$TAAR" wire --codes --flip 0.2
} >"$RAW/$CH-yourturn.txt"

cd "$CODE"
{ header "cargo run -q --release -- --version (in code/)"
  nice -n "$NICE" "$TAAR" --version; } >"$RAW/$CH-version.txt"
{ header "cargo test -q --release (in code/)"
  nice -n "$NICE" cargo test -q --release -j "$JOBS" 2>&1 | grep '^test result:' | head -n 1
} >"$RAW/$CH-test.txt"
{ header "cargo run -q --release -- quiz ch16 --key; quiz part5-review --key (in code/)" "$CODE/quiz/ch16.txt" "$CODE/quiz/part5-review.txt"
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz ch16 --key
  echo
  TAAR_QUIZ="$CODE/quiz" nice -n "$NICE" "$TAAR" quiz part5-review --key
} >"$RAW/$CH-quiz-key.txt"

# --- the fixed facts the chapter quotes ---
grep -q '^taar 0\.16\.0$' "$RAW/$CH-version.txt"
grep -q '^test result: ok\.' "$RAW/$CH-test.txt"
grep -q '^flipped: binary digit 2000 of 3960, in byte 250: 10111001 became 10111000$' "$RAW/$CH-wall.txt"
grep -q '^bytes that differ: 429 of 799; the first is byte 349$' "$RAW/$CH-wall.txt"
grep -q '^bytes that differ: 1 of 799; the first is byte 250$' "$RAW/$CH-wall.txt"
grep -q '^  arrived: MANY HAPPY RETURNC OF THE DAY' "$RAW/$CH-flip.txt"
grep -q '^  arrived: MANY HAPPY RETURNS OF THE DAY STOP 15 TODAY THAT YOUNG LAD, REJ$' "$RAW/$CH-flip.txt"
grep -q '^MANY HAPPY RETURNS OF THE DAY STOP 17 TODAY STOP BLESSINGS DADU$' "$RAW/$CH-flip.txt"
grep -q '^bytes that differ: 1 of 737914; the first is byte 100000$' "$RAW/$CH-novel.txt"
grep -q '^from the first to the end: 352031 bytes, 329024 of them differ$' "$RAW/$CH-novel.txt"
grep -q '^    0\.01       0\.0808       0\.9192$' "$RAW/$CH-capacity.txt"
grep -q '^     0\.1       0\.4690       0\.5310$' "$RAW/$CH-capacity.txt"
grep -q '^Hamming(7,4)  *0\.571 .* 0\.000832$' "$RAW/$CH-codes.txt"
grep -q '^repeat 3 times  *0\.333 .* 0\.000271$' "$RAW/$CH-codes.txt"
grep -q '^repeat 5 times  *0\.200 .* 0\.000015$' "$RAW/$CH-codes.txt"
grep -q '^a check digit after 7  *0\.875 .* 0\.010044$' "$RAW/$CH-codes.txt"
grep -q '^none  *1\.000 .* 0\.010056$' "$RAW/$CH-codes.txt"
grep -q '^coded, Hamming(7,4)  *371  *9003 of 10000  *2\.56$' "$RAW/$CH-telegram.txt"
grep -q '^plain  *504  *64 of 10000  *4\.86$' "$RAW/$CH-telegram.txt"
grep -q '^coded  *210  *1247 of 10000  *30\.77$' "$RAW/$CH-telegram.txt"
grep -q "^Mitali's slip: 2\.044 bits a byte .*slopes sent in full" "$RAW/$CH-signs-full.txt"
grep -q "^Mitali's slip: 3\.450 bits a byte .*no memory, 35232 binary digits" "$RAW/$CH-signs-forget.txt"
grep -q "^Mitali's slip: 2\.040 bits a byte .*with a memory, 35232 binary digits" "$RAW/$CH-signs-memory.txt"
grep -q "^Mitali's slip: 3\.613 bits a byte .*no memory, 49728 binary digits" "$RAW/$CH-yourturn.txt"
grep -q '^repeat 5 times  *0\.200 .* 0\.058207$' "$RAW/$CH-yourturn.txt"
grep -q '^\*\*ch16-9\.\*\*' "$RAW/$CH-quiz-key.txt"
grep -q '^\*\*p5-4\.\*\*' "$RAW/$CH-quiz-key.txt"
check_private "$RAW/$CH"-*.txt
echo "$CH: all runs match the book ($(rel "$RAW")/$CH-*.txt)"
