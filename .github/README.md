# Information Theory in Practice: Compression and the Bits Behind LLMs, from Scratch in Rust — the code

This is the code for the book **Information Theory in Practice: Compression and the Bits Behind LLMs, from Scratch
in Rust**. The book is set in Varanasi. Mitali and Rohan run Akshar Labs, a three-person firm building a news reader
for a regional radio station, and they pay for every token: the Hindi bulletins cost almost five times as much as the
English ones, and nobody can say why. Mitali's grandfather, Gopal dadu, was the telegraph master at Varanasi's taar
ghar until India's telegram service closed in 2013; he priced messages by the word, and he explains each idea from
the telegraph counter. His last telegram travels through every chapter. On the way to Akshar Labs' Hindi bill, the
book builds `taar` (Hindi for wire, and for a telegram): a measuring tool written from scratch in Rust's standard
library, with no crates.

The seventeen chapters cover:

1. **The price of a word:** surprise from zero, log₂ by halving, and taar's surprise meter, letter by letter on the
   telegram (292.595 bits) and on every letter of *Pride and Prejudice*.
2. **Average surprise:** entropy as the average surprise; the novel at 4.529 bits a byte against gzip's 2.869, and
   सेवासदन in UTF-8 at 2.550 bytes a character.
3. **The guessing game:** Shannon's 1951 experiment redone on the novel (4.098, 3.305, 2.573 bits a letter with 0, 1
   and 2 letters known), and counts that look too good on their own text, the first held-out split.
4. **A code you cannot misread:** prefix codes, Kraft's sum and Huffman's tree; 4.565 binary digits a byte against
   the entropy's 4.529, read back with the same SHA-256.
5. **Fractions of a bit:** an arithmetic coder on whole-number marks, so it decodes exactly on any machine; the novel
   at 4.534 bits a byte with each byte counted once.
6. **A model and a coder:** an adaptive context model driving the coder; the novel in 182,432 bytes, 1.978 bits a
   byte, below gzip, xz and bzip2, and what the model's own table costs.
7. **Paying for the wrong guess:** cross-entropy and KL divergence; a model that has read nothing scores
   ln 256 = 5.545 nats a byte, which is 8 bits, and a loss read as bits.
8. **What perplexity means:** perplexity, bits a token and bits a byte converted into one another, and why only bits
   a byte on the same text compares two models with different tokens.
9. **A small network that guesses:** a next-byte network from zero, trained on the Mac's CPU to the same weights on
   every machine; 1.825 bits a byte on held-out English, 0.975 on सेवासदन, and overfitting seen as a gap.
10. **Prediction is compression:** the network drives chapter 5's coder and writes a file that reads back exactly
    (1.831 bits a byte, below xz and bzip2); the model's own size counted in one MDL sum.
11. **Why Hindi costs more:** BPE from scratch as a compressor, and the token tax measured with tiktoken as the
    referee: 4.73 times the English tokens for the Hindi bulletin in `cl100k_base`, 1.61 in `o200k_base`; the tax is
    in the cutting.
12. **The temperature dial:** a seeded sampler with entropy per token; temperature as a dial on entropy (0.887 →
    1.630 → 2.488 bits a byte on the network), greedy loops, top-k and top-p, and a watermark found by its z-score.
13. **KL everywhere:** distillation measured in KL, the KL penalty in RLHF (β = 0.25 against none), and how
    llama.cpp judges a smaller copy of a model by KL.
14. **Bits per weight:** chapter 9's network quantized to 8, 4, 2 and ternary (1.58) bits; bits a weight with the
    scales counted, the rise in loss and in KL, and the codes themselves entropy-coded (4.288 bits a weight).
15. **What one thing tells about another:** mutual information from a two-way table; the byte before tells 1.040
    bits about the byte after in the novel; InfoNCE's log₂ N ceiling, and the information-bottleneck debate
    reproduced with tanh against ReLU.
16. **A noisy wire:** channel capacity (0.531 bits a digit at p = 0.1), repetition, a check digit and Hamming(7,4)
    built and measured; compress first, then protect; and gradients sent as signs, with and without a memory.
17. **What no model can learn, and the close:** the floor no model can learn, a learning curve fitted on the novel,
    Kolmogorov complexity in one picture, and Akshar Labs' bill measured end to end: the Hindi bulletin is 1.20 times
    the English one in bits, and 4.73 times on the bill.

## The scope, plainly

