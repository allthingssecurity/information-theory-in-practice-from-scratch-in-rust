# Chapter 1: The price of a word

What this folder holds:

- `telegram.txt`: Gopal dadu's last telegram, 14 July 2013. Every chapter
  of the book measures it; its text never changes.
- `spike.txt`: the twenty forms on Gopal dadu's spike one ordinary day, one
  message a line.
- `byhand.py`: every number the chapter works with a pencil, worked again by
  python3 (optional; standard library only).
- `run.sh`: reruns every run the chapter quotes into `results/raw/ch01-*.txt`
  and checks the fixed numbers (for verifiers; you do not need it).

The runs, in the order the chapter shows them. Stand in the `code` folder of
your checkout (`git checkout ch01`), with the texts fetched once
(`sh code/data/fetch.sh` from the checkout's root, "Before you start").

```
# Step 1 (§1.5): the surprise of each message on the spike
cargo run -q --release -- surprise --lines ch01-the-price-of-a-word/spike.txt

# Step 2 (§1.6): the telegram, letter by letter, with the novel's shares
cargo run -q --release -- surprise --from data/english.txt ch01-the-price-of-a-word/telegram.txt

# Step 3 (§1.7): the greeting's 29 letters alone
printf 'MANY HAPPY RETURNS OF THE DAY' | cargo run -q --release -- surprise --from data/english.txt -

# Step 4 (§1.9, Your turn): a word of your own (here QUIZ)
printf 'QUIZ' | cargo run -q --release -- surprise --from data/english.txt -

# Step 5: the meter's tests (the halvings, the spike, capitals as one)
cargo test -q --release

# Step 6 (optional): the by-hand numbers, then with the answers
python3 ch01-the-price-of-a-word/byhand.py
python3 ch01-the-price-of-a-word/byhand.py --answers

# Step 7: the chapter's questions
cargo run -q --release -- quiz ch01
```

A `-` in place of a file name makes the meter read the message from a pipe
(as in steps 3 and 4) or from the keyboard (type it, then press Ctrl-D on a
new line). A newline at the very end of a message is not measured.

The outputs the chapter quotes are in `results/raw/`: `ch01-spike.txt`,
`ch01-telegram.txt`, `ch01-greeting.txt`, `ch01-yourturn.txt`,
`ch01-test.txt` and `ch01-byhand.txt`.
