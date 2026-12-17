# Settings and helpers shared by the chapters' run.sh files and the tools.
# Every value can be overridden from the environment, so you never need to
# edit this file:
#   RUNS=9 sh code/ch05-fractions-of-a-bit/run.sh
# Nothing here is secret. Scripts source this file; a reader never does:
# every command the book shows names its tool by its path in the checkout.

# The book's root, whichever folder a script is called from (code/lab/,
# code/tools/ or code/chNN-slug/: all two levels below the root). bash sets
# BASH_SOURCE when sourced; zsh and dash set $0 to the script that sources
# this file, which lives two levels below the root too.
_env_here=${BASH_SOURCE:-$0}
BOOK=${BOOK:-$(cd "$(dirname "$_env_here")/../.." && pwd)}
CODE=${CODE:-$BOOK/code}
RESULTS=${RESULTS:-$BOOK/results}
DATA=${DATA:-$CODE/data}                 # english.txt, hindi.txt (code/data/fetch.sh)
OUT=${OUT:-$CODE/lab/out}                # scratch files a run.sh makes (not in git)
# The build folder of this checkout (code/.cargo/config.toml names the same
# place). Each writer's git worktree builds into its own target/, so two
# chapters built side by side never overwrite each other's taar.
CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$BOOK/target}
export CARGO_TARGET_DIR
TAAR=${TAAR:-$CARGO_TARGET_DIR/release/taar}

# --- Pinned versions (research/lab-probe.md, run 2026-12-17) ---
RUST=${RUST:-1.100.1}                    # same as code/rust-toolchain.toml
PYTHON_MIN=${PYTHON_MIN:-3.9}            # python3 for byhand.py (standard library only; Apple ships 3.9)

# --- Keep the Mac responsive (OUTLINE.md, Lab) ---
# Every build and run is niced; cargo builds with 2 jobs; a program that
# uses threads uses at most THREADS of them.
NICE=${NICE:-10}
JOBS=${JOBS:-2}
THREADS=${THREADS:-4}

# --- The referees: compressors, one thread each, the levels the book uses ---
# Apple's gzip and bzip2 come with macOS; xz and zstd from Homebrew or the
# Linux package manager. The probe's versions: Apple gzip 487.40.2, bzip2
# 1.0.8, xz 5.8.4, zstd 1.5.7 (which wants -19, not --19).
GZIP_CMD=${GZIP_CMD:-"gzip -9 -c"}
BZIP2_CMD=${BZIP2_CMD:-"bzip2 -9 -c"}
XZ_CMD=${XZ_CMD:-"xz -9 -T1 -c"}
ZSTD_CMD=${ZSTD_CMD:-"zstd -19 -T1 -q -c"}

# --- Timing (STYLE.md, Numbers) ---
# A timed result is the median of RUNS runs, with the fastest and slowest,
# and its results file carries this warning.
RUNS=${RUNS:-5}
TIMING_WARNING=${TIMING_WARNING:-"measured on one machine with other programs running; a reader's numbers will differ"}

# --- The book's public repository (build.py's REPO; chapter headers link it) ---
REPO=${REPO:-https://github.com/allthingssecurity/information-theory-in-practice-from-scratch-in-rust}

# ---------------------------------------------------------------------------
# Helpers for run.sh (code/lab/run-template.sh shows each in use).

# machine: the computer in one line: model, CPU, cores, memory, operating
# system. Never the login name or the host name.
machine() {
  if command -v sw_vers >/dev/null 2>&1; then
    _mem=$(( $(sysctl -n hw.memsize) / 1073741824 ))
    echo "$(sysctl -n machdep.cpu.brand_string), $(sysctl -n hw.ncpu) cores, ${_mem} GiB," \
      "macOS $(sw_vers -productVersion) ($(uname -m)), model $(sysctl -n hw.model)"
  else
    _cpu=$(sed -n 's/^model name[[:space:]]*: //p' /proc/cpuinfo 2>/dev/null | head -n 1)
    [ -n "$_cpu" ] || _cpu=$(uname -m)
    _mem=$(awk '/^MemTotal:/ { printf "%d", $2 / 1048576 }' /proc/meminfo 2>/dev/null)
    echo "$_cpu, $(getconf _NPROCESSORS_ONLN) cores, ${_mem} GiB," \
      "$(. /etc/os-release 2>/dev/null && echo "$PRETTY_NAME"), Linux $(uname -r) ($(uname -m))"
  fi
}

# rel PATH: the path relative to the book's root (results never name the
# home folder).
rel() {
  case $1 in
    "$BOOK"/*) echo "${1#"$BOOK"/}" ;;
    *) echo "$1" ;;
  esac
}

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d ' ' -f 1
  else
    shasum -a 256 "$1" | cut -d ' ' -f 1
  fi
}

# header COMMAND [INPUT...]: the lines every results file starts with: the
# command as the chapter writes it, the machine, the Rust used and the
# build, each input file with its size and hash, and the date.
header() {
  echo "# command: $1"
  shift
  echo "# machine: $(machine)"
  echo "# rust: $(cd "$CODE" && rustc --version)"
  echo "# build: cargo build --release -j $JOBS, profile release${RUSTFLAGS:+, RUSTFLAGS=$RUSTFLAGS}"
  for _f in "$@"; do
    _s=$(sha256 "$_f")
    echo "# input: $(rel "$_f") ($(wc -c <"$_f" | tr -d ' ') bytes, sha256 $(echo "$_s" | cut -c 1-12))"
  done
  echo "# date: $(date -u +%Y-%m-%d)"
}

# timed_header N: the two lines a results file with times in it adds.
timed_header() {
  echo "# runs: $1 (wall time: the median, and the fastest and slowest)"
  echo "# timing: $TIMING_WARNING"
}

# timeit N COMMAND [ARGS...]: run the command N times (niced), print its
# output from the first run, then one line: "# wall: median 0.41 s, min
# 0.40 s, max 0.44 s, 5 runs". The times come from `time -p` (to 0.01 s).
timeit() {
  _n=$1
  shift
  _times=$(mktemp)
  _i=0
  while [ "$_i" -lt "$_n" ]; do
    # time -p writes "real 0.41" to its standard error; the command's own
    # standard error is dropped inside sh -c. The first run writes to the
    # standard output as it is: on Linux, opening /dev/stdout when it is a
    # file opens that file again from its start and empties it.
    if [ "$_i" = 0 ]; then
      { /usr/bin/time -p nice -n "$NICE" sh -c 'exec "$@" 2>/dev/null' sh "$@"; } 2>>"$_times"
    else
      { /usr/bin/time -p nice -n "$NICE" sh -c 'exec "$@" 2>/dev/null' sh "$@" >/dev/null; } 2>>"$_times"
    fi
    _i=$((_i + 1))
  done
  awk '$1 == "real" { print $2 }' "$_times" | sort -n | awk '{ t[NR] = $1 }
    END { m = (NR % 2) ? t[(NR + 1) / 2] : (t[NR / 2] + t[NR / 2 + 1]) / 2
          printf "# wall: median %.2f s, min %.2f s, max %.2f s, %d runs\n", m, t[1], t[NR], NR }'
  rm -f "$_times"
}

# check_private FILE...: stop if a results file names the home folder, the
# login or the host.
check_private() {
  for _f in "$@"; do
    if grep -q -e "$HOME" -e "$(id -un)" -e "$(hostname -s 2>/dev/null || hostname)" "$_f"; then
      echo "$(rel "$_f") names the home folder, the login or the host" >&2
      return 1
    fi
  done
}
