# Chapter 8: What perplexity means

What this folder holds:

- `byhand.py`: every number the chapter works with a pencil, worked again by
  python3 (optional; standard library only): bits turned into equally likely
  choices and back, the same bits divided by bytes, characters and words, the
  word model against the byte counts, the telegram word by word, and the two
  brochures' numbers converted to bits a byte.
- `referee.py`: python3's own cutting of the held-out texts into bytes,
  characters and words, and the word model written again with none of
  taar's code. Its bits should equal taar's.
- `run.sh`: reruns every run the chapter quotes into `results/raw/ch08-*.txt`
  and checks the fixed numbers (for verifiers; you do not need it).

The chapter also uses chapter 1's `telegram.txt`, in
`ch01-the-price-of-a-word/`. The perplexity meter is `taar/src/ppl.rs`; the
model it reads is chapter 6's `taar/src/model.rs`, read first and then fixed,
as chapter 7 used it.

The runs, in the order the chapter shows them. Stand in the `code` folder of
your checkout (`git checkout ch08`), with the texts fetched once
(`sh code/data/fetch.sh` from the checkout's root, "Before you start").

```
# Step 1 (§8 opening): chapter 7's last run, the held-out loss in nats
cargo run -q --release -- xent --order 4 --held-out --nats data/english.txt data/english.txt

# Step 2 (§8.3): the held-out English text by models of 0 to 8 bytes known,
# as perplexities (a few seconds)
cargo run -q --release -- ppl --orders 8 data/english.txt data/english.txt

# Step 3 (§8.4): one model, one total of bits, cut three ways
cargo run -q --release -- ppl --order 4 --held-out data/english.txt data/english.txt
cargo run -q --release -- ppl --order 4 --held-out data/hindi.txt data/hindi.txt

# Step 4 (§8.4): the referees count the held-out pieces. On the Mac, run wc
# with LC_ALL=C (the chapter says why); on Linux, leave LC_ALL=C out: plain
# wc -w gives the same 8850, and GNU wc 9.7 with LC_ALL=C gives 8914
python3 ch08-what-perplexity-means/referee.py --cuts data/english.txt
python3 ch08-what-perplexity-means/referee.py --cuts data/hindi.txt
tail -c 73792 data/english.txt | LC_ALL=C wc -w
tail -c 110688 data/hindi.txt | LC_ALL=C wc -w

# Step 5 (§8.5): the word model, and python3's referee for it
cargo run -q --release -- ppl --words data/english.txt data/english.txt
cargo run -q --release -- ppl --words data/hindi.txt data/hindi.txt
python3 ch08-what-perplexity-means/referee.py --words data/english.txt data/english.txt
python3 ch08-what-perplexity-means/referee.py --words data/hindi.txt data/hindi.txt

# Step 6 (§8.6): the telegram word by word, after the model read the novel, and
# how often the novel writes "today" and "to-day"
cargo run -q --release -- ppl --order 4 --capitals --show data/english.txt ch01-the-price-of-a-word/telegram.txt
grep -o -i -w today data/english.txt | wc -l
grep -o -i -w to-day data/english.txt | wc -l

# Step 7 (§8.7): the two replies, converted to bits a byte
cargo run -q --release -- ppl --loss 1.917 --bytes-a-piece 2.2
cargo run -q --release -- ppl --loss 2.965 --bytes-a-piece 5.6

# Step 8 (§8.8): "ppl 6.8", with GPT-2's bytes a token on the Pile
cargo run -q --release -- ppl --ppl 6.8 --bytes-a-piece 3.409

# Step 9 (§8.9, Your turn): a loss of 2.31 nats a token at 4 bytes a token,
# and the Hindi held-out text by 0 to 8 bytes known
cargo run -q --release -- ppl --loss 2.31 --bytes-a-piece 4
cargo run -q --release -- ppl --orders 8 data/hindi.txt data/hindi.txt

# Step 10: the pencil numbers, and the answers
python3 ch08-what-perplexity-means/byhand.py --answers
```

`cargo run -q --release -- quiz ch08` asks the chapter's questions, with
hints.
