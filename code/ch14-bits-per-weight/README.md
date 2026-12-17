# Chapter 14: Bits per weight

What this folder holds:

- `byhand.py`: every number the chapter works with a pencil, worked again by
  python3 (optional; standard library only): the network's 5,272 blocks, four
  weights on the 4-bit grid, the fp16 scale and its share of the bits, the
  files and the far end's sums, the two-pan balance and five ternary codes in
  a byte, the codes' surprise and entropy, and the published numbers of
  section 14.8 worked in bits.
- `run.sh`: reruns every run the chapter quotes into `results/raw/ch14-*.txt`
  and checks the fixed numbers (for verifiers; you do not need it).

The code is in `taar/src/quant.rs`: a network cut into blocks of 32
weights, each block with one fp16 scale and a small whole number for each
weight. It measures with chapter 13's `taar/src/kl.rs`, codes the novel with
chapter 10's `taar/src/netzip.rs`, and codes the codes with chapter 5's
`taar/src/arith.rs`. The networks are the ones chapter 9 saved in
`lab/out/` (`ch09-english.net`, `ch09-capitals.net`, `ch09-hindi.net`) and
chapter 10's `lab/out/small.net`. If you skipped those runs, make them first
(step 0).

Quantizing is one division, one rounding and one multiplication a weight,
all in 32 bits, and the fp16 rounding is taar's own, so the same network
gives the same codes, files and numbers on every machine.

The runs, in the order the chapter shows them. Stand in the `code` folder of
your checkout (`git checkout ch14`), with the texts fetched once
(`sh code/data/fetch.sh` from the checkout's root, "Before you start").

```
# Step 0: the networks of chapters 9 and 10, only if lab/out/ does not have
# them (the same seed and steps give the same weights; about 3, 1, 3 and 1
# minutes on the author's Mac, 4 threads)
cargo run -q --release -- train --save lab/out/ch09-english.net data/english.txt
cargo run -q --release -- train --capitals --steps 20000 --save lab/out/ch09-capitals.net data/english.txt
cargo run -q --release -- train --known 16 --steps 40000 --save lab/out/ch09-hindi.net data/hindi.txt
cargo run -q --release -- train --hidden 64 --save lab/out/small.net data/english.txt

# Step 1 (§14.2): one block of 32 weights on the 4-bit grid
cargo run -q --release -- quant --bits 4 --show 200 lab/out/ch09-english.net

# Step 2 (§14.3): every setting, measured on the held-out text, for the
# English network and for the Hindi one
cargo run -q --release -- quant lab/out/ch09-english.net data/english.txt
cargo run -q --release -- quant lab/out/ch09-hindi.net data/hindi.txt

# Step 3 (§14.3): the 4-bit network saved, and measured with chapter 13's tool
cargo run -q --release -- quant --bits 4 --save lab/out/q4 lab/out/ch09-english.net
cargo run -q --release -- kl lab/out/ch09-english.net lab/out/q4.net data/english.txt

# Step 4 (§14.4): the far end's sum: the network's file and the whole novel
# coded with it (about 20 seconds)
cargo run -q --release -- quant --mdl lab/out/ch09-english.net data/english.txt

# Step 5 (§14.5): Rohan's ternary, the biggest weight as the scale
cargo run -q --release -- quant --bits 1.58 --biggest lab/out/ch09-english.net data/english.txt

# Step 6 (§14.6): the 4-bit codes counted, and every setting's codes coded
cargo run -q --release -- quant --bits 4 --codes lab/out/ch09-english.net
cargo run -q --release -- quant --codes lab/out/ch09-english.net
xz -9 -T1 -c lab/out/q4.tq | wc -c
tail -c +10564 lab/out/q4.tq | xz -9 -T1 -c | wc -c
tail -c +20 lab/out/q4.tq | head -c 10544 | xz -9 -T1 -c | wc -c

# Step 7 (§14.7): the telegram, by the capitals network at 4 bits; then,
# for Figure 14.4, as trained and at 8, 2 and 1.58 bits (the last line of
# each run is the total)
cargo run -q --release -- quant --bits 4 --save lab/out/caps-4 lab/out/ch09-capitals.net
cargo run -q --release -- train --load lab/out/caps-4.net --show ch01-the-price-of-a-word/telegram.txt
cargo run -q --release -- train --load lab/out/ch09-capitals.net --show ch01-the-price-of-a-word/telegram.txt
cargo run -q --release -- quant --bits 8 --save lab/out/caps-8 lab/out/ch09-capitals.net
cargo run -q --release -- train --load lab/out/caps-8.net --show ch01-the-price-of-a-word/telegram.txt
cargo run -q --release -- quant --bits 2 --save lab/out/caps-2 lab/out/ch09-capitals.net
cargo run -q --release -- train --load lab/out/caps-2.net --show ch01-the-price-of-a-word/telegram.txt
cargo run -q --release -- quant --bits 1.58 --save lab/out/caps-1.58 lab/out/ch09-capitals.net
cargo run -q --release -- train --load lab/out/caps-1.58.net --show ch01-the-price-of-a-word/telegram.txt

# Your turn 1: 3 bits
cargo run -q --release -- quant --bits 3 --save lab/out/q3 lab/out/ch09-english.net
cargo run -q --release -- kl lab/out/ch09-english.net lab/out/q3.net data/english.txt

# Your turn 2: the small network's sum, against xz -9 (215,932 bytes)
cargo run -q --release -- quant --mdl lab/out/small.net data/english.txt
cargo run -q --release -- quant --bits 5 --mdl lab/out/small.net data/english.txt
cargo run -q --release -- quant --bits 6 --mdl lab/out/small.net data/english.txt
```

`--save lab/out/q4` writes three files: `q4.tq` (the codes packed, the
chapter's file), `q4.tqc` (the codes coded by chapter 5's coder) and
`q4.net` (the network the codes stand for, in chapter 9's format, so that
`kl`, `netzip` and `train --load` read it). The files in `lab/out/` are
scratch: delete them when you are done.
