#!/bin/sh
# Builds taar the way every chapter must leave it: formatted, no warnings,
# clippy clean (when clippy is installed), tests passing, `taar --version`
# answering, and no crate but taar itself (std only, OUTLINE.md). Niced,
# 2 jobs, this checkout's build folder (target/), so the Mac stays
# responsive and the disk holds one build.
#   sh code/tools/taar-check.sh
set -e
CODE=$(cd "$(dirname "$0")/.." && pwd)
[ -f "$CODE/lab/env.sh" ] && . "$CODE/lab/env.sh"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$CODE/../target}
cd "$CODE"
nice -n 10 cargo fmt --check
# one set of flags for every step, so cargo builds once, not once a step
export RUSTFLAGS="${RUSTFLAGS:-} -D warnings"
nice -n 10 cargo build -q -j 2 --release --all-targets
if cargo clippy --version >/dev/null 2>&1; then
  nice -n 10 cargo clippy -q -j 2 --release --all-targets -- -D warnings
else
  echo "taar-check: clippy not installed, skipped (rustup component add clippy)"
fi
if ! TESTS=$(nice -n 10 cargo test -q -j 2 --release 2>&1); then
  echo "$TESTS" >&2
  echo "taar-check: tests failed" >&2
  exit 1
fi
echo "$TESTS" | grep '^test result' | head -n 1
VERSION=$(nice -n 10 cargo run -q -j 2 --release -- --version)
case $VERSION in
  "taar "*) ;;
  *) echo "taar-check: taar --version printed '$VERSION'" >&2; exit 1 ;;
esac
# From scratch: the standard library only. Cargo.lock lists every package
# the build uses; the only one allowed is taar.
OTHERS=$(grep '^name = ' Cargo.lock | sed 's/name = "\(.*\)"/\1/' |
  grep -v -x taar || true)
if [ -n "$OTHERS" ]; then
  echo "taar-check: taar uses crates the book does not allow: $OTHERS" >&2
  exit 1
fi
# Unsafe code: none. lib.rs forbids it, and so may no binary.
if ! grep -q '^#!\[forbid(unsafe_code)\]' taar/src/lib.rs; then
  echo "taar-check: taar/src/lib.rs lost #![forbid(unsafe_code)]" >&2
  exit 1
fi
BAD=$(grep -rlE 'unsafe[[:space:]]*(\{|fn|impl)' taar/src 2>/dev/null || true)
if [ -n "$BAD" ]; then
  echo "taar-check: unsafe code in $BAD" >&2
  exit 1
fi
# Every question bank parses.
for b in quiz/*.txt; do
  [ -f "$b" ] || continue
  name=$(basename "$b" .txt)
  TAAR_QUIZ="$CODE/quiz" nice -n 10 cargo run -q --release -- quiz "$name" --list >/dev/null
done
echo "$VERSION: builds clean, std only, tests pass ($(rustc --version))"
