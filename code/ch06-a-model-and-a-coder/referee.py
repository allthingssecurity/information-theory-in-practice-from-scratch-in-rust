#!/usr/bin/env python3
"""Chapter 6's referee: the model that learns as it goes, written again in
python3 with none of taar's code, from the rule in the chapter.

    python3 ch06-a-model-and-a-coder/referee.py --capitals data/english.txt \
        ch01-the-price-of-a-word/telegram.txt
        both ends read the novel first (a and A as one), then the telegram is
        priced letter by letter with the same whole-number counts taar gives
        the coder: the surprises should add to the same number of bits.

    python3 ch06-a-model-and-a-coder/referee.py data/english.txt
        the whole novel learned as it goes, each byte priced by its blended
        chance itself (no marks: the chance is not rounded to whole counts);
        about half a minute.

The rule: start with all 256 bytes alike; for each context from 0 to K bytes
that has a row, keep (count + kinds × chance so far) / (total + kinds) for
every byte, where kinds is how many different bytes the row has seen.
Standard library only; Python 3.9 or newer.
"""
import math
import sys

K = 4
SHARED = 2 ** 16 - 256


def learn(rows, before, b):
    for o in range(0, min(K, len(before)) + 1):
        ctx = bytes(before[len(before) - o:])
        row = rows[o].setdefault(ctx, {})
        row[b] = row.get(b, 0) + 1


def row_of(rows, before, o):
    return rows[o].get(bytes(before[len(before) - o:]))


def chances(rows, before):
    """Every byte's chance, as taar works it (the same steps, the same
    order, so the same floating-point results)."""
    p = [1.0 / 256.0] * 256
    for o in range(0, min(K, len(before)) + 1):
        row = row_of(rows, before, o)
        if row is None:
            break
        n = float(sum(row.values()))
        u = float(len(row))
        f = u / (n + u)
        p = [x * f for x in p]
        for b, c in row.items():
            p[b] += c / (n + u)
    return p


def chance_of(rows, before, b):
    """One byte's chance, the same ladder worked for that byte alone."""
    p = 1.0 / 256.0
    for o in range(0, min(K, len(before)) + 1):
        row = row_of(rows, before, o)
        if row is None:
            break
        n = sum(row.values())
        u = len(row)
        p = (row.get(b, 0) + u * p) / (n + u)
    return p


def main():
    args = sys.argv[1:]
    caps = "--capitals" in args
    args = [a for a in args if a != "--capitals"]
    rows = [dict() for _ in range(K + 1)]
    if len(args) == 2:
        text = open(args[0], "rb").read()
        msg = open(args[1], "rb").read().rstrip(b"\r\n")
        if caps:
            text, msg = text.upper(), msg.upper()
        for i in range(len(text)):
            learn(rows, text[:i][-K:], text[i])
        bits = 0.0
        for i, b in enumerate(msg):
            before = msg[:i]
            counts = [1 + int(x * SHARED) for x in chances(rows, before)]
            bits += math.log2(sum(counts) / counts[b])
            learn(rows, before[-K:], b)
        print(f"referee: the telegram, {len(msg)} bytes, {bits:.3f} bits by "
              f"the same whole-number counts (order {K}, after "
              f"{len(text)} bytes read first)")
    elif len(args) == 1:
        text = open(args[0], "rb").read()
        bits = 0.0
        for i, b in enumerate(text):
            before = text[max(0, i - K):i]
            bits += math.log2(1.0 / chance_of(rows, before, b))
            learn(rows, before, b)
        print(f"referee: {args[0]}, {len(text)} bytes learned as they come, "
              f"order {K}: {bits:.1f} bits by the chances themselves, "
              f"{bits / len(text):.3f} bits a byte (no marks)")
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
