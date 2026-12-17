# Chapter 11: Why Hindi costs more

What this folder holds:

- `byhand.py`: every number the chapter works with a pencil, worked again by
  python3 (optional; standard library only): the merges of `stop.txt` step by
  step, तार's first merge, the tokens a character of each tokenizer, the bits
  a token's number takes, the bill split into characters and tokens a
  character, and the bulletins' bits a token.
- `referee.py`: python3 learns the same merges with code of its own (no line
  of taar's), so `run.sh` can compare its merge list with taar's.
- `stop.txt`, `send.txt`: the two small texts the chapter merges by hand.
- `bulletin-en.txt`, `bulletin-hi.txt`: the station's 7 a.m. bulletin of
  Tuesday 3 November 2026, in English and in Hindi, the same eleven items.
  The pair was written for this book, like the station.
- `telegram-hi.txt`: Gopal dadu's telegram in Hindi, written for this book.
- `gpt-4o-en.txt`, `gpt-4o-hi.txt`: the sentence OpenAI's GPT-4o page (May
  2024) used to count tokens in English and Hindi (research/notes-ch11.md).
- `taar.txt`: the word तार (taar), 3 characters and 9 bytes.
- `run.sh`: reruns every run the chapter quotes into `results/raw/ch11-*.txt`
  and checks the fixed numbers (for verifiers; you do not need it).

The tokenizer is `taar/src/bpe.rs`. The chapter also uses chapter 1's
`telegram.txt`, in `ch01-the-price-of-a-word/`, chapter 8's `taar ppl`, and
the public referee in `referees/tiktoken/` (optional, with its own README).

