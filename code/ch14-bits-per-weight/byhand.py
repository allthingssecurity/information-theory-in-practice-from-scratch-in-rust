#!/usr/bin/env python3
"""Chapter 14, "Bits per weight": every number the chapter works by hand,
worked again by python3's own arithmetic, one line per step, in the order the
chapter shows them. A second calculator, independent of taar's Rust: a bug in
one cannot both make a number and confirm it.

    python3 code/ch14-bits-per-weight/byhand.py            # the worked steps
    python3 code/ch14-bits-per-weight/byhand.py --answers  # and the answers
        to the Guess first boxes, Your turn and the quiz

Standard library only; Python 3.9 or newer. A line that starts from a
measurement names its results/raw/ file; a published number names its source
(research/notes-ch14.md).
"""
import math
import struct
import sys

ANSWERS = "--answers" in sys.argv[1:]

# Chapter 9's network: its parameters, layer by layer (chapter 9, §9.6)
LAYERS = [("the bytes' 16 numbers", 256 * 16), ("layer 1", 128 * 256 + 256),
          ("layer 2", 256 * 256 + 256), ("the scores", 256 * 256 + 256)]
F32_FILE = 674849                        # ch09-english.net, 33 bytes of header
HEAD = 19                                # taarQ, the shape, the grid, the coding
BLOCK = 32

# Measurements (results/raw/), copied here so each line can name its file.
HELD = 73792                             # the held-out bytes
NOVEL = 737914
# ch14-table.txt: the file, bits a byte held-out, the rise taar prints (worked
# from the unrounded bits), KL a byte
BASE = 1.825
TABLE = {"8 bits": (179267, 1.825, 0.001, 0.0007), "4 bits": (94915, 1.963, 0.139, 0.1629),
         "2 bits": (52739, 4.531, 2.706, 2.8523), "1.58 bits": (44304, 5.134, 3.310, 3.5286)}
# ch14-mdl.txt: the coded novel at each setting
CODED = {"f32": 141969, "8 bits": 142043, "4 bits": 157595, "2 bits": 404366, "1.58 bits": 471336}
XZ, BZIP2 = 215932, 186250               # chapter 10, ch10-mdl.txt
# ch14-codes.txt: the 4-bit codes, -8 to +7
COUNTS4 = [6563, 3426, 4827, 6808, 9577, 12568, 15881, 19072, 20228, 18962, 15785, 12226, 8918, 6227, 4183, 3453]
ARITH4 = 79864                           # the codes coded by chapter 5's coder
# ch14-telegram.txt: the telegram's bits by the capitals network
TG_F32, TG_4 = 261.444, 268.149
TG_MORE = {"8 bits": 262.212, "2 bits": 347.850, "1.58 bits": 347.385}
# ch14-small.txt: the small network (64 hidden numbers)
SMALL = {"8 bits": (35243, 183573), "7 bits": (31099, 183891), "6 bits": (26955, 185055), "5 bits": (22811, 189718),
         "4 bits": (18667, 210612)}

# Published (research/notes-ch14.md)
LLAMA_BPW = {"F16": 16.0005, "Q8_0": 8.5008, "Q4_K_M": 4.8944}
LLAMA_GIB = {"F16": 14.96, "Q8_0": 7.95, "Q4_K_M": 4.58}
BITNET = {"LLaMA 3B": (7.89, 10.04), "BitNet b1.58 3B": (2.22, 9.91)}
GPTQ = {"OPT-175B": (8.34, 10.54, 8.37), "OPT-125M": (27.65, 37.28, 31.12)}  # full, RTN 4-bit, GPTQ 4-bit


def show(section, text):
    print(f"§{section} {text}")


def half(x):
    """x rounded to the nearest fp16 (python's own struct 'e' format)."""
    return struct.unpack("<e", struct.pack("<e", x))[0]


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def rnd(x):
    """Rust's round: halves away from 0."""
    return math.floor(x + 0.5) if x >= 0 else -math.floor(-x + 0.5)


def block(w, bits):
    lo, hi = -(1 << (bits - 1)), (1 << (bits - 1)) - 1
    big = max(w, key=abs)
    s = half(f32(big / lo))
    return s, [int(min(hi, max(lo, rnd(f32(x / s))))) for x in w]


