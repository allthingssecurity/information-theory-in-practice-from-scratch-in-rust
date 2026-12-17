# Chapter 15: What one thing tells about another

What this folder holds:

- `forms.tsv`: one day of 16 forms at Gopal dadu's counter, a town and a
  message each, separated by a tab (the first line names the two columns).
- `words.tsv`: 256 English words and their Hindi words, one pair a line,
  written for the book (licensed with the code).
- `byhand.py`: every number the chapter works with a pencil, worked again by
  python3 (optional; standard library only): the two-way table's entropies
  and their overlap, the bulletins' figures, the shaadi album's bits, the
  ceiling of a batch of 32,768, the lamps' rule and the network's size.
- `run.sh`: reruns every run the chapter quotes into `results/raw/ch15-*.txt`
  and checks the fixed numbers (for verifiers; you do not need it).

The chapter also uses chapter 1's `telegram.txt` and chapter 11's two
bulletins, `bulletin-en.txt` and `bulletin-hi.txt`. The new commands are
`taar mi` (`taar/src/mi.rs`), `taar match` (`taar/src/matcher.rs`) and `taar
plane` (`taar/src/plane.rs`). Every number below is fixed: counts, and two
small trainings with a fixed seed on one thread.

The runs, in the order the chapter shows them. Stand in the `code` folder of
your checkout (`git checkout ch15`), with the texts fetched once
(`sh code/data/fetch.sh` from the checkout's root, "Before you start").

```
# Step 1 (§15 opening): chapter 7's tool on the two bulletins
cargo run -q --release -- xent ch11-why-hindi-costs-more/bulletin-en.txt ch11-why-hindi-costs-more/bulletin-hi.txt

# Step 2 (§15.2): the day's forms, a town and a message each
cargo run -q --release -- mi ch15-what-one-thing-tells/forms.tsv

# Step 3 (§15.3): the byte before and the byte after, in both novels
cargo run -q --release -- mi --bytes data/english.txt
cargo run -q --release -- mi --bytes data/hindi.txt

# Step 4 (§15.3): the novel with its bytes shuffled
cargo run -q --release -- mi --bytes --shuffle data/english.txt

# Step 5 (§15.4): the bulletins' figures, line by line
cargo run -q --release -- mi --figures ch11-why-hindi-costs-more/bulletin-en.txt ch11-why-hindi-costs-more/bulletin-hi.txt

# Step 6 (§15.6): the word matcher, trained on albums of 8, measured on albums of 2 to 256
cargo run -q --release -- match ch15-what-one-thing-tells/words.tsv

# Step 7 (§15.6): chapter 3's counts as a matcher, on the held-out novel;
# then the byte pairs counted on the held-out tenth alone (its last 73,792
# bytes)
cargo run -q --release -- match --bytes data/english.txt
mkdir -p lab/out
tail -c 73792 data/english.txt > lab/out/heldout.txt
cargo run -q --release -- mi --bytes lab/out/heldout.txt

# Step 8 (§15.8): the lamps, with tanh (about 7 seconds)
cargo run -q --release -- plane

# Step 9 (§15.8): the same network with ReLU
cargo run -q --release -- plane --act relu

# Step 10 (§15.8): the tanh network read in finer bins; ReLU in 100 bins
cargo run -q --release -- plane --bins 300
cargo run -q --release -- plane --bins 3000
cargo run -q --release -- plane --act relu --bins 100

# Step 11 (§15.9): the telegram, pair by pair, counted in the novel in capitals
cargo run -q --release -- mi --bytes --capitals data/english.txt --show ch01-the-price-of-a-word/telegram.txt

# Step 12 (Your turn 3): a matcher trained on albums of 2
cargo run -q --release -- match --album 2 ch15-what-one-thing-tells/words.tsv
```

The quiz: `cargo run -q --release -- quiz ch15`.