The runs, in the order the chapter shows them. Stand in the `code` folder of
your checkout (`git checkout ch11`), with the texts fetched once
(`sh code/data/fetch.sh` from the checkout's root, "Before you start").

```
# Step 1 (§11 opening): the two bulletins by chapter 6's model, each after
# reading its own novel, in bits
cargo run -q --release -- ppl --order 4 data/english.txt ch11-why-hindi-costs-more/bulletin-en.txt
cargo run -q --release -- ppl --order 4 data/hindi.txt ch11-why-hindi-costs-more/bulletin-hi.txt

# Step 2 (§11.3): the merges of section 11.2, learned by taar, and Your turn's
# SEND MONEY
cargo run -q --release -- bpe --merges 10 --train ch11-why-hindi-costs-more/stop.txt --show ch11-why-hindi-costs-more/stop.txt
cargo run -q --release -- bpe --merges 20 --train ch11-why-hindi-costs-more/send.txt --show ch11-why-hindi-costs-more/send.txt

# Step 3 (§11.4): 4,000 merges learned from the English novel's first 90%,
# the held-out English and Hindi cut with them (a few seconds)
cargo run -q --release -- bpe --merges 4000 --train data/english.txt --held-out --sweep data/english.txt data/hindi.txt

# Step 4 (§11.4): Rohan's bigger vocabulary, 16,000 merges asked for (about
# ten seconds)
cargo run -q --release -- bpe --merges 16000 --train data/english.txt --held-out --sweep data/english.txt data/hindi.txt

# Step 5 (§11.5): 4,000 merges learned from both novels
cargo run -q --release -- bpe --merges 4000 --train data/english.txt --train data/hindi.txt --held-out --sweep data/english.txt data/hindi.txt

# Step 6 (§11.4, §11.5): taar saves its merge list (--save, to
# merges-english.txt and merges-both.txt in code/), python3's referee learns
# the same merges into referee-*.txt and prints its token counts, and cmp
# prints nothing when two lists are the same file. Then the compressors on
# the held-out English text alone (73,792 bytes)
cargo run -q --release -- bpe --merges 4000 --train data/english.txt --held-out --save merges-english.txt data/english.txt
python3 ch11-why-hindi-costs-more/referee.py --merges 4000 --train data/english.txt --held-out --save referee-english.txt data/english.txt data/hindi.txt
cmp referee-english.txt merges-english.txt
cargo run -q --release -- bpe --merges 4000 --train data/english.txt --train data/hindi.txt --held-out --save merges-both.txt data/english.txt
python3 ch11-why-hindi-costs-more/referee.py --merges 4000 --train data/english.txt --train data/hindi.txt --held-out --save referee-both.txt data/english.txt data/hindi.txt
cmp referee-both.txt merges-both.txt
tail -c 73792 data/english.txt | gzip -9 -c | wc -c
tail -c 73792 data/english.txt | xz -9 -T1 -c | wc -c
tail -c 73792 data/english.txt | bzip2 -9 -c | wc -c
rm referee-english.txt merges-english.txt referee-both.txt merges-both.txt
```

Step 7 needs tiktoken, in a Python environment of its own outside your
checkout: `referees/tiktoken/README.md`, step 1, makes it (about 30 MB with
the two encoding files). The commands below assume it is the folder
`tiktoken-venv` beside your checkout, which is `../../tiktoken-venv` from
`code/`.

```
# Step 7 (§11.6): tiktoken's two encodings on the held-out texts, on GPT-4o's
# sentence and on तार; then taar's tokenizer that read both novels on the
# same, and how often the letters तार come in सेवासदन (76)
../../tiktoken-venv/bin/python referees/tiktoken/count.py --held-out data/english.txt data/hindi.txt
../../tiktoken-venv/bin/python referees/tiktoken/count.py --show ch11-why-hindi-costs-more/gpt-4o-hi.txt ch11-why-hindi-costs-more/gpt-4o-en.txt ch11-why-hindi-costs-more/taar.txt
cargo run -q --release -- bpe --merges 4000 --train data/english.txt --train data/hindi.txt --show ch11-why-hindi-costs-more/gpt-4o-hi.txt ch11-why-hindi-costs-more/gpt-4o-en.txt ch11-why-hindi-costs-more/taar.txt
grep -o 'तार' data/hindi.txt | wc -l

# Step 8 (§11.7): the bulletin pair, by tiktoken and by taar's two
# tokenizers (each learned from the whole novels)
../../tiktoken-venv/bin/python referees/tiktoken/count.py ch11-why-hindi-costs-more/bulletin-en.txt ch11-why-hindi-costs-more/bulletin-hi.txt
cargo run -q --release -- bpe --merges 4000 --train data/english.txt ch11-why-hindi-costs-more/bulletin-en.txt ch11-why-hindi-costs-more/bulletin-hi.txt
cargo run -q --release -- bpe --merges 4000 --train data/english.txt --train data/hindi.txt ch11-why-hindi-costs-more/bulletin-en.txt ch11-why-hindi-costs-more/bulletin-hi.txt

# Step 9 (§11.8): the telegram in English and in Hindi, piece by piece
cargo run -q --release -- bpe --merges 4000 --train data/english.txt --show ch01-the-price-of-a-word/telegram.txt ch11-why-hindi-costs-more/telegram-hi.txt
cargo run -q --release -- bpe --merges 4000 --train data/english.txt --train data/hindi.txt --show ch01-the-price-of-a-word/telegram.txt ch11-why-hindi-costs-more/telegram-hi.txt
../../tiktoken-venv/bin/python referees/tiktoken/count.py --show ch01-the-price-of-a-word/telegram.txt ch11-why-hindi-costs-more/telegram-hi.txt

# Step 10 (Your turn 3): learned from the Hindi novel only
cargo run -q --release -- bpe --merges 4000 --train data/hindi.txt --held-out data/english.txt data/hindi.txt
```

Optional: `referees/tiktoken/README.md`, step 3, measures the token tax on
the FLORES-200 sentences Petrov and colleagues used
(`results/raw/ch11-flores.txt`).

`python3 ch11-why-hindi-costs-more/byhand.py` prints the pencil numbers;
`--answers` adds the answers to the Guess first boxes, Your turn, the quiz
and the Part 4 review.
