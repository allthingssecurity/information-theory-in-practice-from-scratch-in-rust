#!/usr/bin/env python3
"""Chapter 4's referee: python3's own Huffman code, without taar's code.

    python3 ch04-a-code-you-cannot-misread/referee.py TEXT [FILE.taar]

Counts TEXT's bytes with collections.Counter, builds Huffman's code with
heapq (the two smallest piles joined again and again), and prints its average
length in binary digits a byte beside the entropy. Given a file that
`taar huff --encode` wrote, it reads the file's code table, rebuilds the
codewords by the counting rule (RFC 1951, 3.2.2), decodes the coded text
with its own loop, and says whether the result has TEXT's SHA-256.

Standard library only; Python 3.9 or newer.
"""
import collections
import hashlib
import heapq
import math
import sys


def huffman_lengths(counts):
    piles = [(n, s, [s]) for s, n in sorted(counts.items())]
    heapq.heapify(piles)
    length = {s: 0 for s in counts}
    if len(piles) == 1:
        length[piles[0][1]] = 1
        return length
    made = 256
    while len(piles) > 1:
        a = heapq.heappop(piles)
        b = heapq.heappop(piles)
        for s in a[2] + b[2]:
            length[s] += 1
        heapq.heappush(piles, (a[0] + b[0], made, a[2] + b[2]))
        made += 1
    return length


def read_back(data):
    if data[:5] != b"taarH":
        sys.exit("referee: not a file taar huff --encode wrote")
    n = int.from_bytes(data[5:13], "big")
    lengths = data[13:269]
    book, nxt, at = {}, 0, 0
    for l, s in sorted((l, s) for s, l in enumerate(lengths) if l):
        nxt <<= l - at
        at = l
        book[(l, nxt)] = s
        nxt += 1
    out = bytearray()
    word = l = 0
    for byte in data[269:]:
        for i in range(7, -1, -1):
            if len(out) == n:
                break
            word = word << 1 | (byte >> i) & 1
            l += 1
            s = book.get((l, word))
            if s is not None:
                out.append(s)
                word = l = 0
    return bytes(out)


def main():
    if len(sys.argv) not in (2, 3):
        sys.exit(__doc__)
    text = open(sys.argv[1], "rb").read()
    counts = collections.Counter(text)
    total = len(text)
    length = huffman_lengths(counts)
    digits = sum(counts[s] * length[s] for s in counts)
    h = sum(n / total * math.log2(total / n) for n in counts.values())
    print(f"referee: {sys.argv[1]}, {total} bytes, {len(counts)} different")
    print(f"referee: Huffman {digits / total:.3f} binary digits a byte "
          f"({digits} digits), entropy {h:.3f} bits a byte")
    if len(sys.argv) == 3:
        back = read_back(open(sys.argv[2], "rb").read())
        same = hashlib.sha256(back).digest() == hashlib.sha256(text).digest()
        print(f"referee: {sys.argv[2]} read back by python3: {len(back)} bytes, "
              f"{'the same SHA-256 as' if same else 'NOT the same as'} {sys.argv[1]}")


main()
