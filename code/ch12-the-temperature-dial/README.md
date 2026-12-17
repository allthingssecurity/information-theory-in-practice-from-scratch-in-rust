# Chapter 12: The temperature dial

What this folder holds:

- `byhand.py`: every number the chapter works with a pencil, worked again by
  python3 (optional; standard library only): the chai stall's shares and
  entropy at three temperatures, a draw by marks on a ruler, the top-k and
  top-p cuts on the chai stall, the z-scores, and the measured numbers the
  chapter compares.
- `referee.py`: python3 makes the watermark's green lists again, with none of
  taar's code, and counts the green bytes of any file.
- `run.sh`: reruns every run the chapter quotes into `results/raw/ch12-*.txt`
  and checks the fixed numbers (for verifiers; you do not need it).

The sampler is `taar/src/sample.rs`. The chances come from chapter 9's
network (`taar/src/net.rs`) or from chapter 6's counts
(`taar/src/model.rs`). The networks are the ones chapter 9 saved in
`lab/out/`: `ch09-english.net` and `ch09-capitals.net`. If you skipped
chapter 9's runs, make them first (step 0).

Every draw is seeded (seed 20130714 unless you give `--seed`), so the same
network gives the same text on every machine.

The runs, in the order the chapter shows them. Stand in the `code` folder of
your checkout (`git checkout ch12`), with the texts fetched once
(`sh code/data/fetch.sh` from the checkout's root, "Before you start").

```
# Step 0: chapter 9's two networks, only if lab/out/ does not have them
# (the same seed and steps give the same weights; about 3 minutes and 1
# minute on the author's Mac, 4 threads)
cargo run -q --release -- train --save lab/out/ch09-english.net data/english.txt
cargo run -q --release -- train --capitals --steps 20000 --save lab/out/ch09-capitals.net data/english.txt

# Step 1 (§12.2): the chai stall at temperatures 0.5, 1 and 2
cargo run -q --release -- sample --chai

# Step 2 (§12.3): twelve bytes after "Elizabeth ", step by step
cargo run -q --release -- sample --net lab/out/ch09-english.net --show --bytes 12 "Elizabeth "

# Step 3 (§12.4): the dial turned from 0 to 2, beside the held-out text
cargo run -q --release -- sample --net lab/out/ch09-english.net --dial data/english.txt "Elizabeth "

# Step 4 (§12.4): Rohan's fix, the temperature down to 0.25, then to 0
cargo run -q --release -- sample --net lab/out/ch09-english.net --temp 0.25 --bytes 200 "Elizabeth "
cargo run -q --release -- sample --net lab/out/ch09-english.net --greedy --bytes 200 "Elizabeth "

# Step 5 (§12.4): the same dial on chapter 6's counts (2, 4 and 8 bytes
# known), then greedy on order 4
cargo run -q --release -- sample --counts 2 data/english.txt --bytes 300 "Elizabeth "
cargo run -q --release -- sample --counts 4 data/english.txt --bytes 300 "Elizabeth "
cargo run -q --release -- sample --counts 8 data/english.txt --bytes 300 "Elizabeth "
cargo run -q --release -- sample --counts 4 data/english.txt --greedy --bytes 200 "Elizabeth "

# Step 6 (§12.5): top-k and top-p, on the held-out text and in samples
cargo run -q --release -- sample --net lab/out/ch09-english.net --cuts data/english.txt "Elizabeth "

# Step 7 (§12.6, §12.7): one marked sample and one plain, saved and tested
cargo run -q --release -- sample --net lab/out/ch09-english.net --green 2 --bytes 200 --save lab/out/marked.txt "Elizabeth "
cargo run -q --release -- sample --net lab/out/ch09-english.net --bytes 200 --save lab/out/plain.txt "Elizabeth "
cargo run -q --release -- sample --detect lab/out/marked.txt
cargo run -q --release -- sample --detect lab/out/plain.txt
python3 ch12-the-temperature-dial/referee.py lab/out/marked.txt lab/out/plain.txt

# Step 8 (§12.6, §12.7): how many bytes the test needs: 50 marked samples
# with nudge 2, then nudges 1 and 4
cargo run -q --release -- sample --net lab/out/ch09-english.net --runs 50 --needs 2 data/english.txt
cargo run -q --release -- sample --net lab/out/ch09-english.net --runs 50 --needs 1 data/english.txt
cargo run -q --release -- sample --net lab/out/ch09-english.net --runs 50 --needs 4 data/english.txt

# Step 9 (§12.8): the held-out text, written with no key, tested with ten keys
cargo run -q --release -- sample --keys data/english.txt
tail -c 73792 data/english.txt > lab/out/held-out.txt
cargo run -q --release -- sample --key 9 --detect lab/out/held-out.txt

# Step 10 (§12.9): the telegram's first line, continued by the capitals network
cargo run -q --release -- sample --net lab/out/ch09-capitals.net --greedy --bytes 40 "MANY HAPPY RETURNS OF THE DAY STOP "
cargo run -q --release -- sample --net lab/out/ch09-capitals.net --temp 0.5 --bytes 40 "MANY HAPPY RETURNS OF THE DAY STOP "
cargo run -q --release -- sample --net lab/out/ch09-capitals.net --temp 1 --bytes 40 "MANY HAPPY RETURNS OF THE DAY STOP "
cargo run -q --release -- sample --net lab/out/ch09-capitals.net --temp 1.5 --bytes 40 "MANY HAPPY RETURNS OF THE DAY STOP "

# Step 11 (Your turn): temperature 0.7 with top-p 0.9; another seed; the
# counts, watermarked, then tested
cargo run -q --release -- sample --net lab/out/ch09-english.net --temp 0.7 --top-p 0.9 --bytes 400 "Elizabeth "
cargo run -q --release -- sample --net lab/out/ch09-english.net --seed 1 --bytes 400 "Elizabeth "
cargo run -q --release -- sample --counts 4 data/english.txt --green 2 --bytes 400 --save lab/out/counts-marked.txt "Elizabeth "
cargo run -q --release -- sample --detect lab/out/counts-marked.txt

# The pencil steps, and the answers
python3 ch12-the-temperature-dial/byhand.py
python3 ch12-the-temperature-dial/byhand.py --answers
```

Which numbers are fixed: every sample, entropy and z above comes from a
seeded draw on chances made with + and × only (chapter 10), so it is the
same on every machine for the same network; chapter 9's recipe gives the
same network everywhere. Times are not printed.
