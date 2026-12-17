#!/usr/bin/env python3
"""Chapter 12, "The temperature dial": the referee for taar's watermark test.
It makes the green lists again in python3, with code that shares nothing with
taar's Rust, counts the green bytes of each file and works out z.

    python3 referee.py [--key KEY] FILE...

The rules are the chapter's (section 12.7). The green list after a byte b is
made by a seeded draw: splitmix64 (the generator taar's Seeded uses, chapter
9), started at KEY xor ((b + 1) shifted up 32 binary places), shuffles the
256 bytes (the Fisher-Yates shuffle: for i from 255 down to 1, swap place i
with a place drawn below i + 1); the first 128 are green. Each byte after the
first is green or not by the list of the byte before it. z = (green - n/2) /
sqrt(n/4).

Standard library only; Python 3.9 or newer.
"""
import math
import sys

KEY = 19310811
MASK = (1 << 64) - 1


class SplitMix:
    def __init__(self, seed):
        self.s = seed & MASK

    def draw(self):
        self.s = (self.s + 0x9E3779B97F4A7C15) & MASK
        z = self.s
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK
        return z ^ (z >> 31)


def green_list(key, before):
    r = SplitMix(key ^ ((before + 1) << 32))
    order = list(range(256))
    for i in range(255, 0, -1):
        j = r.draw() % (i + 1)
        order[i], order[j] = order[j], order[i]
    return set(order[:128])


def main(args):
    key = KEY
    if args[:1] == ["--key"]:
        key, args = int(args[1]), args[2:]
    if not args:
        sys.exit(__doc__)
    lists = [green_list(key, b) for b in range(256)]
    for path in args:
        with open(path, "rb") as f:
            t = f.read()
        n = len(t) - 1
        green = sum(1 for i in range(1, len(t)) if t[i] in lists[t[i - 1]])
        z = (green - n / 2) / math.sqrt(n / 4)
        print(f"referee (python3, key {key}): {path}: {green} green of {n} bytes, z = {z:.2f}")


if __name__ == "__main__":
    main(sys.argv[1:])
