# Chapter 13: KL everywhere

What this folder holds:

- `byhand.py`: every number the chapter works with a pencil, worked again by
  python3 (optional; standard library only): the teacher's row and the
  student's KL, a row at temperature 2, KL both ways round, the leash's best
  chances at three settings of β, the nats-to-bits conversions and the
  telegram's totals.
- `run.sh`: reruns every run the chapter quotes into `results/raw/ch13-*.txt`
  and checks the fixed numbers (for verifiers; you do not need it).

The code is in `taar/src/kl.rs` (two networks compared, byte by byte),
`taar/src/distil.rs` (a student trained on a teacher's chances) and
`taar/src/tune.rs` (a network nudged by a reward, on a KL leash). All three
use chapter 9's network (`taar/src/net.rs`) and its training loop. The
teacher, and the original that the tuning starts from, is the network
chapter 9 saved as `lab/out/ch09-english.net`; section 13.9's teacher is
chapter 9's network for the novel in capitals, `lab/out/ch09-capitals.net`.
If you skipped chapter 9's runs, make them first (step 0).

Every training run picks its examples with a fixed seed (20130714 unless
you give `--seed`), so the same command gives the same network, and the same
numbers, on every machine.

The runs, in the order the chapter shows them. Stand in the `code` folder of
your checkout (`git checkout ch13`), with the texts fetched once
(`sh code/data/fetch.sh` from the checkout's root, "Before you start").

```
# Step 0: chapter 9's two networks, only if lab/out/ does not have them
# (the same seed and steps give the same weights; about 3 minutes and 1
# minute on the author's Mac, 4 threads)
cargo run -q --release -- train --save lab/out/ch09-english.net data/english.txt
cargo run -q --release -- train --capitals --steps 20000 --save lab/out/ch09-capitals.net data/english.txt

# Step 1 (§13.2): Rohan's student, 33,152 parameters, trained on the bytes
# that came (about 1 minute)
cargo run -q --release -- distil --teacher lab/out/ch09-english.net --hard --save lab/out/ch13-hard.net data/english.txt

# Step 2 (§13.2): the student and the teacher compared, byte by byte
cargo run -q --release -- kl lab/out/ch09-english.net lab/out/ch13-hard.net data/english.txt

# Step 3 (§13.3): the same student trained on the teacher's chances
# (about 2 minutes), then compared
cargo run -q --release -- distil --teacher lab/out/ch09-english.net --save lab/out/ch13-soft.net data/english.txt
cargo run -q --release -- kl lab/out/ch09-english.net lab/out/ch13-soft.net data/english.txt

# Step 4 (§13.4): a tenth of the training text, both ways
cargo run -q --release -- distil --teacher lab/out/ch09-english.net --hard --first 66412 --save lab/out/ch13-hard-tenth.net data/english.txt
cargo run -q --release -- distil --teacher lab/out/ch09-english.net --first 66412 --save lab/out/ch13-soft-tenth.net data/english.txt

# Step 5 (§13.4): a softer teacher: its chances at temperature 2
cargo run -q --release -- distil --teacher lab/out/ch09-english.net --temperature 2 --save lab/out/ch13-soft-t2.net data/english.txt

# Step 6 (§13.7): the network tuned toward the house words, without the
# leash and with β = 0.25 (about 20 seconds each)
cargo run -q --release -- tune --net lab/out/ch09-english.net --beta 0 --save lab/out/ch13-tuned-0.net data/english.txt
cargo run -q --release -- tune --net lab/out/ch09-english.net --beta 0.25 --save lab/out/ch13-tuned-0.25.net data/english.txt

# Step 7 (§13.7): three more settings of the leash
cargo run -q --release -- tune --net lab/out/ch09-english.net --beta 0.1 --save lab/out/ch13-tuned-0.1.net data/english.txt
cargo run -q --release -- tune --net lab/out/ch09-english.net --beta 0.5 data/english.txt
cargo run -q --release -- tune --net lab/out/ch09-english.net --beta 1 data/english.txt

# Step 8 (§13.7): what the original and three tuned copies write, the same seed
cargo run -q --release -- sample --net lab/out/ch09-english.net --bytes 240 "Elizabeth "
cargo run -q --release -- sample --net lab/out/ch13-tuned-0.net --bytes 240 "Elizabeth "
cargo run -q --release -- sample --net lab/out/ch13-tuned-0.1.net --bytes 240 "Elizabeth "
cargo run -q --release -- sample --net lab/out/ch13-tuned-0.25.net --bytes 240 "Elizabeth "

# Step 9 (§13.8): the tuned copy judged against the original, both orders
cargo run -q --release -- kl lab/out/ch09-english.net lab/out/ch13-tuned-0.25.net data/english.txt
cargo run -q --release -- kl lab/out/ch13-tuned-0.25.net lab/out/ch09-english.net data/english.txt

# Step 10 (§13.9): a student of the capitals network (about 2 minutes),
# then the telegram priced by both
cargo run -q --release -- distil --teacher lab/out/ch09-capitals.net --capitals --save lab/out/ch13-capitals.net data/english.txt
cargo run -q --release -- kl --whole lab/out/ch09-capitals.net lab/out/ch13-capitals.net ch01-the-price-of-a-word/telegram.txt

# Step 11 (Your turn 3): a house word of your own
cargo run -q --release -- tune --net lab/out/ch09-english.net --beta 0.25 --words darcy data/english.txt

# The pencil steps, and the answers
python3 ch13-kl-everywhere/byhand.py
python3 ch13-kl-everywhere/byhand.py --answers
```

Which numbers are fixed: every bits a byte, KL and reward above comes from
networks trained with a fixed seed on chances made with + and × only
(chapter 10), so they are the same on every machine for the same commands.
The minutes that `distil` and `tune` print are your machine's and will
differ.
