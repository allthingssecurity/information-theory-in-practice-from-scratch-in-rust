# Chapter 16: A noisy wire

What this folder holds:

- `byhand.py`: every number the chapter works with a pencil, worked again by
  python3 (optional; standard library only): the capacity 1 − H(p) at three
  flip chances, how often each code still gets a digit wrong, Hamming(7,4)'s
  three checks on one block, the telegram's chances of arriving exact, and
  the slopes sent as signs with and without a memory.
- `run.sh`: reruns every run the chapter quotes into `results/raw/ch16-*.txt`
  and checks the fixed numbers (for verifiers; you do not need it).

The chapter also uses chapter 1's `telegram.txt` and chapter 11's
`bulletin-en.txt`. The new command is `taar wire` (`taar/src/wire.rs`), and
`taar wire --signs` trains with the slopes sent as signs
(`taar/src/signs.rs`). Every number below is fixed: the wire's flips come
from a seed, and the trainings add the four machines' slopes in order.

The runs, in the order the chapter shows them. Stand in the `code` folder of
your checkout (`git checkout ch16`), with the texts fetched once
(`sh code/data/fetch.sh` from the checkout's root, "Before you start").
Files the runs write go to `lab/out/`.

```
# Step 1 (§16 opening): the bulletin coded by chapter 6's model, one digit flipped, read back
cargo run -q --release -- ctx --encode ch11-why-hindi-costs-more/bulletin-en.txt lab/out/bulletin.ctx
cargo run -q --release -- wire --at 2000 lab/out/bulletin.ctx lab/out/bulletin-hit.ctx
cargo run -q --release -- ctx --decode lab/out/bulletin-hit.ctx lab/out/bulletin-hit.txt
cargo run -q --release -- wire --compare ch11-why-hindi-costs-more/bulletin-en.txt lab/out/bulletin-hit.txt

# Step 2 (§16.1): the telegram, plain and coded, with binary digit 140 flipped
cargo run -q --release -- wire --telegram --from data/english.txt --at 140 ch01-the-price-of-a-word/telegram.txt

# Step 3 (§16.1): the plain telegram with digit 295 flipped
cargo run -q --release -- wire --at 295 ch01-the-price-of-a-word/telegram.txt lab/out/telegram-295.txt

# Step 4 (§16.1): the novel, plain and coded, with digit 800,000 flipped
cargo run -q --release -- wire --at 800000 data/english.txt lab/out/novel-hit.txt
cargo run -q --release -- wire --compare data/english.txt lab/out/novel-hit.txt
cargo run -q --release -- ctx --encode data/english.txt lab/out/novel.ctx
cargo run -q --release -- wire --at 800000 lab/out/novel.ctx lab/out/novel-hit.ctx
cargo run -q --release -- ctx --decode lab/out/novel-hit.ctx lab/out/novel-hit-ctx.txt
cargo run -q --release -- wire --compare data/english.txt lab/out/novel-hit-ctx.txt

# Step 5 (§16.4): the capacity, 1 − H(p), for a few flip chances
cargo run -q --release -- wire --capacity

# Step 6 (§16.3, §16.7): the bulletin through a wire that flips 1 digit in 100, with no code and with Hamming(7,4)
cargo run -q --release -- wire --code none ch11-why-hindi-costs-more/bulletin-en.txt lab/out/bulletin-none.txt
cargo run -q --release -- wire --code hamming ch11-why-hindi-costs-more/bulletin-en.txt lab/out/bulletin-hamming.txt
cargo run -q --release -- wire --compare ch11-why-hindi-costs-more/bulletin-en.txt lab/out/bulletin-hamming.txt

# Step 7 (§16.5, §16.6, §16.8): every code against the same wire, 1,000,000 data digits, at p = 0.01 and 0.1
cargo run -q --release -- wire --codes
cargo run -q --release -- wire --codes --flip 0.1

# Step 8 (§16.9): the telegram sent 10,000 times, five ways (about 15 seconds)
cargo run -q --release -- wire --telegram --from data/english.txt ch01-the-price-of-a-word/telegram.txt

# Step 9 (§16.10): chapter 10's small network, slopes in full, as signs without a memory, and with one (about a minute each)
cargo run -q --release -- wire --signs --full --hidden 64 data/english.txt
cargo run -q --release -- wire --signs --forget --hidden 64 data/english.txt
cargo run -q --release -- wire --signs --hidden 64 data/english.txt

# Step 10 (Your turn 1 and 3): the codes at p = 0.2; signs without a memory, blocks of 32
cargo run -q --release -- wire --codes --flip 0.2
cargo run -q --release -- wire --signs --forget --block 32 --hidden 64 data/english.txt
```

The quiz: `cargo run -q --release -- quiz ch16`. The review before Part 5:
`cargo run -q --release -- quiz part5-review`.
