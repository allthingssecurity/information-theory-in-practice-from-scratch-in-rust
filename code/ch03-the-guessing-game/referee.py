#!/usr/bin/env python3
"""Chapter 3, "The guessing game": a referee for taar's counts with letters
known. It counts every window of k + 1 letters with python3's own tools
(collections.Counter, math.log2, re) and prints the average surprise of a
letter when the k before it are known, sharing no code with taar's Rust.

    python3 ch03-the-guessing-game/referee.py 3 data/english.txt            # bytes
    python3 ch03-the-guessing-game/referee.py --letters 3 data/english.txt  # Shannon's 27
    python3 ch03-the-guessing-game/referee.py --letters --held-out 9 data/english.txt

Shannon's 27 letters here: small letters made capitals, every run of other
bytes made one space, and the spaces at either end dropped. --held-out counts
the first 90% of the bytes (code/data/README.md) and scores the last 10%.
Standard library only; Python 3.9 or newer.
"""
import collections
import math
import re
import sys


def letters(data):
    return re.sub(rb"[^A-Z]+", b" ", data.upper()).strip(b" ")


def counts(text, k):
    rows = collections.Counter()
    pairs = collections.Counter()
    for i in range(k, len(text)):
        rows[text[i - k:i]] += 1
        pairs[text[i - k:i + 1]] += 1
    return rows, pairs


def average(text, k):
    rows, pairs = counts(text, k)
    total = sum(pairs.values())
    return sum(n / total * math.log2(rows[w[:-1]] / n) for w, n in pairs.items())


def known(one, j):
    return one if j == 1 else one + "s"


def main():
    args = sys.argv[1:]
    as_letters = "--letters" in args
    held_out = "--held-out" in args
    args = [a for a in args if a not in ("--letters", "--held-out")]
    if len(args) != 2:
        sys.exit("usage: referee.py [--letters] [--held-out] K FILE")
    k, path = int(args[0]), args[1]
    data = open(path, "rb").read()
    split = len(data) * 9 // 10
    while split < len(data) and data[split] & 0xC0 == 0x80:
        split += 1
    text = letters(data) if as_letters else data
    cut = len(letters(data[:split])) if as_letters else split
    one = "letter" if as_letters else "byte"
    for j in range(k + 1):
        if not held_out:
            print(f"python3: {path}, {j} {known(one, j)} known: {average(text, j):.3f} bits a {one}")
            continue
        rows, pairs = counts(text[:cut], j)
        never, bits = 0, 0.0
        for i in range(cut, len(text)):
            n = pairs[text[i - j:i + 1]]
            if n == 0:
                never += 1
            else:
                bits += math.log2(rows[text[i - j:i]] / n)
        scored = len(text) - cut
        print(f"python3: {path}, {j} {known(one, j)} known: {average(text[:cut], j):.3f} bits a "
              f"{one} on the first 90%; held-out: {never} of {scored} never seen, the "
              f"others {bits / (scored - never):.3f} bits a {one}")


if __name__ == "__main__":
    main()
