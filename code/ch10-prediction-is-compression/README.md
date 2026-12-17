# Chapter 10: Prediction is compression

What this folder holds:

- `byhand.py`: every number the chapter works with a pencil, worked again by
  python3 (optional; standard library only): chances turned into marks on a
  ruler of 14, the far end's ruler of 13, the held-out file's bits, the
  network's size and the far end's sum, the telegram's dearest byte, and the
  published numbers of section 10.8 converted to bits a byte.
- `referee.py`: python3 reads back a file `taar netzip` wrote, with none of
  taar's code, twice: once with every step rounded to 32 bits as taar rounds
  it (it should read the text back), once in 64 bits with `math.exp` (it
  should not).
- `run.sh`: reruns every run the chapter quotes into `results/raw/ch10-*.txt`
  and checks the fixed numbers (for verifiers; you do not need it).

The coder is `taar/src/netzip.rs`; the network is chapter 9's
`taar/src/net.rs`, and the coder underneath is chapter 5's
`taar/src/arith.rs`. The networks are the ones chapter 9 saved in
`lab/out/`: `ch09-english.net`, `ch09-hindi.net` and `ch09-capitals.net`. If
you skipped chapter 9's runs, make them first (step 0). The telegram is
chapter 1's `telegram.txt`.

The runs, in the order the chapter shows them. Stand in the `code` folder of
your checkout (`git checkout ch10`), with the texts fetched once
(`sh code/data/fetch.sh` from the checkout's root, "Before you start").

```
# Step 0: chapter 9's three networks, only if lab/out/ does not have them
# (the same seed and steps give the same weights; about 7 minutes in all)
cargo run -q --release -- train --save lab/out/ch09-english.net data/english.txt
cargo run -q --release -- train --known 16 --steps 40000 --save lab/out/ch09-hindi.net data/hindi.txt
cargo run -q --release -- train --capitals --steps 20000 --save lab/out/ch09-capitals.net data/english.txt

# Step 1 (§10.3): the held-out text on 4 threads and on 1: the same file?
cargo run -q --release -- netzip --net lab/out/ch09-english.net --encode --held-out data/english.txt lab/out/held-out.tz
THREADS=1 cargo run -q --release -- netzip --net lab/out/ch09-english.net --encode --held-out data/english.txt lab/out/held-out-1.tz
cmp lab/out/held-out.tz lab/out/held-out-1.tz

# Step 2 (§10.3): Rohan's shortcut, the system's own e^x and tanh, read back
# with taar's own
cargo run -q --release -- netzip --net lab/out/ch09-english.net --encode --held-out --system data/english.txt lab/out/held-out-sys.tz
cargo run -q --release -- netzip --net lab/out/ch09-english.net --decode lab/out/held-out-sys.tz lab/out/held-out-sys.txt
tail -c 73792 data/english.txt | cmp - lab/out/held-out-sys.txt

# Step 3 (§10.3): python3 reads the telegram back, in 32 bits and in 64
head -c 63 ch01-the-price-of-a-word/telegram.txt > lab/out/telegram.txt
cargo run -q --release -- netzip --net lab/out/ch09-capitals.net --encode lab/out/telegram.txt lab/out/telegram.tz
python3 ch10-prediction-is-compression/referee.py lab/out/ch09-capitals.net lab/out/telegram.tz lab/out/telegram.txt

# Step 4 (§10.4): the held-out text read back, and the same for सेवासदन
cargo run -q --release -- netzip --net lab/out/ch09-english.net --decode lab/out/held-out.tz lab/out/held-out.txt
tail -c 73792 data/english.txt | cmp - lab/out/held-out.txt
cargo run -q --release -- netzip --net lab/out/ch09-hindi.net --encode --held-out data/hindi.txt lab/out/hindi.tz
cargo run -q --release -- netzip --net lab/out/ch09-hindi.net --decode lab/out/hindi.tz lab/out/hindi.txt
tail -c 110688 data/hindi.txt | cmp - lab/out/hindi.txt

# Step 5 (§10.4): the referees on the same held-out bytes: chapter 6's counts
# read on the first 90% and fixed, and xz and bzip2 (run.sh also gives them
# the first 90% and counts only what the last 10% adds)
cargo run -q --release -- xent --order 5 --held-out data/english.txt data/english.txt
tail -c 73792 data/english.txt | xz -9 -T1 -c | wc -c

# Step 6 (§10.5): two guessers on one ruler: the network and chapter 6's
# counts (5 bytes known, read on the novel's first 90%, then fixed)
cargo run -q --release -- netzip --net lab/out/ch09-english.net --counts 5 data/english.txt --encode --held-out data/english.txt lab/out/mixed.tz
cargo run -q --release -- netzip --net lab/out/ch09-english.net --counts 5 data/english.txt --decode lab/out/mixed.tz lab/out/mixed.txt
tail -c 73792 data/english.txt | cmp - lab/out/mixed.txt

# Step 7 (§10.6): the whole novel, there and back, timed
time cargo run -q --release -- netzip --net lab/out/ch09-english.net --encode data/english.txt lab/out/english.tz
time cargo run -q --release -- netzip --net lab/out/ch09-english.net --decode lab/out/english.tz lab/out/english.tz.txt
cmp data/english.txt lab/out/english.tz.txt

# Step 8 (§10.7): what the far end must hold: the network and the coded novel
ls -l lab/out/ch09-english.net lab/out/english.tz

# Step 9 (§10.8): the telegram byte by byte, by the network that read the
# novel in capitals
cargo run -q --release -- netzip --net lab/out/ch09-capitals.net --show ch01-the-price-of-a-word/telegram.txt

# Your turn 1: a smaller network, and the far end's sum again (a few minutes)
cargo run -q --release -- train --hidden 64 --save lab/out/small.net data/english.txt
cargo run -q --release -- netzip --net lab/out/small.net --encode data/english.txt lab/out/small.tz
```

`time` prints how long a command took; your times will differ from the
author's. The files in `lab/out/` are scratch: delete them when you are done.
