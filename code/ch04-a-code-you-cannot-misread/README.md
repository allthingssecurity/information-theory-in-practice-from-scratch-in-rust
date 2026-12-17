# Chapter 4: A code you cannot misread

What this folder holds:

- `byhand.py`: every number the chapter works with a pencil, worked again by
  python3 (optional; standard library only).
- `referee.py`: python3's own Huffman code for a text (`collections.Counter`,
  `heapq`), and a second reader for a file `taar huff --encode` wrote: it
  decodes the file with its own loop, without taar's code, and compares the
  SHA-256.
- `run.sh`: reruns every run the chapter quotes into `results/raw/ch04-*.txt`
  and checks the fixed numbers (for verifiers; you do not need it).

The chapter also uses chapter 1's `spike.txt` and `telegram.txt`, in
`ch01-the-price-of-a-word/`.

The runs, in the order the chapter shows them. Stand in the `code` folder of
your checkout (`git checkout ch04`), with the texts fetched once
(`sh code/data/fetch.sh` from the checkout's root, "Before you start").

```
# Step 1 (§4 opening): chapter 3's number for the novel, three bytes known
cargo run -q --release -- entropy --order 3 data/english.txt

# Step 2 (§4.3): Huffman's code for Gopal dadu's spike of 20 forms
cargo run -q --release -- huff --lines ch01-the-price-of-a-word/spike.txt

# Step 3 (§4.4): Huffman's code for the novel's bytes
cargo run -q --release -- huff data/english.txt

# Step 4 (§4.5): the telegram, coded with the novel's code (a and A as one)
cargo run -q --release -- huff --capitals data/english.txt ch01-the-price-of-a-word/telegram.txt

# Step 5 (§4.6): the novel written as a file, then read back
cargo run -q --release -- huff --encode data/english.txt lab/out/english.taar
cargo run -q --release -- huff --decode lab/out/english.taar lab/out/english.out.txt

# Step 6 (§4.6): the two fingerprints (Linux: sha256sum in place of shasum -a 256);
# then one binary digit of the file's 300,000th byte flipped, the copy decoded,
# and the bytes that differ from the novel counted
shasum -a 256 data/english.txt lab/out/english.out.txt
python3 -c "import sys; d = bytearray(open(sys.argv[1], 'rb').read()); d[299999] ^= 1; open(sys.argv[2], 'wb').write(d); print('flipped: one binary digit of byte 300000 of', sys.argv[1], 'into', sys.argv[2])" lab/out/english.taar lab/out/flip.taar
cargo run -q --release -- huff --decode lab/out/flip.taar lab/out/flip.txt
python3 -c "import sys; a = open(sys.argv[1], 'rb').read(); b = open(sys.argv[2], 'rb').read(); d = [i for i, (x, y) in enumerate(zip(a, b)) if x - y]; print(f'bytes that differ: {len(d)} of {len(a)}, the first is byte {d[0] + 1}'); print('the novel: ', a[d[0] - 20:d[0] + 10].decode()); print('read back: ', b[d[0] - 20:d[0] + 10].decode())" data/english.txt lab/out/flip.txt

# Step 7 (§4.6): the referee reads taar's file with its own code
python3 ch04-a-code-you-cannot-misread/referee.py data/english.txt lab/out/english.taar

# Step 8 (§4.6): the compressors on the novel, in bytes
gzip -9 -c data/english.txt | wc -c
bzip2 -9 -c data/english.txt | wc -c
xz -9 -T1 -c data/english.txt | wc -c

# Step 9 (§4.7): Rohan's code, the shortest codewords by rank
cargo run -q --release -- huff --rank data/english.txt

# Step 10 (§4.8): one Huffman code for each row of chapter 3's table
cargo run -q --release -- huff --order 4 data/english.txt

# Step 11 (§4.10, Your turn): the Hindi novel, by bytes and by characters
cargo run -q --release -- huff data/hindi.txt
cargo run -q --release -- huff --chars data/hindi.txt
cargo run -q --release -- huff --order 3 data/hindi.txt

# Step 12: the tests (the spike's code, Kraft's sum, round trips, and a broken
# file: cut short, or a code table whose Kraft's sum is above 1)
cargo test -q --release

# Step 13 (optional): the by-hand numbers, then with the answers
python3 ch04-a-code-you-cannot-misread/byhand.py
python3 ch04-a-code-you-cannot-misread/byhand.py --answers

# Step 14: the chapter's questions, and the review before Part 2
cargo run -q --release -- quiz ch04
cargo run -q --release -- quiz part2-review
```

`taar huff TEXT` counts TEXT byte by byte; `--capitals` counts a and A as
one, `--chars` counts characters as UTF-8 stores them, `--lines` counts each
line as one message. A second file after TEXT is coded with TEXT's code, letter
by letter, and read back; a `-` there reads it from a pipe. `--encode` and
`--decode` work on bytes only. `lab/out/` is a scratch folder git ignores;
taar makes it the first time it writes there.

gzip and bzip2 come with macOS and with most Linux systems. xz comes with
most Linux systems (the package `xz-utils` on Debian and Ubuntu); on a Mac,
install it with Homebrew (`brew install xz`), or leave that line out. Apple's
gzip and GNU gzip write slightly different files, so a Linux gzip gives a
size a little different from the book's.

The outputs the chapter quotes are in `results/raw/`: `ch04-wall.txt`,
`ch04-spike.txt`, `ch04-novel.txt`, `ch04-telegram.txt`, `ch04-encode.txt`,
`ch04-decode.txt`, `ch04-sha.txt`, `ch04-flip.txt`, `ch04-time.txt`, `ch04-referee.txt`,
`ch04-compressors.txt`, `ch04-rank.txt`, `ch04-orders.txt`, `ch04-hindi.txt`,
`ch04-test.txt` and `ch04-byhand.txt`.
