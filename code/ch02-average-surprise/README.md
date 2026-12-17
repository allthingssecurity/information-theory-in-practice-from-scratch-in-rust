# Chapter 2: Average surprise

What this folder holds:

- `byhand.py`: every number the chapter works with a pencil, worked again by
  python3 (optional; standard library only).
- `referee.py`: a second counter in python3 (`collections.Counter`,
  `math.log2`) that gives a text's average surprise without taar's code.
- `run.sh`: reruns every run the chapter quotes into `results/raw/ch02-*.txt`
  and checks the fixed numbers (for verifiers; you do not need it).

The chapter also uses chapter 1's `telegram.txt` and `spike.txt`, in
`ch01-the-price-of-a-word/`.

The runs, in the order the chapter shows them. Stand in the `code` folder of
your checkout (`git checkout ch02`), with the texts fetched once
(`sh code/data/fetch.sh` from the checkout's root, "Before you start").

```
# Step 1 (§2.4): the average surprise of a form on Gopal dadu's spike
cargo run -q --release -- entropy --lines ch01-the-price-of-a-word/spike.txt

# Step 2 (§2.4): the novel, each byte counted on its own
cargo run -q --release -- entropy data/english.txt

# Step 3 (§2.4): the referee, python3's own count of the same file
python3 ch02-average-surprise/referee.py data/english.txt

# Step 4 (§2.5): a and A as one, and the telegram by those chances
cargo run -q --release -- entropy --capitals data/english.txt ch01-the-price-of-a-word/telegram.txt

# Step 5 (§2.5): ARRIVED SAFELY letter by letter
printf 'ARRIVED SAFELY' | cargo run -q --release -- entropy --capitals data/english.txt -

# Step 6 (§2.6): the Hindi novel, character by character
cargo run -q --release -- entropy --chars data/hindi.txt

# Step 7 (§2.6): the English novel, character by character
cargo run -q --release -- entropy --chars data/english.txt

# Step 8 (§2.6): the referee on both, by characters
python3 ch02-average-surprise/referee.py --chars data/hindi.txt
python3 ch02-average-surprise/referee.py --chars data/english.txt

# Step 9 (§2.7): the Hindi novel, byte by byte
cargo run -q --release -- entropy data/hindi.txt

# Step 10 (§2.7): the compressors on the novel, in bytes
gzip -9 -c data/english.txt | wc -c
bzip2 -9 -c data/english.txt | wc -c
xz -9 -T1 -c data/english.txt | wc -c

# Step 11 (§2.9, Your turn): तार, by the Hindi novel's character shares
printf 'तार' | cargo run -q --release -- entropy --chars data/hindi.txt -

# Step 12: the tests (the spike, the even spread, तार in nine bytes)
cargo test -q --release

# Step 13 (optional): the by-hand numbers, then with the answers
python3 ch02-average-surprise/byhand.py
python3 ch02-average-surprise/byhand.py --answers

# Step 14: the chapter's questions
cargo run -q --release -- quiz ch02
```

gzip and bzip2 come with macOS and with most Linux systems. xz comes with
most Linux systems (the package `xz-utils` on Debian and Ubuntu); on a Mac,
install it with Homebrew (`brew install xz`), or leave that one line out.
Apple's gzip and GNU gzip write slightly different files, so a Linux gzip
gives a size a little different from the book's.

A `-` in place of the message file makes taar read the message from a pipe
(steps 5 and 11) or from the keyboard (type it, then press Ctrl-D on a new
line). A newline at the very end of a message is not measured.

The outputs the chapter quotes are in `results/raw/`: `ch02-wall.txt`,
`ch02-spike.txt`, `ch02-novel.txt`, `ch02-referee.txt`, `ch02-capitals.txt`,
`ch02-arrived.txt`, `ch02-hindi-chars.txt`, `ch02-english-chars.txt`,
`ch02-hindi-bytes.txt`, `ch02-compressors.txt`, `ch02-taar-word.txt`,
`ch02-test.txt` and `ch02-byhand.txt`.