def ternary(w, biggest=False):
    g = abs(max(w, key=abs)) if biggest else sum(abs(x) for x in w) / len(w)
    s = half(f32(g))
    return g, s, [int(min(1, max(-1, rnd(f32(x / s))))) for x in w]


def entropy(counts):
    t = sum(counts)
    return sum(c / t * math.log2(t / c) for c in counts if c)


# §14.1: the two balances
show("14.1", f"rice: 1,237 / 50 = {1237 / 50:.2f} steps, said as {round(1237 / 50)}: {round(1237 / 50) * 50:,} grams")
show("14.1", f"saffron: 2.33 / 0.1 = {2.33 / 0.1:.1f} steps, said as {round(2.33 / 0.1)}: {round(2.33 / 0.1) / 10} grams")
show("14.1", f"an f32: 2^32 = {2 ** 32:,} values")
# §14.1: the network's size
n = sum(c for _, c in LAYERS)
show("14.1", " + ".join(f"{c:,}" for _, c in LAYERS) + f" = {n:,} parameters")
show("14.1", f"f32: {n:,} × 4 bytes = {4 * n:,} bytes, + 33 bytes of header = {4 * n + 33:,} (ch09-english.net: "
     f"{F32_FILE:,})")
show("14.1", f"the three layers, used for each guess: {LAYERS[1][1]:,} + {LAYERS[2][1]:,} + {LAYERS[3][1]:,} = "
     f"{LAYERS[1][1] + LAYERS[2][1] + LAYERS[3][1]:,}: 128 × 256 + 256 × 256 + 256 × 256 = "
     f"{128 * 256 + 2 * 256 * 256:,} multiplied by, and 256 × 3 = {256 * 3} added")
show("14.1", f"blocks of {BLOCK}: " + ", ".join(f"{c:,} / 32 = {c / 32:g}" for _, c in LAYERS)
     + f"; {n // BLOCK:,} blocks")

# §14.2: four weights by hand on the 4-bit grid
W4 = [0.12, -0.40, 0.05, 0.31]
show("14.2", f"4 bits: 2^4 = {2 ** 4} codes, from {-(1 << 3)} to {(1 << 3) - 1}")
show("14.2", f"weights {W4}; the biggest by size {max(W4, key=abs)}")
show("14.2", f"scale = {max(W4, key=abs)} / -8 = {max(W4, key=abs) / -8:.2f}")
s, c = block(W4, 4)
for x, q in zip(W4, c):
    show("14.2", f"  {x:+.2f} / {s:.2f} = {x / 0.05:+.1f}, rounded {q:+d}; back {q} × 0.05 = {q * 0.05:+.2f}; "
         f"off by {x - q * 0.05:+.2f}")
show("14.2", f"the scale stored as fp16: {s:.9f} (exactly {s.as_integer_ratio()[0]} / {s.as_integer_ratio()[1]})")
m = round(0.05 / 2 ** -5 * 1024) - 1024
show("14.2", f"  0.05 = 1.6 × 2^-5; 0.6 × 1024 = {0.6 * 1024:.1f}, kept {m}: (1 + {m}/1024) × 2^-5 = "
     f"{(1 + m / 1024) * 2 ** -5:.9f}")
for k in (4, 32):
    show("14.2", f"a block of {k}: {k} × 4 + 16 = {4 * k + 16} bits for {k} weights, "
         f"{(4 * k + 16) / k:g} bits a weight; the scale's share 16 / {k} = {16 / k:g}")
for b in (8, 4, 2):
    show("14.2", f"{b} bits: {b} + 16/32 = {b + 0.5:g} bits a weight")
# the grid turned round: the biggest weight positive
s2, c2 = block([0.40, -0.12], 4)
show("14.2", f"biggest weight +0.40: scale 0.40 / -8 = {s2:+.2f}; codes {c2}; back {[round(q * s2, 2) for q in c2]}")

