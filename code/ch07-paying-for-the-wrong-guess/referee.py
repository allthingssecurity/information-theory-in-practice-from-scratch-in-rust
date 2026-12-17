#!/usr/bin/env python3
"""Chapter 7's referee: the wrong chances priced again in python3, with none
of taar's code, from the rules in the chapter and in chapter 6.

    python3 ch07-paying-for-the-wrong-guess/referee.py --lines BOOK TEXT
        TEXT's lines priced by BOOK's counts of lines: the cross-entropy, the
        entropy and the KL divergence, with math.log2 (the two days of
        section 7.2)

    python3 ch07-paying-for-the-wrong-guess/referee.py --capitals BOOK TEXT
        the same for bytes, a and A as one (the telegram, section 7.6)

    python3 ch07-paying-for-the-wrong-guess/referee.py --order K BOOK TEXT
        chapter 6's model after it read BOOK's first 90%, fixed, prices
        TEXT's last 10% with the same whole-number counts taar hands the
        coder; the surprises should add to the same number of bits
        (section 7.5; about a quarter of a minute at K = 4)

Standard library only; Python 3.9 or newer.
"""
import math
import sys
from collections import Counter

SHARED = 2 ** 16 - 256


def split_point(text):
    """code/data/README.md: 90%, moved to the start of a character."""
    s = len(text) * 9 // 10
    while s < len(text) and text[s] & 0xC0 == 0x80:
        s += 1
    return s


def wrong_chances(book, text, unit):
    if unit == "lines":
        p = Counter(text.decode().splitlines())
        q = Counter(book.decode().splitlines())
    else:
        # a one-line message loses the newline an editor ends it with
        if text.count(b"\n") <= 1:
            text = text.rstrip(b"\r\n")
        p = Counter(text.upper())
        q = Counter(book.upper())
    n, m = sum(p.values()), sum(q.values())
    h = sum(c / n * math.log2(n / c) for c in p.values())
    never = [s for s in p if q[s] == 0]
    what = "a message" if unit == "lines" else "a byte"
    if never:
        print(f"referee: {len(never)} of the text's kinds never appear in "
              f"the book: no finite cross-entropy; entropy {h:.3f} bits "
              f"{what}")
        return
    x = sum(c / n * math.log2(m / q[s]) for s, c in p.items())
    print(f"referee: {n} symbols; entropy {h:.3f} bits {what} "
          f"({h * n:.3f} in all), cross-entropy {x:.3f} ({x * n:.3f} in "
          f"all), KL divergence {x - h:.3f} ({(x - h) * n:.3f} in all)")


def learn(rows, k, before, b):
    for o in range(0, min(k, len(before)) + 1):
        ctx = bytes(before[len(before) - o:])
        row = rows[o].setdefault(ctx, {})
        row[b] = row.get(b, 0) + 1


def chances(rows, k, before):
    """Chapter 6's ladder: all 256 bytes alike, then every row that exists,
    from 0 bytes known up to k, the same steps in the same order as taar,
    so the same floating-point results."""
    p = [1.0 / 256.0] * 256
    for o in range(0, min(k, len(before)) + 1):
        row = rows[o].get(bytes(before[len(before) - o:]))
        if row is None:
            break
        n = float(sum(row.values()))
        u = float(len(row))
        f = u / (n + u)
        p = [x * f for x in p]
        for b, c in row.items():
            p[b] += c / (n + u)
    return p


def fixed(k, book, text):
    read = book[:split_point(book)]
    held = text[split_point(text):]
    rows = [dict() for _ in range(k + 1)]
    for i in range(len(read)):
        learn(rows, k, read[max(0, i - k):i], read[i])
    bits = 0.0
    for i, b in enumerate(held):
        counts = [1 + int(x * SHARED)
                  for x in chances(rows, k, held[max(0, i - k):i])]
        bits += math.log2(sum(counts) / counts[b])
    print(f"referee: order {k}, read {len(read)} bytes, fixed; the held-out "
          f"{len(held)} bytes: {bits:.1f} bits by the same whole-number "
          f"counts, {bits / len(held):.3f} bits a byte")


def main():
    args = sys.argv[1:]
    if len(args) == 3 and args[0] in ("--lines", "--capitals"):
        book = open(args[1], "rb").read()
        text = open(args[2], "rb").read()
        wrong_chances(book, text, args[0][2:])
    elif len(args) == 4 and args[0] == "--order":
        book = open(args[2], "rb").read()
        text = open(args[3], "rb").read()
        fixed(int(args[1]), book, text)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
