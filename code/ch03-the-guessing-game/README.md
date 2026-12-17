# Chapter 3: The guessing game

What this folder holds:

- `byhand.py`: every number the chapter works with a pencil, worked again by
  python3 (optional; standard library only).
- `referee.py`: a second counter in python3 (`collections.Counter`,
  `math.log2`) that gives the average surprise of a letter with k letters
  known, on the whole text or on the held-out text, without taar's code.
- `run.sh`: reruns every run the chapter quotes into `results/raw/ch03-*.txt`
  and checks the fixed numbers (for verifiers; you do not need it).

The chapter also uses chapter 1's `telegram.txt`, in
`ch01-the-price-of-a-word/`.

The runs, in the order the chapter shows them. Stand in the `code` folder of
your checkout (`git checkout ch03`), with the texts fetched once
(`sh code/data/fetch.sh` from the checkout's root, "Before you start").

```
# Step 1 (§3 opening): chapter 2's number for the novel, and xz's file of it
cargo run -q --release -- entropy data/english.txt
xz -9 -T1 -c data/english.txt | wc -c

# Step 2 (§3.3): the letters that came after STAR in the novel
cargo run -q --release -- guess --after STAR data/english.txt

# Step 3 (§3.3): after Q, and after T
cargo run -q --release -- guess --after Q data/english.txt
cargo run -q --release -- guess --after T data/english.txt

# Step 4 (§3.4): Shannon's numbers redone: 0 to 3 letters known
cargo run -q --release -- entropy --order 3 --letters data/english.txt

# Step 5 (§3.4): the referee, python3's own count of the same windows
python3 ch03-the-guessing-game/referee.py --letters 3 data/english.txt

# Step 6 (§3.5): the telegram, guessed letter by letter, 3 letters known
cargo run -q --release -- guess --order 3 --from data/english.txt ch01-the-price-of-a-word/telegram.txt

# Step 7 (§3.5): the same with 1 letter known
cargo run -q --release -- guess --order 1 --from data/english.txt ch01-the-price-of-a-word/telegram.txt

# Step 8 (§3.6): Rohan's nine letters, counted on the whole novel
cargo run -q --release -- entropy --order 9 --letters data/english.txt

# Step 9 (§3.6): counted on the first 90%, tested on the held-out 10%
cargo run -q --release -- entropy --order 9 --letters --held-out data/english.txt
python3 ch03-the-guessing-game/referee.py --letters --held-out 9 data/english.txt

# Step 10 (§3.7, §3.8): bytes as the file stores them, English and Hindi
cargo run -q --release -- entropy --order 3 data/english.txt
cargo run -q --release -- entropy --order 3 data/hindi.txt

# Step 11 (§3.7): the compressors on the novel, in bytes
gzip -9 -c data/english.txt | wc -c
bzip2 -9 -c data/english.txt | wc -c
xz -9 -T1 -c data/english.txt | wc -c

# Step 12 (§3.9, Your turn): what came after TH, and a name guessed
cargo run -q --release -- guess --after TH data/english.txt
printf 'GOPAL DADU' | cargo run -q --release -- guess --order 2 --from data/english.txt -

# Step 13: the tests (the two-way table, the guess, a letter never seen)
cargo test -q --release

# Step 14 (optional): the by-hand numbers, then with the answers
python3 ch03-the-guessing-game/byhand.py
python3 ch03-the-guessing-game/byhand.py --answers

# Step 15: the chapter's questions
cargo run -q --release -- quiz ch03
```

`--letters` reads a text in Shannon's 27 letters: small letters become
capitals, and every run of other bytes (figures, punctuation, line ends)
becomes one space. Without it, `entropy --order` counts bytes as the file
stores them (add `--capitals` to count a and A as one). `taar guess` always
counts a and A as one, as chapter 1's meter does. `--order` takes 0 to 15.

gzip and bzip2 come with macOS and with most Linux systems. xz comes with
most Linux systems (the package `xz-utils` on Debian and Ubuntu); on a Mac,
install it with Homebrew (`brew install xz`), or leave those lines out.
Apple's gzip and GNU gzip write slightly different files, so a Linux gzip
gives a size a little different from the book's.

A `-` in place of the message file makes `taar guess` read the message from
a pipe (step 12) or from the keyboard (type it, then press Ctrl-D on a new
line). A newline at the very end of a message is not guessed.

The outputs the chapter quotes are in `results/raw/`: `ch03-wall.txt`,
`ch03-after-star.txt`, `ch03-after-q.txt`, `ch03-after-t.txt`,
`ch03-shannon.txt`, `ch03-telegram-3.txt`, `ch03-telegram-1.txt`,
`ch03-order9.txt`, `ch03-heldout.txt`, `ch03-bytes.txt`,
`ch03-compressors.txt`, `ch03-referee.txt`, `ch03-after-th.txt`,
`ch03-yourturn.txt`, `ch03-test.txt` and `ch03-byhand.txt`.
