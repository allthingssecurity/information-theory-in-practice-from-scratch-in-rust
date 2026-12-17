# Chapter 5: Fractions of a bit

What this folder holds:

- `byhand.py`: every number the chapter works with a pencil, worked again by
  python3 (optional; standard library only), with the ruler of 256 marks
  that section 5.5 follows by hand.
- `referee.py`: python3's own arithmetic coder, the same rule written again
  without taar's code: it codes a text with its own byte counts, reads it
  back, and prints the binary digits beside the surprises added with
  `math.log2`.
- `eight.txt`: chapter 4's day of 8 forms, 7 ARRIVED SAFELY and 1 FATHER
  SERIOUS, one form a line.
- `afterq.txt`: the 649 letters that follow a Q in *Pride and Prejudice*
  (a and A as one), as chapter 3 counted them: 648 U and one full stop.
  It was made from the novel with
  `tr 'a-z' 'A-Z' < data/english.txt | grep -o 'Q.' | cut -c 2 | tr -d '\n'`.
- `run.sh`: reruns every run the chapter quotes into `results/raw/ch05-*.txt`
  and checks the fixed numbers (for verifiers; you do not need it).

The chapter also uses chapter 1's `telegram.txt`, in
`ch01-the-price-of-a-word/`, and Rohan's float coder, the example
`taar/examples/ch05_floats.rs`.

The runs, in the order the chapter shows them. Stand in the `code` folder of
your checkout (`git checkout ch05`), with the texts fetched once
(`sh code/data/fetch.sh` from the checkout's root, "Before you start").

```
# Step 1 (§5 opening): chapter 4's wall, one Huffman code a row
cargo run -q --release -- huff --order 4 data/english.txt

# Step 2 (§5.4): Rohan's coder in f64, on the telegram
cargo run -q --release --example ch05_floats

# Step 3 (§5.6): the day of 8 forms on the whole-number ruler
cargo run -q --release -- arith --lines ch05-fractions-of-a-bit/eight.txt

# Step 4 (§5.7): the novel written as a file, then read back
cargo run -q --release -- arith --encode data/english.txt lab/out/english-arith.taar
cargo run -q --release -- arith --decode lab/out/english-arith.taar lab/out/english.out.txt

# Step 5 (§5.7): the two fingerprints (Linux: sha256sum in place of shasum -a 256)
shasum -a 256 data/english.txt lab/out/english.out.txt

# Step 6 (§5.7): the referee codes the novel with its own python3 coder
python3 ch05-fractions-of-a-bit/referee.py data/english.txt

# Step 7 (§5.8): the letters after Q, by Huffman and on the number line, then as files
cargo run -q --release -- huff ch05-fractions-of-a-bit/afterq.txt
cargo run -q --release -- arith ch05-fractions-of-a-bit/afterq.txt
cargo run -q --release -- arith --encode ch05-fractions-of-a-bit/afterq.txt lab/out/afterq-arith.taar
cargo run -q --release -- huff --encode ch05-fractions-of-a-bit/afterq.txt lab/out/afterq.taar

# Step 8 (§5.9): the telegram in slow motion, by the novel's counts
cargo run -q --release -- arith --capitals data/english.txt ch01-the-price-of-a-word/telegram.txt

# Step 9 (§5.11, Your turn): the Hindi novel, written and read back
cargo run -q --release -- arith --encode data/hindi.txt lab/out/hindi-arith.taar
cargo run -q --release -- arith --decode lab/out/hindi-arith.taar lab/out/hindi.out.txt
cmp data/hindi.txt lab/out/hindi.out.txt && echo same

# Step 10: the tests (eight forms in 5 digits, waiting digits, round trips, a broken file)
cargo test -q --release

# Step 11 (optional): the by-hand numbers, then with the answers
python3 ch05-fractions-of-a-bit/byhand.py
python3 ch05-fractions-of-a-bit/byhand.py --answers

# Step 12: the chapter's questions
cargo run -q --release -- quiz ch05
```

`taar arith TEXT [MESSAGE]` counts TEXT's bytes and codes MESSAGE (TEXT
itself if none) with those counts, one row a symbol for a message of up to
200 symbols, and reads it back. `--capitals` counts a and A as one, as
chapter 1's meter does; `--lines` makes each line one symbol, as chapter 1's
spike of forms. `--encode` writes a file with the text's own byte counts at
the front, so `--decode` needs nothing else. The two file kinds start with
different names (`taarH` for chapter 4's Huffman files, `taarA` here), and
each command refuses the other's file.

The outputs the chapter quotes are in `results/raw/`: `ch05-wall.txt`,
`ch05-floats.txt`, `ch05-eight.txt`, `ch05-novel.txt`, `ch05-decode.txt`,
`ch05-sha.txt`, `ch05-time.txt`, `ch05-referee.txt`, `ch05-afterq.txt`,
`ch05-telegram.txt`, `ch05-hindi.txt`, `ch05-test.txt`, `ch05-version.txt`,
`ch05-byhand.txt` and `ch05-quiz-key.txt`.
