#!/usr/bin/env python3
"""Chapter 8's referee: the cuttings and the word model again in python3,
with none of taar's code, from the rules in the chapter.

    python3 ch08-what-perplexity-means/referee.py --cuts TEXT
        TEXT's held-out last 10% cut three ways: its bytes, its characters
        (python3's own UTF-8 decoder) and its words (str.split, the runs
        between spaces, tabs and line ends)

    python3 ch08-what-perplexity-means/referee.py --words BOOK TEXT
        the word model: BOOK's first 90% cut into tokens (a run of letters
        and figures, or one other character) and counted; TEXT's last 10%
        priced token by token, a new token by the escape and its spelling;
        the surprises should add to the same number of bits as taar's

Standard library only; Python 3.9 or newer.
"""
import math
import sys
from collections import Counter


def split_point(text):
    """code/data/README.md: 90%, moved to the start of a character."""
    s = len(text) * 9 // 10
    while s < len(text) and text[s] & 0xC0 == 0x80:
        s += 1
    return s


def letter(c):
    """Letters and figures of any script, and the Devanagari block (its
    vowel signs and its virama) except its two full stops."""
    return c.isalnum() or ("ऀ" <= c <= "ॿ" and c not in "।॥")


def tokens(text):
    out, run = [], []
    for c in text.decode("utf-8"):
        if letter(c):
            run.append(c)
        else:
            if run:
                out.append("".join(run).encode())
                run = []
            out.append(c.encode())
    if run:
        out.append("".join(run).encode())
    return out


def cuts(path):
    t = open(path, "rb").read()
    t = t[split_point(t):]
    s = t.decode("utf-8")
    print(f"referee: {path} held-out: {len(t)} bytes, {len(s)} characters, "
          f"{len(s.split())} words")


def words(book, path):
    b = open(book, "rb").read()
    t = open(path, "rb").read()
    train = tokens(b[:split_point(b)])
    test = tokens(t[split_point(t):])
    counts = Counter(train)
    n, u = len(train), len(counts)
    spell = [1] * 257
    for tok in train:
        for x in tok:
            spell[x] += 1
        spell[256] += 1
    st = sum(spell)
    bits, new = 0.0, 0
    for tok in test:
        c = counts.get(tok, 0)
        if c:
            bits += math.log2((n + u) / c)
        else:
            new += 1
            bits += math.log2((n + u) / u)
            bits += sum(math.log2(st / spell[x]) for x in tok)
            bits += math.log2(st / spell[256])
    nb = len(t) - split_point(t)
    print(f"referee: word model, {n} tokens counted, {u} different; held-out "
          f"{len(test)} tokens, {new} new; {bits:.3f} bits, "
          f"{bits / nb:.3f} bits a byte, {bits / len(test):.3f} bits a token")


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["--cuts"] and len(a) == 2:
        cuts(a[1])
    elif a[:1] == ["--words"] and len(a) == 3:
        words(a[1], a[2])
    else:
        sys.exit(__doc__)
