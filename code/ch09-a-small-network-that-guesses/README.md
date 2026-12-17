# Chapter 9: A small network that guesses

What this folder holds:

- `byhand.py`: every number the chapter works with a pencil, worked again by
  python3 (optional; standard library only): the toy network's scores and
  shares, the slopes and one step downhill, the register step by step, the
  byte guesser's parameters counted, and the comparisons the chapter makes
  from the measured numbers.
- `referee.py`: python3 reads a network saved by `taar train --save` and runs
  it forward with none of taar's code. Its bits for the telegram should equal
  taar's.
- `run.sh`: reruns every run the chapter quotes into `results/raw/ch09-*.txt`
  and checks the fixed numbers (for verifiers; you do not need it). About 12
  minutes on 4 threads; `QUICK=1 sh code/ch09-a-small-network-that-guesses/run.sh`
  trains the English network for 6,000 steps only (about half a minute) and
  checks nothing.

The network is `taar/src/net.rs`; `taar train` runs it. The chapter also uses
chapter 1's `telegram.txt`, in `ch01-the-price-of-a-word/`, and chapter 6's
counts (`taar/src/model.rs`) to compare with. Trained networks are saved in
`lab/out/` (not in git); chapter 10 reads `lab/out/ch09-english.net`.

The runs, in the order the chapter shows them. Stand in the `code` folder of
your checkout (`git checkout ch09`), with the texts fetched once
(`sh code/data/fetch.sh` from the checkout's root, "Before you start"). A
training run uses 4 threads; `THREADS=2` before the command uses fewer, and
gives the same numbers, more slowly.

```
# Step 1 (§9.3): the toy on Gopal dadu's register, and Rohan's bigger steps
cargo run -q --release -- train --toy
cargo run -q --release -- train --toy --rate 10

# Step 2 (§9.6): the byte guesser, 60,000 steps (about 3 minutes on 4
# threads), saved for chapter 10
cargo run -q --release -- train --save lab/out/ch09-english.net data/english.txt

# Step 3 (§9.7): the held-out bytes, network against chapter 6's counts
cargo run -q --release -- train --load lab/out/ch09-english.net --against 5 data/english.txt
cargo run -q --release -- train --load lab/out/ch09-english.net --against 4 data/english.txt

# Step 4 (§9.8): 16 bytes known, on the novel and on सेवासदन (about 4 and 3
# minutes)
cargo run -q --release -- train --known 16 --save lab/out/ch09-english16.net data/english.txt
cargo run -q --release -- train --known 16 --steps 40000 --save lab/out/ch09-hindi.net data/hindi.txt
cargo run -q --release -- train --load lab/out/ch09-hindi.net --against 7 data/hindi.txt

# Step 5 (§9.9): the telegram, by the network as trained, then by one trained
# on the novel in capitals (about a minute), and python3's referee
cargo run -q --release -- train --load lab/out/ch09-english.net --show ch01-the-price-of-a-word/telegram.txt
cargo run -q --release -- train --capitals --steps 20000 --save lab/out/ch09-capitals.net data/english.txt
cargo run -q --release -- train --load lab/out/ch09-capitals.net --show ch01-the-price-of-a-word/telegram.txt
python3 ch09-a-small-network-that-guesses/referee.py lab/out/ch09-capitals.net ch01-the-price-of-a-word/telegram.txt

# Step 6 (§9.11, Your turn): a tenth of the training text only (half a minute)
cargo run -q --release -- train --first 66412 --steps 6000 data/english.txt

# Step 7: the pencil numbers, and the answers
python3 ch09-a-small-network-that-guesses/byhand.py --answers
```

The sizes of chapter 6's tables that section 9.7 compares with come from
`taar ctx --fixed 4` and `--fixed 5` on the novel's first 664,122 bytes
(`run.sh` makes that file in `lab/out/ch09/`).

`cargo run -q --release -- quiz ch09` asks the chapter's questions, with
hints.
