#!/usr/bin/env python3
"""Chapter 5's referee: python3 codes a file with its own byte counts, by the
rule of Witten, Neal and Cleary (1987) on a ruler of 2^32 marks, without
taar's code, and reads it back. It prints the sum of the surprises
(math.log2), the binary digits written, and whether the text came back.

    python3 code/ch05-fractions-of-a-bit/referee.py FILE

Standard library only; Python 3.9 or newer. A few seconds for the novel.
"""
import math
import sys

TOP, HALF, QUARTER = 2 ** 32 - 1, 2 ** 31, 2 ** 30


def code(text, starts, total):
    low, high, waiting = 0, TOP, 0
    out = []
    for b in text:
        width = high - low + 1
        high = low + width * starts[b + 1] // total - 1
        low = low + width * starts[b] // total
        while True:
            if high < HALF:
                out.append(0)
                out.extend([1] * waiting)
                waiting = 0
            elif low >= HALF:
                out.append(1)
                out.extend([0] * waiting)
                waiting = 0
                low -= HALF
                high -= HALF
            elif low >= QUARTER and high < HALF + QUARTER:
                waiting += 1
                low -= QUARTER
                high -= QUARTER
            else:
                break
            low, high = 2 * low, 2 * high + 1
    waiting += 1
    d = 0 if low < QUARTER else 1
    out.append(d)
    out.extend([1 - d] * waiting)
    return out


def read_back(digits, n, starts, total):
    def digit(i):
        return digits[i] if i < len(digits) else 0
    low, high, value, nxt = 0, TOP, 0, 0
    for _ in range(32):
        value = 2 * value + digit(nxt)
        nxt += 1
    out = bytearray()
    for _ in range(n):
        width = high - low + 1
        c = ((value - low + 1) * total - 1) // width
        b = max(s for s in range(256) if starts[s] <= c and starts[s + 1] > starts[s])
        out.append(b)
        high = low + width * starts[b + 1] // total - 1
        low = low + width * starts[b] // total
        while True:
            if high < HALF:
                pass
            elif low >= HALF:
                low, high, value = low - HALF, high - HALF, value - HALF
            elif low >= QUARTER and high < HALF + QUARTER:
                low, high, value = low - QUARTER, high - QUARTER, value - QUARTER
            else:
                break
            low, high = 2 * low, 2 * high + 1
            value = 2 * value + digit(nxt)
            nxt += 1
    return bytes(out)


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: python3 referee.py FILE")
    path = sys.argv[1]
    with open(path, "rb") as f:
        text = f.read()
    counts = [0] * 256
    for b in text:
        counts[b] += 1
    starts = [0]
    for n in counts:
        starts.append(starts[-1] + n)
    total = len(text)
    bits = sum(n * math.log2(total / n) for n in counts if n)
    digits = code(text, starts, total)
    back = read_back(digits, total, starts, total)
    print(f"referee: {path}, {total} bytes, {sum(1 for n in counts if n)} different")
    print(f"referee: the surprises add to {bits:.1f} bits ({bits / total:.3f} bits a byte)")
    print(f"referee: coded text {len(digits)} binary digits, {(len(digits) + 7) // 8} bytes")
    print(f"referee: read back: {'the same text' if back == text else 'a different text'}")


if __name__ == "__main__":
    main()
