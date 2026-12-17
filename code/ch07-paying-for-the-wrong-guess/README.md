# Chapter 7: Paying for the wrong guess

What this folder holds:

- `family.txt` and `market.txt`: two days of 8 forms at Gopal dadu's
  counter, one message a line. The family's day is mostly ARRIVED SAFELY;
  the cloth merchants' day is mostly SEND MONEY.
- `byhand.py`: every number the chapter works with a pencil, worked again by
  python3 (optional; standard library only): the two days by each other's
  books, the extra bits, e by compounding, ln 256, and the conversions
  between bits and nats.
- `referee.py`: the wrong chances priced again in python3 with none of
  taar's code: the two days and the telegram with `math.log2`, and chapter
  6's model, fixed after reading, on held-out text with the same
  whole-number counts taar gives the coder.
- `run.sh`: reruns every run the chapter quotes into `results/raw/ch07-*.txt`
  and checks the fixed numbers (for verifiers; you do not need it).

The chapter also uses chapter 1's `telegram.txt`, in
`ch01-the-price-of-a-word/`. The new command is `taar xent`
(`taar/src/xent.rs`); the model is chapter 6's `taar/src/model.rs` and the
coder chapter 5's `taar/src/arith.rs`, both unchanged.

The runs, in the order the chapter shows them. Stand in the `code` folder of
your checkout (`git checkout ch07`), with the texts fetched once
(`sh code/data/fetch.sh` from the checkout's root, "Before you start").

```
# Step 1 (§7 opening): chapter 6's wall, orders 0 to 8 (about a quarter of a minute)
cargo run -q --release -- ctx --orders 8 data/english.txt

# Step 2 (§7.2): the family's day coded with the merchants' book
cargo run -q --release -- xent --lines ch07-paying-for-the-wrong-guess/market.txt ch07-paying-for-the-wrong-guess/family.txt

# Step 3 (§7.2): python3's referee on the same two days, both ways
python3 ch07-paying-for-the-wrong-guess/referee.py --lines ch07-paying-for-the-wrong-guess/market.txt ch07-paying-for-the-wrong-guess/family.txt
python3 ch07-paying-for-the-wrong-guess/referee.py --lines ch07-paying-for-the-wrong-guess/family.txt ch07-paying-for-the-wrong-guess/market.txt

# Step 4 (§7.3): the merchants' day coded with the family's book
cargo run -q --release -- xent --lines ch07-paying-for-the-wrong-guess/family.txt ch07-paying-for-the-wrong-guess/market.txt

# Step 5 (§7.4): the novel by the Hindi novel's plain byte counts
cargo run -q --release -- xent data/hindi.txt data/english.txt

# Step 6 (§7.4): the novel by chapter 6's model of the Hindi novel, no
# bytes known, and the other way round
cargo run -q --release -- xent --order 0 data/hindi.txt data/english.txt
cargo run -q --release -- xent --order 0 data/english.txt data/hindi.txt

# Step 7 (§7.5): Rohan's frozen model, up to 4 bytes known: each novel's
# first 90% read, each held-out last 10% coded (about 3 seconds in all)
cargo run -q --release -- xent --order 4 --held-out data/english.txt data/english.txt
cargo run -q --release -- xent --order 4 --held-out data/english.txt data/hindi.txt
cargo run -q --release -- xent --order 4 --held-out data/hindi.txt data/english.txt
cargo run -q --release -- xent --order 4 --held-out data/hindi.txt data/hindi.txt
# then each held-out last 10% as a file of its own (the last 73,792 and
# 110,688 bytes, code/data/README.md), coded by chapter 6's model starting
# empty, as it starts on any new file
mkdir -p lab/out
tail -c 73792 data/english.txt > lab/out/english-held-out.txt
tail -c 110688 data/hindi.txt > lab/out/hindi-held-out.txt
cargo run -q --release -- ctx --encode lab/out/english-held-out.txt lab/out/english-held-out.ctx
cargo run -q --release -- ctx --encode lab/out/hindi-held-out.txt lab/out/hindi-held-out.ctx

# Step 8 (§7.5): python3's referee prices the first two of step 7 again
# (about half a minute)
python3 ch07-paying-for-the-wrong-guess/referee.py --order 4 data/english.txt data/english.txt
python3 ch07-paying-for-the-wrong-guess/referee.py --order 4 data/english.txt data/hindi.txt

# Step 9 (§7.6): the telegram by the novel's counts (a and A as one), beside
# its own shares; then by the Hindi novel's counts (D, 1 and 5 never seen)
cargo run -q --release -- xent --capitals data/english.txt ch01-the-price-of-a-word/telegram.txt
cargo run -q --release -- xent --capitals data/hindi.txt ch01-the-price-of-a-word/telegram.txt
python3 ch07-paying-for-the-wrong-guess/referee.py --capitals data/english.txt ch01-the-price-of-a-word/telegram.txt

# Step 10 (§7.8): a model that has read nothing, in bits and in nats
cargo run -q --release -- xent --untrained --nats data/english.txt
cargo run -q --release -- xent --untrained --nats data/hindi.txt

# Step 11 (§7.8): the loss on the text the model read and on the held-out text
cargo run -q --release -- xent --order 4 --held-out --nats data/english.txt data/english.txt

# Step 12 (§7.10, Your turn 3): the same with up to 8 bytes known
cargo run -q --release -- xent --order 8 --held-out --nats data/english.txt data/english.txt

# Step 13 (§7.10): the pencil numbers, and the answers
python3 ch07-paying-for-the-wrong-guess/byhand.py --answers
```

`cargo run -q --release -- quiz ch07` asks the chapter's questions, with
hints; `cargo run -q --release -- quiz part3-review` asks the review that
opens Part 3.