# §14.3: what each setting costs and keeps
for name, (f, held, rise, kl) in TABLE.items():
    show("14.3", f"{name}: {f:,} bytes × 8 / {n:,} = {8 * f / n:.3f} bits a weight; held-out {held} against {BASE}: "
         f"{rise:+.3f} bits a byte; KL {kl} (ch14-table.txt)")
show("14.3", f"f32: {F32_FILE:,} × 8 / {n:,} = {8 * F32_FILE / n:.3f} bits a weight")
show("14.3", f"4 bits by hand: codes {n:,} × 4 / 8 = {n * 4 // 8:,}; scales {n // 32:,} × 2 = {n // 32 * 2:,}; "
     f"header {HEAD}; total {n * 4 // 8 + n // 32 * 2 + HEAD:,} bytes")
show("14.3", f"f32 against 8 bits: {F32_FILE:,} / {TABLE['8 bits'][0]:,} = {F32_FILE / TABLE['8 bits'][0]:.2f} times "
     "smaller")
show("14.3", f"the same first guess at 4 bits: 82.2% (ch14-save.txt); a different one: {100 - 82.2:.1f}%, one byte in "
     f"{100 / (100 - 82.2):.1f}")
show("14.3", f"f32 against 4 bits: {F32_FILE:,} / {TABLE['4 bits'][0]:,} = {F32_FILE / TABLE['4 bits'][0]:.2f} times "
     "smaller")
r4 = TABLE["4 bits"][2]
show("14.3", f"the rise at 4 bits on the held-out text: {r4} × {HELD:,} = {r4 * HELD:,.0f} bits = "
     f"{r4 * HELD / 8:,.0f} bytes")

# §14.4: the far end's sum
files = {"f32": F32_FILE, **{k: v[0] for k, v in TABLE.items()}}
for name, f in files.items():
    t = f + CODED[name]
    show("14.4", f"{name}: {f:,} + {CODED[name]:,} = {t:,} bytes, {8 * t / NOVEL:.3f} bits a byte")
best = files["4 bits"] + CODED["4 bits"]
show("14.4", f"f32 against 4 bits: {F32_FILE + CODED['f32']:,} / {best:,} = {(F32_FILE + CODED['f32']) / best:.2f}")
show("14.4", f"4 bits against xz -9: {best:,} - {XZ:,} = {best - XZ:,} bytes more; {best / XZ:.2f} times")
show("14.4", f"f32 to 4 bits: the network {F32_FILE - files['4 bits']:,} bytes smaller, the novel "
     f"{CODED['4 bits'] - CODED['f32']:,} bytes dearer")
show("14.4", f"8 bits to 4: the network {files['8 bits'] - files['4 bits']:,} bytes smaller, the novel "
     f"{CODED['4 bits'] - CODED['8 bits']:,} bytes dearer")
show("14.4", f"4 bits to 2: the network {files['4 bits'] - files['2 bits']:,} bytes smaller, the novel "
     f"{CODED['2 bits'] - CODED['4 bits']:,} bytes dearer")

# §14.5: the two-pan balance
weights = (1, 3, 9)
show("14.5", "1, 3 and 9 grams, each on the far pan (+), off (0) or on the packet's pan (-):")
for g in (2, 5, 7, 13):
    for a in (-1, 0, 1):
        for b in (-1, 0, 1):
            for c in (-1, 0, 1):
                if a * 1 + b * 3 + c * 9 == g:
                    show("14.5", f"  {g} = " + " ".join(f"{s:+d}×{w}" for s, w in zip((a, b, c), weights) if s))
show("14.5", f"3 × 3 × 3 = {3 ** 3} patterns; 1 + 3 + 9 = {sum(weights)} grams on one side, 0, and {sum(weights)} on "
     "the other")
show("14.5", f"log2 3 = {math.log2(3):.4f} bits: 2^1 = 2 < 3 < 4 = 2^2")
show("14.5", f"five ternary codes: 3^5 = {3 ** 5} patterns ≤ 2^8 = 256, so 8 / 5 = {8 / 5} bits a code; "
     f"3^5 against 2^{math.log2(243):.3f}")
