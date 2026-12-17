#!/bin/sh
# The pattern every chapter's run.sh follows. Copy it to
# code/chNN-slug/run.sh, set CH, and replace the runs in the middle with the
# chapter's own. Each run.sh:
#   - builds taar (release, niced, 2 jobs, the shared target folder) so the
#     Mac stays responsive;
#   - stops with a clear message if the texts are missing
#     (sh code/data/fetch.sh);
#   - reruns byhand.py --answers and every run the chapter quotes, each into
#     results/raw/chNN-NAME.txt under the header (env.sh, header): the
#     command as the chapter writes it, the machine, Rust, the build, each
#     input with its size and hash, the date; a run that measures time adds
#     the runs line and the timing warning (env.sh, timed_header) and
#     reports the median of RUNS runs with the fastest and slowest
#     (env.sh, timeit);
#   - checks the deterministic facts in those files (grep -q): a byte count,
#     bits a byte to three decimals, a round trip that decoded exactly, so a
#     run.sh that finishes means the chapter's facts still hold. Times are
#     recorded, never checked against a fixed number;
#   - refuses a results file that names the home folder, the login or the
#     host (env.sh, check_private).
# As written here it is a smoke test of the lab:
#   sh code/lab/run-template.sh          (writes results/raw/ch00-*.txt)
#   RESULTS=/some/scratch sh code/lab/run-template.sh
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
CH=${CH:-ch00}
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

# --- the chapter's runs (replace these) ---
{ header "taar --version"
  "$TAAR" --version; } >"$RAW/$CH-version.txt"
{ header "cargo test -q (in code/)"
  nice -n "$NICE" cargo test -q --release -j "$JOBS" 2>&1 | grep '^test result:' | head -n 1
} >"$RAW/$CH-test.txt"
# A referee: the compressors on the novel, sizes in bytes (deterministic)
# and one timed run (the median of RUNS).
{ header "gzip -9 / bzip2 -9 / xz -9 -T1 / zstd -19 -T1 on english.txt, bytes out" "$DATA/english.txt"
  for c in "$GZIP_CMD" "$BZIP2_CMD" "$XZ_CMD" "$ZSTD_CMD"; do
    if command -v "${c%% *}" >/dev/null 2>&1; then
      printf '%-22s %s\n' "$c" "$(nice -n "$NICE" $c "$DATA/english.txt" | wc -c | tr -d ' ')"
    else
      printf '%-22s %s\n' "$c" "not installed"
    fi
  done
} >"$RAW/$CH-compressors.txt"
{ header "xz -9 -T1 -c english.txt | wc -c" "$DATA/english.txt"
  timed_header "$RUNS"
  timeit "$RUNS" sh -c "$XZ_CMD \"\$1\" | wc -c" sh "$DATA/english.txt"
} >"$RAW/$CH-xz-time.txt"
# A chapter's byhand.py prints its answers only with --answers:
# { header "python3 code/chNN-slug/byhand.py --answers ($(python3 --version))"
#   python3 "$HERE/byhand.py" --answers; } >"$RAW/$CH-byhand.txt"

# --- the checks: the facts the chapter quotes are still there ---
grep -q '^taar 0\.' "$RAW/$CH-version.txt"
grep -q '^test result: ok\.' "$RAW/$CH-test.txt"
grep -q '^gzip -9 -c  *264633$' "$RAW/$CH-compressors.txt"
grep -q '^# wall: median' "$RAW/$CH-xz-time.txt"
check_private "$RAW/$CH"-*.txt
echo "$CH: all runs match the book ($(rel "$RAW")/$CH-*.txt)"
