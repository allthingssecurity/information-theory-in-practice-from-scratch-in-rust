#!/usr/bin/env python3
"""Chapter 10's referee: python3 reads back a file `taar netzip --encode`
wrote, with none of taar's code. It reads the network (struct), runs it
forward, turns each guess into marks by chapter 6's rule, and decodes with
its own arithmetic decoder (Witten, Neal and Cleary, 1987, on a ruler of
2^32 marks, as in chapter 5's referee).

It runs the network two ways:

  - in 32 bits: every addition, multiplication and division rounded to a
    32-bit float, in taar's order, with taar's own e^x and tanh (made of +
    and x only). Python computes in 64 bits; rounding each result to 32 bits
    straight away gives the 32-bit answer exactly, for these four
    operations, because 64 bits hold more than twice the 24 binary digits a
    32-bit float keeps.
  - in 64 bits, with math.exp and math.tanh: the same network, the same
    steps, a different calculator.

    python3 ch10-prediction-is-compression/referee.py NET CODED TEXT
        CODED read back both ways and compared with TEXT

Standard library only; Python 3.9 or newer. Slow (plain loops): a few
seconds a byte in 64 bits less, so keep TEXT short (the telegram).
"""
import math
import struct
import sys
from array import array

TOP, HALF, QUARTER = 2 ** 32 - 1, 2 ** 31, 2 ** 30
SHARED = 65536 - 256


def f32(x):
    """x rounded to the nearest 32-bit float."""
    return struct.unpack("<f", struct.pack("<f", x))[0]


def load(path):
    f = open(path, "rb").read()
    assert f[:5] == b"taarN", f"{path}: not a network saved by taar train"
    known, width, hidden = struct.unpack("<3I", f[5:17])
    p = struct.unpack(f"<{(len(f) - 33) // 4}f", f[33:])
    at = 256 * width
    emb = [p[b * width:(b + 1) * width] for b in range(256)]
    layers = []
    n_in = known * width
    for n_out in (hidden, hidden, 256):
        w = [p[at + k * n_out:at + (k + 1) * n_out] for k in range(n_in)]
        at += n_in * n_out
        layers.append((w, p[at:at + n_out]))
        at += n_out
        n_in = n_out
    assert at == len(p), "the file's size does not match its shape"
    # the fingerprint taar writes in the file: FNV-1a over the shape and
    # every parameter's 4 bytes
    h = 0xCBF29CE484222325
    for byte in f[5:17] + f[33:]:
        h = ((h ^ byte) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return known, emb, layers, h


# taar's e^x and tanh (chapter 9's net.rs), every step rounded to 32 bits
LOG2_E = f32(1 / math.log(2))
LN2_HI, LN2_LO = f32(0.693_145_75), f32(1.428_606_8e-6)
INV = [f32(1 / c) for c in (720.0, 120.0, 24.0, 6.0, 2.0, 1.0, 1.0)]


def exp32(x):
    x = min(max(x, -87.0), 88.0)
    k = math.floor(f32(f32(x * LOG2_E) + 0.5))
    r = f32(f32(x - f32(k * LN2_HI)) - f32(k * LN2_LO))
    p = INV[0]
    for c in INV[1:]:
        p = f32(f32(p * r) + c)
    return f32(p * 2.0 ** k)


def tanh32(x):
    if abs(x) > 9.0:
        return math.copysign(1.0, x)
    e = exp32(f32(2.0 * x))
    return f32(f32(e - 1.0) / f32(e + 1.0))


def chances32(net, before):
    known, emb, layers, _ = net
    x = [v for b in before[-known:] for v in emb[b]]
    for n, (w, b) in enumerate(layers):
        y = array("f", b)
        for xk, wk in zip(x, w):
            # input k's share of every output, rounded, then added, rounded
            prod = array("f", [xk * v for v in wk])
            y = array("f", [s + t for s, t in zip(y, prod)])
        x = [tanh32(v) for v in y] if n < 2 else list(y)
    m = max(x)
    e = [exp32(f32(v - m)) for v in x]
    total = 0.0
    for v in e:
        total = f32(total + v)
    return [f32(v / total) for v in e]


def chances64(net, before):
    known, emb, layers, _ = net
    x = [v for b in before[-known:] for v in emb[b]]
    for n, (w, b) in enumerate(layers):
        y = list(b)
        for xk, wk in zip(x, w):
            for j, v in enumerate(wk):
                y[j] += xk * v
        x = [math.tanh(v) for v in y] if n < 2 else y
    m = max(x)
    e = [math.exp(v - m) for v in x]
    t = sum(e)
    return [v / t for v in e]


def marks(chances):
    """Where every byte's stretch starts: 1 mark each, the rest shared out
    by the chances and rounded down (chapter 6's rule)."""
    starts = [0]
    for p in chances:
        starts.append(starts[-1] + 1 + math.floor(p * SHARED))
    return starts


def read_back(net, digits, n, chances):
    """n bytes read back from the coded digits, guessing each from the ones
    read before it."""
    def digit(i):
        return digits[i] if i < len(digits) else 0
    low, high, value, nxt = 0, TOP, 0, 0
    for _ in range(32):
        value = 2 * value + digit(nxt)
        nxt += 1
    t = bytearray(b"\n" * net[0])
    for _ in range(n):
        starts = marks(chances(net, t))
        total = starts[256]
        width = high - low + 1
        c = ((value - low + 1) * total - 1) // width
        b = max(s for s in range(256) if starts[s] <= c)
        t.append(b)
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
    return bytes(t[net[0]:])


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    net = load(sys.argv[1])
    coded = open(sys.argv[2], "rb").read()
    text = open(sys.argv[3], "rb").read()
    name = sys.argv[3].split("/")[-1]
    assert coded[:5] == b"taarP", f"{sys.argv[2]}: not a file taar netzip wrote"
    fp, n = struct.unpack(">QQ", coded[5:21])
    print(f"referee: fingerprint in the file {fp:016x}, of the network {net[3]:016x}: "
          f"{'the same' if fp == net[3] else 'different'}")
    digits = [(byte >> (7 - i)) & 1 for byte in coded[21:] for i in range(8)]
    for label, how in (("32 bits, taar's e^x and tanh", chances32),
                       ("64 bits, math.exp and math.tanh", chances64)):
        back = read_back(net, digits, n, how)
        if back == text:
            print(f"referee ({label}): {n} bytes read back, the same as {name}")
        else:
            first = next(i for i in range(n) if i >= len(text) or back[i] != text[i])
            print(f"referee ({label}): {n} bytes read back, different from {name} "
                  f"from byte {first + 1}: {back[:first + 8]!r}")


if __name__ == "__main__":
    main()