show("14.5", f"packed: {n:,} / 5 = {math.ceil(n / 5):,} bytes (rounded up); + scales {n // 32 * 2:,} + header "
     f"{HEAD} = {math.ceil(n / 5) + n // 32 * 2 + HEAD:,} bytes; {8 * (math.ceil(n / 5) + n // 32 * 2 + HEAD) / n:.3f} "
     "bits a weight")
digits = [0, 1, 2, 2, 0]
show("14.5", f"codes -1, 0, +1, +1, -1 → 0, 1, 2, 2, 0 → 0 + 1×3 + 2×9 + 2×27 + 0×81 = "
     f"{sum(d * 3 ** i for i, d in enumerate(digits))}")
WT = [0.30, -0.02, 0.10, -0.20]
g, s, c = ternary(WT)
show("14.5", f"BitNet's rule on {WT}: average size ({' + '.join(f'{abs(x):.2f}' for x in WT)}) / 4 = {g:.3f}; "
     f"fp16 {s:.6f}")
show("14.5", "  " + ", ".join(f"{x:+.2f} / {g:.3f} = {x / g:+.2f}" for x in WT) + f" → codes {c}")
g, s, c = ternary(WT, biggest=True)
show("14.5", "Rohan's rule, the biggest by size: " + ", ".join(f"{x:+.2f} / {g:.2f} = {x / g:+.2f}" for x in WT)
     + f" → codes {c}")
for k, (gb, ppl) in BITNET.items():
    show("14.5", f"{k}: {gb} GB, perplexity {ppl}, log2 {math.log2(ppl):.3f} bits a token (BitNet Table 1)")
show("14.5", f"7.89 / 2.22 = {7.89 / 2.22:.2f} times smaller")

# §14.6: common codes cost fewer bits
t4 = sum(COUNTS4)
show("14.6", f"4-bit codes: {t4:,} in all")
for code, cnt in zip(range(-8, 8), COUNTS4):
    if code in (-8, -1, 0, 1, 7):
        show("14.6", f"  code {code:+d}: {cnt:,} / {t4:,} = {cnt / t4:.3f}; surprise log2({t4:,} / {cnt:,}) = "
             f"{math.log2(t4 / cnt):.3f} bits")
h = entropy(COUNTS4)
show("14.6", f"entropy {h:.3f} bits a code; {t4:,} × {h:.3f} / 8 = {t4 * h / 8:,.0f} bytes, against "
     f"{t4 * 4 // 8:,} packed (ch14-codes.txt: chapter 5's coder {ARITH4:,})")
show("14.6", f"saved: {t4 * 4 // 8 - ARITH4:,} bytes; the file {TABLE['4 bits'][0]:,} - {t4 * 4 // 8 - ARITH4:,} = "
     f"{TABLE['4 bits'][0] - (t4 * 4 // 8 - ARITH4):,} bytes, "
     f"{8 * (TABLE['4 bits'][0] - (t4 * 4 // 8 - ARITH4)) / n:.3f} bits a weight")
