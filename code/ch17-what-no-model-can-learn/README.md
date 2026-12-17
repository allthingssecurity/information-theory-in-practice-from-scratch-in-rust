# Chapter 17: What no model can learn, and the close

What this folder holds:

- `byhand.py`: every number the chapter works with a pencil, worked again by
  python3 (optional; standard library only): the toss text's floor, the
  straight line through three points of the novel's curve, the published
  floors in bits, the bytes the digits of π need, the rate on the invoice,
  the bulletin's rupees and its Hamming(7,4) size, and the telegram walked
  back to the counter's price.
- `run.sh`: reruns every run the chapter quotes into `results/raw/ch17-*.txt`
  and checks the fixed numbers (for verifiers; you do not need it).

The chapter also uses chapter 1's `telegram.txt` and chapter 11's two
bulletins. The new commands are `taar floor` (`taar/src/floor.rs`), `taar
print` (`taar/src/printer.rs`) and `taar bill` (`taar/src/bill.rs`). Every
number below is fixed: the tosses and the noise come from a seed, π's digits
from a sum, and the counts and the merges are the same on every machine. The
compressors' sizes depend on their versions.

The runs, in the order the chapter shows them. Stand in the `code` folder of
your checkout (`git checkout ch17`), with the texts fetched once
(`sh code/data/fetch.sh` from the checkout's root, "Before you start").
Files the runs write go to `lab/out/`.

```
# Step 1 (§17.1): a season of tosses, printed from a seed, and its curve
cargo run -q --release -- print --tosses 40000 lab/out/tosses.txt
cargo run -q --release -- floor lab/out/tosses.txt

# Step 2 (§17.2): the novel's curve, and the floor fitted to it
cargo run -q --release -- floor data/english.txt

# Step 3 (§17.4): two more short programs, and what the compressors make of
# the three texts
cargo run -q --release -- print --pi 10000 lab/out/pi.txt
cargo run -q --release -- print --noise 100000 lab/out/noise.bin
for f in tosses.txt pi.txt noise.bin; do
  echo "$f: taar ctx, then gzip -9, bzip2 -9 and xz -9, bytes"
  cargo run -q --release -- ctx --encode lab/out/$f lab/out/$f.ctx
  gzip -9 -c lab/out/$f | wc -c
  bzip2 -9 -c lab/out/$f | wc -c
  xz -9 -T1 -c lab/out/$f | wc -c
done

# Step 4 (§17.5): the 7 a.m. bulletin through every measure; then each
# bulletin through chapter 16's coder (which reads no novel first) and the
# three compressors
cargo run -q --release -- bill --rate 35.22 data/english.txt ch11-why-hindi-costs-more/bulletin-en.txt data/hindi.txt ch11-why-hindi-costs-more/bulletin-hi.txt
for f in bulletin-en.txt bulletin-hi.txt; do
  echo "$f: taar ctx, then gzip -9, bzip2 -9 and xz -9, bytes"
  cargo run -q --release -- ctx --encode ch11-why-hindi-costs-more/$f lab/out/$f.ctx
  gzip -9 -c ch11-why-hindi-costs-more/$f | wc -c
  bzip2 -9 -c ch11-why-hindi-costs-more/$f | wc -c
  xz -9 -T1 -c ch11-why-hindi-costs-more/$f | wc -c
done

# Step 5 (Your turn 2 and 3): the Hindi novel's curve; twice the digits of π
cargo run -q --release -- floor data/hindi.txt
cargo run -q --release -- print --pi 20000 lab/out/pi2.txt
xz -9 -T1 -c lab/out/pi2.txt | wc -c
```

The quiz: `cargo run -q --release -- quiz ch17`.
