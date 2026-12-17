#!/usr/bin/env python3
"""Chapter 2, "Average surprise": a referee for taar's entropy meter. It
counts a text with python3's own tools (collections.Counter, math.log2) and
prints the average surprise, sharing no code with taar's Rust.

    python3 ch02-average-surprise/referee.py data/english.txt            # bytes
    python3 ch02-average-surprise/referee.py --capitals data/english.txt # a and A as one
    python3 ch02-average-surprise/referee.py --chars data/hindi.txt      # characters

Standard library only; Python 3.9 or newer.
"""
import collections
import math
import sys


def main():
    args = sys.argv[1:]
    unit = "bytes"
    if args and args[0] in ("--capitals", "--chars"):
        unit = args.pop(0)[2:]
    if len(args) != 1:
        sys.exit("usage: referee.py [--capitals | --chars] FILE")
    data = open(args[0], "rb").read()
    if unit == "chars":
        symbols = data.decode("utf-8")
        one = "character"
    elif unit == "capitals":
        symbols = data.upper()  # bytes.upper changes only a to z
        one = "byte"
    else:
        symbols = data
        one = "byte"
    counts = collections.Counter(symbols)
    total = sum(counts.values())
    h = sum(n / total * math.log2(total / n) for n in counts.values())
    print(f"python3: {args[0]}, {unit}, {total} {one}s, {len(counts)} different: "
          f"{h:.3f} bits a {one}")


if __name__ == "__main__":
    main()