coded_file = TABLE["4 bits"][0] - (t4 * 4 // 8 - ARITH4)
show("14.6", f"the far end's sum with the coded codes: {coded_file:,} + {CODED['4 bits']:,} = "
     f"{coded_file + CODED['4 bits']:,} bytes")
pkg = coded_file + CODED["4 bits"]
show("14.6", f"against the referees on the novel: {pkg:,} - {XZ:,} = {pkg - XZ:,} bytes above xz -9; "
     f"{pkg:,} - {BZIP2:,} = {pkg - BZIP2:,} above bzip2 -9")
show("14.6", f"code -8: {COUNTS4[0]:,}, of them {n // 32:,} blocks' biggest weights; code +7: {COUNTS4[-1]:,}")

# §14.7: the telegram
show("14.7", f"the telegram: {TG_4} - {TG_F32} = {TG_4 - TG_F32:.3f} bits more at 4 bits; "
     f"{(TG_4 - TG_F32) / 63:.3f} a byte (ch14-telegram.txt)")
for k, v in TG_MORE.items():
    show("14.7", f"{k}: {v} - {TG_F32} = {v - TG_F32:.3f} bits more (ch14-telegram.txt)")

# §14.8: published numbers
for k in LLAMA_BPW:
    w = LLAMA_GIB[k] * 2 ** 30 * 8 / LLAMA_BPW[k]
    show("14.8", f"Llama 3.1 8B, {k}: {LLAMA_GIB[k]} GiB × 2^30 × 8 / {LLAMA_BPW[k]} = {w / 1e9:.2f} billion weights")
for k, nats in (("Q8_0, 7.96 GiB", 0.001355), ("Q4_K_M, 4.58 GiB", 0.031273), ("Q2_K", 0.445132)):
    show("14.8", f"LLaMA 3 8B {k}: KL {nats} nats a token / ln 2 = {nats / math.log(2):.4f} bits a token "
         "(llama.cpp's perplexity README, research/notes-ch13.md)")
show("14.8", f"Q8_0: 32 × 8 + 16 = {32 * 8 + 16} bits for 32 weights, {(32 * 8 + 16) / 32} a weight")
show("14.8", f"Q4_K: 2 + 2 + 12 + 128 = {2 + 2 + 12 + 128} bytes for 256 weights, {(2 + 2 + 12 + 128) * 8 / 256} "
     "a weight")
show("14.8", f"F16: 14.96 GiB × 2^30 = {14.96 * 2 ** 30 / 1e9:.2f} GB")
show("14.8", f"OPT-125M against taar's network: 125,000,000 / {n:,} = {125e6 / n:.0f}")
show("14.8", f"8.03 billion weights × 4.8944 / 8 = {8.03e9 * 4.8944 / 8 / 1e9:.2f} GB")
for k, (full, rtn, gptq) in GPTQ.items():
    show("14.8", f"{k}: RTN 4-bit log2({rtn} / {full}) = {math.log2(rtn / full):.3f} bits a token more; "
         f"GPTQ 4-bit log2({gptq} / {full}) = {math.log2(gptq / full):.3f} (GPTQ Table 3)")

if ANSWERS:
    print("-- answers --")
    show("G14.1", f"4 bits: held-out {TABLE['4 bits'][1]}, {TABLE['4 bits'][2]:+.3f} bits a byte "
         "(ch14-table.txt)")
    show("G14.2", f"the smallest sum: 4 bits, {best:,} bytes (ch14-mdl.txt)")
    show("G14.3", f"Rohan's ternary: 0.740 of the codes 0, against 0.300 by the average size (ch14-biggest.txt, "
         "ch14-table.txt)")
    show("G14.4", f"code -8: {COUNTS4[0]:,}; code +7: {COUNTS4[-1]:,} (ch14-codes.txt)")
    show("14.Y1", "3 bits: 3.501 bits a weight, 73,827 bytes; held-out 2.456, +0.631; KL 0.7037 (ch14-three.txt)")
    for k, (f, c) in SMALL.items():
        show("14.Y2", f"small network, {k}: {f:,} + {c:,} = {f + c:,} bytes; against xz -9 {XZ:,}: "
             f"{f + c - XZ:+,}; against bzip2 -9 {BZIP2:,}: {f + c - BZIP2:+,} (ch14-small.txt)")
    W2 = [0.12, -0.40, 0.05, 0.31]
    s, c = block(W2, 2)
    show("14.Y3", f"2 bits on {W2}: codes -2 to +1; scale -0.40 / -2 = {s:.6f}; "
         + ", ".join(f"{x:+.2f} / 0.2 = {x / 0.2:+.2f}" for x in W2) + f" → codes {c} (0.31 clamped to +1); back "
         f"{[round(q * 0.2, 2) for q in c]}")
    # quiz
    show("ch14-1", f"a block of 32 at 4 bits: (32 × 4 + 16) / 32 = {(32 * 4 + 16) / 32} bits a weight")
    show("ch14-2", f"the block {W4}: scale 0.05; 0.31 → code {block(W4, 4)[1][3]}")
    show("ch14-4", f"log2 3 = {math.log2(3):.3f} bits")
    show("ch14-5", f"a block of 64 at 4 bits: (64 × 4 + 16) / 64 = {(64 * 4 + 16) / 64} bits a weight")
    show("ch14-8", f"8.03 billion × 4.8944 / 8 = {8.03e9 * 4.8944 / 8 / 1e9:.2f} GB")
