# Chapter 6: A model and a coder

What this folder holds:

- `byhand.py`: every number the chapter works with a pencil, worked again by
  python3 (optional; standard library only): the eight forms learned as
  they come, the register's Q row blended with the row below, and the sums
  of model and data.
- `referee.py`: the model that learns as it goes, written again in python3
  with none of taar's code. It prices the novel byte by byte with the
  blended chances themselves, and the telegram with the same whole-number
  counts taar hands the coder.
- `run.sh`: reruns every run the chapter quotes into `results/raw/ch06-*.txt`
  and checks the fixed numbers (for verifiers; you do not need it).

The chapter also uses chapter 1's `telegram.txt`, in
`ch01-the-price-of-a-word/`. The model is `taar/src/model.rs`; the coder is
chapter 5's `taar/src/arith.rs`, unchanged.

The runs, in the order the chapter shows them. Stand in the `code` folder of
your checkout (`git checkout ch06`), with the texts fetched once
(`sh code/data/fetch.sh` from the checkout's root, "Before you start").

```
# Step 1 (§6 opening): chapter 5's file, the counts fixed for the whole novel
cargo run -q --release -- arith --encode data/english.txt lab/out/english-arith.taar

# Step 2 (§6.4): the novel written learning as it goes, then read back
cargo run -q --release -- ctx --encode data/english.txt lab/out/english.ctx
cargo run -q --release -- ctx --decode lab/out/english.ctx lab/out/english.ctx.txt

# Step 3 (§6.4): the two fingerprints (Linux: sha256sum in place of shasum -a 256)
shasum -a 256 data/english.txt lab/out/english.ctx.txt

# Step 4 (§6.4): the referees (Apple gzip 487.40.2 on the author's Mac; GNU
# gzip gives a slightly different size)
gzip -9 -c data/english.txt | wc -c
bzip2 -9 -c data/english.txt | wc -c
xz -9 -T1 -c data/english.txt | wc -c

# Step 5 (§6.4): python3's referee prices the novel with the same rule
python3 ch06-a-model-and-a-coder/referee.py data/english.txt

# Step 6 (§6.5): orders 0 to 8 side by side, about a quarter of a minute
cargo run -q --release -- ctx --orders 8 data/english.txt

# Step 7 (§6.5): the Hindi text, orders 0 to 12, about half a minute
cargo run -q --release -- ctx --orders 12 data/hindi.txt
cargo run -q --release -- ctx --order 9 --encode data/hindi.txt lab/out/hindi.ctx
cargo run -q --release -- ctx --decode lab/out/hindi.ctx lab/out/hindi.ctx.txt
cmp data/hindi.txt lab/out/hindi.ctx.txt && echo same

# Step 8 (§6.6): the telegram in slow motion, after both ends read the novel
cargo run -q --release -- ctx --capitals --from data/english.txt ch01-the-price-of-a-word/telegram.txt
python3 ch06-a-model-and-a-coder/referee.py --capitals data/english.txt ch01-the-price-of-a-word/telegram.txt

# Step 9 (§6.6): the telegram alone, the counts empty
cargo run -q --release -- ctx ch01-the-price-of-a-word/telegram.txt

# Step 10 (§6.7): counts fixed in advance, and the table they need
cargo run -q --release -- ctx --fixed 3 data/english.txt
cargo run -q --release -- ctx --fixed 4 data/english.txt

# Step 11 (§6.9, Your turn): other orders for the telegram, and a name
cargo run -q --release -- ctx --order 2 --capitals --from data/english.txt ch01-the-price-of-a-word/telegram.txt
cargo run -q --release -- ctx --order 6 --capitals --from data/english.txt ch01-the-price-of-a-word/telegram.txt
printf 'GOPAL DADU' | cargo run -q --release -- ctx --capitals --from data/english.txt -

# Step 12: the tests (the eight forms, the Q row, the floor of 1 mark (so at most
# 16 bits), round trips, a broken file)
cargo test -q --release

# Step 13 (optional): the by-hand numbers, then with the answers
python3 ch06-a-model-and-a-coder/byhand.py
python3 ch06-a-model-and-a-coder/byhand.py --answers

# Step 14: the chapter's questions
cargo run -q --release -- quiz ch06
```

`taar ctx --encode FILE OUT` codes FILE with a model that starts with no
counts and counts each byte after coding it, with contexts of 0 to 4 bytes
blended (`--order K` before `--encode` picks another, 0 to 15). The file
holds the name `taarM`, the order, the text's length and the coded text: no
table. `--decode` reads it back, learning the same way. `--orders K FILE`
codes FILE once for each order from 0 to K. `taar ctx [--capitals] [--from
TEXT] MESSAGE` lets both ends read TEXT first (a and A as one with
`--capitals`), then codes MESSAGE one row a letter, for a message of up to
200 bytes, and reads it back; `-` reads the message from a pipe. `--fixed K
FILE` counts the whole file first, as chapter 5 did, and adds up the coded
text and the table of counts the decoder would need.

The outputs the chapter quotes are in `results/raw/`: `ch06-wall.txt`,
`ch06-novel.txt`, `ch06-decode.txt`, `ch06-sha.txt`, `ch06-time.txt`,
`ch06-compressors.txt`, `ch06-referee.txt`, `ch06-orders.txt`,
`ch06-hindi.txt`, `ch06-telegram.txt`, `ch06-telegram-alone.txt`,
`ch06-fixed.txt`, `ch06-yourturn.txt`, `ch06-test.txt`, `ch06-version.txt`,
`ch06-byhand.txt` and `ch06-quiz-key.txt`.