The book does not build a transformer or a full language model, and it does not teach how to train one. Language
models appear through the numbers they produce and the choices made around them (loss, perplexity, tokens,
sampling, KL, bits per weight), and the book measures those numbers with tools it builds, plus one small network
whose only job is to guess the next byte. Results of large published models are quoted from their papers, not
re-run.

## How the code is laid out

- `code/taar`: the library and the `taar` command, std-only Rust.
- `code/chNN-*`: one folder per chapter, each with:
  - a README listing the chapter's runs as numbered steps;
  - `byhand.py`, every number the chapter works out by hand, in plain Python;
  - `run.sh`, which rebuilds taar, repeats the chapter's runs and checks the results.
- `code/quiz`: each chapter's questions for `taar quiz chNN`, an offline quiz in your own terminal, with hints; no AI
  needed.
- `code/data/fetch.sh`: downloads the book's two public-domain texts, checks their hashes and cleans them. The texts
  are never stored in this repository.
- `code/referees`: the referees that run outside taar (tiktoken, for chapter 11's token counts, in a Python
  environment of its own).
- `code/tools`: `taar-check.sh` (format, warnings, clippy, tests, `taar --version`) and the chapter checkers.
- `results/raw/`: the outputs the book quotes, from the Mac, and the Linux check's runs.

## Tags

Each chapter's code is a git tag, `ch01` to `ch17`. `git checkout chNN` gives taar as that chapter leaves it.

## Getting started

You need a terminal, git, a C linker and Rust. The linker comes with the build tools:
- on macOS, the Xcode Command Line Tools (`xcode-select --install`);
- on Ubuntu or Debian, `sudo apt install build-essential git curl python3`.

Then install Rust through rustup (https://rustup.rs), open a new terminal, and run:

```
git clone https://github.com/allthingssecurity/information-theory-in-practice-from-scratch-in-rust infotheory-book
cd infotheory-book
git checkout ch01
sh code/data/fetch.sh
cd code && cargo run -q --release -- --version
```

The first `fetch.sh` takes about 6 minutes, because Wikisource asks programs to fetch one page at a time, slowly;
the downloads stay in `code/data/raw/`, so a second run takes a second. The book's "Before you start" chapter walks
through each step, with what it printed on the author's Mac. Everything runs on the CPU: no GPU, no virtual machine
and no paid service.

## What it was run on

- **The Mac:** an Apple M4 Pro (12 cores, 48 GiB) with macOS 27.2.1, and Rust 1.100.1. Every chapter was written
  and run there, on the CPU only.
- **Linux:** Ubuntu 26.04 LTS (arm64, kernel 7.0.0-28) in a local virtual machine with 4 CPUs and 8 GiB, set up as
  "Before you start" tells a Linux reader, with Rust 1.100.1. Every chapter's `run.sh` was run there at its tag, and
  every run matched the book; those runs are in `results/raw/chNN-linux.txt`.

Times and rates come from that one laptop and that one virtual machine; yours will differ. The bits and the byte
counts the book prints came out the same on both.

taar is learning code. It is not audited and not hardened.

## The texts and their licences

- *Pride and Prejudice* (Jane Austen, 1813), Project Gutenberg eBook #1342, with Project Gutenberg's licence header
  removed. Public domain.
- *सेवासदन* (*Sevasadan*, Premchand, 1919), Hindi Wikisource's proofread transcription, with thanks to its
  proofreaders. Public domain.

`code/data/fetch.sh` downloads both from their sources and checks them against the hashes it holds; neither is
stored here. enwik8, the Hutter Prize's file, is quoted in the book, not used and not included.

## Trademarks

Python is a registered trademark of the Python Software Foundation. Rust is a trademark of the Rust Foundation.
Apple, Mac and macOS are trademarks of Apple Inc., registered in the United States and other countries. Linux is the
registered trademark of Linus Torvalds in the United States and other countries. Ubuntu is a registered trademark of
Canonical Ltd. GitHub is a trademark of GitHub, Inc. Project Gutenberg is a registered trademark of the Project
Gutenberg Literary Archive Foundation. Wikisource is a trademark of the Wikimedia Foundation. OpenAI and GPT are
trademarks of OpenAI; tiktoken is OpenAI's tokenizer library. llama.cpp and ggml are the names of the ggml project.
Other product names are trademarks of their owners. This book and taar are not affiliated with, sponsored by or
endorsed by any of the companies, foundations or projects named here. Where the book says that taar beat a
compressor on a text, that is a measured result on that text, not a claim about the product.

Akshar Labs, its radio station and every person in the story are invented.

## License

MIT; see `LICENSE`.
