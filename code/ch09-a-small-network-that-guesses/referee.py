#!/usr/bin/env python3
"""Chapter 9's referee: a network saved by `taar train --save`, read by
python3 and run forward with none of taar's code: struct to read the 4-byte
numbers, math.tanh and math.exp for the squashing and the shares, and plain
loops for the weighted sums. Its bits should equal taar's to the printed
three decimals (python3 adds in 64-bit numbers, taar in 32-bit ones, so the
last digits of a long sum can differ a little).

    python3 ch09-a-small-network-that-guesses/referee.py NET MESSAGE
        the message's bits, as `taar train --load NET --show MESSAGE`
        prints them (the bytes before the first are line ends, as there)

Standard library only; Python 3.9 or newer. Plain loops are slow, but the
telegram takes under a second.
"""
import math
import struct
import sys


def load(path):
    f = open(path, "rb").read()
    assert f[:5] == b"taarN", f"{path}: not a network saved by taar train"
    known, width, hidden = struct.unpack("<3I", f[5:17])
    seed, steps = struct.unpack("<2Q", f[17:33])
    p = struct.unpack(f"<{(len(f) - 33) // 4}f", f[33:])
    # the same order as taar's Net: embeddings, then each layer's weights
    # (one row of outputs for each input) and its biases
    at = 256 * width
    emb = [p[b * width:(b + 1) * width] for b in range(256)]
    layers = []
    n_in = known * width
    for n_out in (hidden, hidden, 256):
        w = [p[at + k * n_out:at + (k + 1) * n_out] for k in range(n_in)]
        at += n_in * n_out
        b = p[at:at + n_out]
        at += n_out
        layers.append((w, b))
        n_in = n_out
    assert at == len(p), "the file's size does not match its shape"
    return known, emb, layers, seed, steps


def chances(net, before):
    known, emb, layers, _, _ = net
    x = [v for b in before[-known:] for v in emb[b]]
    for n, (w, b) in enumerate(layers):
        y = list(b)
        for xk, wk in zip(x, w):
            if xk != 0.0:
                for j, wkj in enumerate(wk):
                    y[j] += xk * wkj
        x = [math.tanh(v) for v in y] if n < 2 else y
    m = max(x)
    e = [math.exp(v - m) for v in x]
    t = sum(e)
    return [v / t for v in e]


def main():
    args = sys.argv[1:]
    if len(args) == 2:
        net = load(args[0])
        msg = open(args[1], "rb").read().rstrip(b"\r\n")
        t = b"\n" * net[0] + msg
        bits = sum(-math.log2(chances(net, t[:i])[t[i]])
                   for i in range(net[0], len(t)))
        print(f"referee: {args[1].split('/')[-1]}, {len(msg)} bytes, "
              f"{bits:.3f} bits by the network's chances ({bits / len(msg):.3f} a byte)")
    else:
        sys.exit(__doc__)


main()
