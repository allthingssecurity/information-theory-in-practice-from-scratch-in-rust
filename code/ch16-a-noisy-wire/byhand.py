#!/usr/bin/env python3
"""Chapter 16, "A noisy wire": every number the chapter works by hand, worked
again by python3's own arithmetic, one line per step, in the order the chapter
shows them. A second calculator, independent of taar's Rust: a bug in one
cannot both make a number and confirm it.

    python3 code/ch16-a-noisy-wire/byhand.py            # the worked steps
    python3 code/ch16-a-noisy-wire/byhand.py --answers  # and the answers to
        the Guess first boxes, Your turn, the quiz and the review before Part 5

Standard library only; Python 3.9 or newer. A line that starts from a
measurement names its results/raw/ file.
"""
import math
import sys

ANSWERS = "--answers" in sys.argv[1:]

# Measurements (results/raw/), copied here so each line can name its file.
CODES_01 = {"none": 0.010056, "parity": 0.010044, "hamming": 0.000832,
            "repeat3": 0.000271, "repeat5": 0.000015}    # ch16-codes.txt, p = 0.01
PARITY_SEEN = 10733                                     # ch16-codes.txt, blocks seen
TELEGRAM = {"plain": (504, 64), "plain, Hamming": (882, 7693), "coded": (210, 1247),
            "coded, Hamming": (371, 9003)}             # ch16-telegram.txt: digits, exact of 10,000
SIGNS = {"full": 2.044, "forget": 3.450, "memory": 2.040}   # ch16-signs-*.txt
PARAMS_SMALL, PARAMS_CH9 = 33152, 168704                # chapter 10's small network, chapter 9's


def show(section, text):
    print(f"§{section} {text}")


def h2(p):
    """Chapter 2's average surprise of a choice between two, chances p and 1 − p."""
    return sum(q * math.log2(1 / q) for q in (p, 1 - p) if q > 0)


def f4(x):
    return f"{x:.4f}"


def hamming(d):
    """Shannon 1948, section 17: data in places 3, 5, 6, 7; checks in 1, 2, 4."""
    x3, x5, x6, x7 = d
    x4 = (x5 + x6 + x7) % 2
    x2 = (x3 + x6 + x7) % 2
    x1 = (x3 + x5 + x7) % 2
    return [x1, x2, x3, x4, x5, x6, x7]


def checks(c):
    x = lambda i: c[i - 1]
    a = (x(4) + x(5) + x(6) + x(7)) % 2
    b = (x(2) + x(3) + x(6) + x(7)) % 2
    g = (x(1) + x(3) + x(5) + x(7)) % 2
    return a, b, g


def sg(x, d=2):
    """A signed number with a true minus sign."""
    return f"{x:+.{d}f}".replace("-", "−")


def digits(c):
    return "".join(str(d) for d in c)


# §16.1 and §16.2: the five-unit teleprinter code (ITU-T S.1, Table 1)
show("16.2", "letter-shift 11111, figure-shift 11011: they differ in the third unit only")
show("16.2", "the figure 5 is 00001 and 9 is 00011: one unit flipped turns 15 into 19")
show("16.1", "ASCII 5 is 00110101 and 7 is 00110111: digit 7 of the byte flipped turns 15 into 17")

# §16.3: the wire
show("16.3", "1,000,000 digits at p = 0.01: about 1,000,000 × 0.01 = 10,000 flips")

# §16.4: capacity, by hand
for p in (0.01, 0.1, 0.5):
    a = p * math.log2(1 / p)
    b = (1 - p) * math.log2(1 / (1 - p))
    show("16.4", f"H({p}) = {p} × log₂(1/{p}) + {1 - p:g} × log₂(1/{1 - p:g}) = {f4(a)} + {f4(b)} = "
         f"{f4(h2(p))}; capacity 1 − {f4(h2(p))} = {f4(1 - h2(p))} bits a digit sent")
show("16.4", f"logs by calculator: log₂(1/0.1) = {math.log2(10):.3f}, log₂(1/0.9) = {math.log2(1 / 0.9):.3f}, "
     f"log₂(1/0.01) = {math.log2(100):.3f}, log₂(1/0.99) = {math.log2(1 / 0.99):.4f}")
show("16.4", "the row sent 0: 0.45 / 0.5 = 0.9 arrive as 0, 0.05 / 0.5 = 0.1 arrive as 1")
show("16.4", "the two-way table at p = 0.1, sent 0 or 1 half the time: 0→0 0.45, 0→1 0.05, 1→0 0.05, 1→1 0.45")
show("16.4", f"H(received) = 1 bit; H(received | sent) = H(0.1) = {f4(h2(0.1))}; "
     f"I(sent; received) = 1 − {f4(h2(0.1))} = {f4(1 - h2(0.1))} bits")
show("16.4", f"Shannon's 1,000 digits a second at 1 in 100 flipped: 1000 × {f4(h2(0.01))} = "
     f"{1000 * h2(0.01):.0f} lost, 1000 − 81 = 919 bits a second, not 1000 − 10 = 990")
show("16.4", f"where capacity is one half: H(p) = 0.5 near p = 0.11 (H(0.11) = {f4(h2(0.11))}, {h2(0.11):.3f})")

# §16.5: repetition
p = 0.01
r3 = 3 * p ** 2 * (1 - p) + p ** 3
show("16.5", f"repeat 3, two or three of three flipped: 3 × 0.01^2 × 0.99 + 0.01^3 = {r3:.6f}; "
     f"measured {CODES_01['repeat3']} (ch16-codes.txt)")
r5 = 10 * p ** 3 * (1 - p) ** 2 + 5 * p ** 4 * (1 - p) + p ** 5
show("16.5", f"repeat 5, three or more of five flipped: 10 × 0.01^3 × 0.99^2 + ... = {r5:.7f}; "
     f"measured {CODES_01['repeat5']:.6f} (15 of 1,000,000, ch16-codes.txt)")
show("16.5", "rates: repeat 3 sends 1 digit of data in 3, 0.333; repeat 5, 0.200; capacity at 0.01 is 0.9192")

# §16.6: the check digit
blocks = math.ceil(1_000_000 / 7)
odd = sum(math.comb(8, k) * p ** k * (1 - p) ** (8 - k) for k in range(1, 9, 2))
show("16.6", f"1,000,000 / 7 = {1_000_000 / 7:,.1f}")
show("16.6", f"one flip among 8: 8 × 0.01 × 0.99^7 = {8 * p * (1 - p) ** 7:.4f}; three flips: 56 × 0.01^3 × 0.99^5 = "
     f"{56 * p ** 3 * (1 - p) ** 5:.5f}; pairs among 8 places: 8 × 7 / 2 = 28")
show("16.6", f"1,000,000 data digits in blocks of 7: {blocks:,} blocks of 8 digits sent; rate 7/8 = {7 / 8:.3f}")
show("16.6", f"a block seen hit when an odd number of its 8 digits flip: {odd:.5f} × {blocks:,} = "
     f"{odd * blocks:,.0f}; measured {PARITY_SEEN:,} (ch16-codes.txt)")
show("16.6", f"two flips in 8: 28 × 0.01^2 × 0.99^6 = {28 * p ** 2 * (1 - p) ** 6:.5f} of the blocks, unseen")

# §16.7: Hamming(7,4) by hand
c = hamming([1, 0, 1, 1])
show("16.7", f"data 1011 in places 3, 5, 6, 7; check 4 = 5+6+7 = 0+1+1 → 0; check 2 = 3+6+7 = 1+1+1 → 1; "
     f"check 1 = 3+5+7 = 1+0+1 → 0: sent {digits(c)}")
got = c[:]
got[5] ^= 1
a, b, g = checks(got)
show("16.7", f"place 6 flips: arrived {digits(got)}; groups 4567 {a}, 2367 {b}, 1357 {g}: "
     f"{a}{b}{g} in binary is {4 * a + 2 * b + g}; turn place 6 back")
two = c[:]
two[2] ^= 1
two[4] ^= 1
a, b, g = checks(two)
show("16.7", f"places 3 and 5 flip: groups read {a}{b}{g} = {4 * a + 2 * b + g}, the wrong place: three digits now wrong")
ok7 = (1 - p) ** 7 + 7 * p * (1 - p) ** 6
show("16.7", f"none of 7 flips: 0.99^7 = {(1 - p) ** 7:.6f}; exactly one: 7 × 0.01 × 0.99^6 = {7 * p * (1 - p) ** 6:.6f}")
show("16.7", f"a block of 7 is mended when at most one flips: 0.99^7 + 7 × 0.01 × 0.99^6 = {ok7:.6f}; "
     f"two or more: {1 - ok7:.6f}")
show("16.7", f"then about 3 of the 7 places are wrong: 3/7 × {1 - ok7:.6f} = {3 / 7 * (1 - ok7):.6f} of the digits; "
     f"measured {CODES_01['hamming']} (ch16-codes.txt)")
show("16.7", f"rate 4/7 = {4 / 7:.3f}; every pair of the 16 codewords differs in at least 3 places")

# §16.9: the telegram, by hand
for way, (n, exact) in TELEGRAM.items():
    if "Hamming" in way:
        k = math.ceil(n * 4 / 7 / 4)
        q = ok7 ** k
        show("16.9", f"{way}: {n} digits, {k} blocks of 7, each mended with chance {ok7:.6f}: {ok7:.6f}^{k} = "
             f"{q:.3f}, about {q * 10000:,.0f} of 10,000; measured {exact:,} (ch16-telegram.txt)")
    else:
        q = (1 - p) ** n
        show("16.9", f"{way}: {n} digits, none flipped: 0.99^{n} = {q:.4f}, about {q * 10000:,.0f} of 10,000; "
             f"measured {exact:,} (ch16-telegram.txt)")

show("16.9", f"the coded telegram: 210 / 4 = {210 / 4}, so 53 blocks; 53 × 7 = {53 * 7}")
show("16.9", f"the bulletin coded, then Hamming(7,4): 495 × 8 × 7/4 = {495 * 8 * 7 / 4:,.0f} digits, against the plain "
     f"6,392: {495 * 8 * 7 / 4 / 6392 - 1:.1%} more")

# §16.10: slopes as signs, by hand
g1 = [0.3, -0.1, 0.2, 0.4]
size = sum(abs(v) for v in g1) / 4
sent = [size if v >= 0 else -size for v in g1]
kept = [v - s for v, s in zip(g1, sent)]
show("16.10", f"slopes 0.3, −0.1, 0.2, 0.4: average size (0.3 + 0.1 + 0.2 + 0.4) / 4 = {size}; "
     f"sent +0.25, −0.25, +0.25, +0.25")
show("16.10", "lost, meant − sent: 0.3 − 0.25, −0.1 − (−0.25), 0.2 − 0.25, 0.4 − 0.25")
show("16.10", "kept in the memory, meant less sent: " + ", ".join(sg(v) for v in kept))
g2 = [v + m for v, m in zip(g1, kept)]
size2 = sum(abs(v) for v in g2) / 4
sent2 = [size2 if v >= 0 else -size2 for v in g2]
kept2 = [v - s for v, s in zip(g2, sent2)]
show("16.10", "the same slopes next step, plus the memory: " + ", ".join(sg(v) for v in g2)
     + f"; average size {size2:.3f}; sent " + ", ".join(sg(v, 3) for v in sent2))
show("16.10", "after two steps, sent and kept make what was meant, 0.6, −0.2, 0.4, 0.8: " + "; ".join(
    f"{sg(s1 + s2, 3)} and {sg(k, 3)} make {sg(s1 + s2 + k)}" for s1, s2, k in zip(sent, sent2, kept2)))
show("16.10", f"33,152 / 256 = {33152 / 256}, so 130 blocks")
show("16.10", f"in all: 35,232 × 4 × 60,000 = {35232 * 4 * 60000:,}; 1,060,864 × 4 × 60,000 = {1060864 * 4 * 60000:,}")
for name, n in (("small network", PARAMS_SMALL), ("chapter 9's network", PARAMS_CH9)):
    blocks = math.ceil(n / 256)
    signs = n + 16 * blocks
    show("16.10", f"{name}: {n:,} slopes × 32 = {32 * n:,} digits in full; as signs {n:,} + 16 × {blocks} = "
         f"{signs:,}; {32 * n / signs:.1f} times fewer")
show("16.10", f"1 + 16/256 = {1 + 16 / 256} digits a slope")
show("16.10", f"held-out bits a byte: full {SIGNS['full']:.3f}, signs with memory {SIGNS['memory']:.3f}, without "
     f"{SIGNS['forget']:.3f} (ch16-signs-*.txt): {SIGNS['forget'] - SIGNS['full']:.3f} worse without")
show("16.10", "Bernstein et al. 2018, Table 1: 64Md against 2Md, 32 times fewer")

if ANSWERS:
    print("-- answers --")
    show("G16.1", "329,024 of the 352,031 bytes from the first difference to the end (ch16-novel.txt)")
    show("G16.2", f"no: {CODES_01['parity']} against {CODES_01['none']} with no code; the check digit "
         f"sees {PARITY_SEEN:,} blocks hit and mends none (ch16-codes.txt)")
    show("G16.3", f"worse: {SIGNS['forget']:.3f} bits a byte without the memory, {SIGNS['memory']:.3f} with it, "
         f"{SIGNS['full']:.3f} in full (ch16-signs-*.txt)")
    # Your turn 1: p = 0.2
    show("16.Y1", f"H(0.2) = 0.2 × log₂ 5 + 0.8 × log₂ 1.25 = {0.2 * math.log2(5):.4f} + "
         f"{0.8 * math.log2(1.25):.4f} = {f4(h2(0.2))}; capacity {f4(1 - h2(0.2))}")
    show("16.Y1", "only repeat 5, rate 0.200, is below 0.2781; Hamming (0.571), repeat 3 (0.333) and the check "
         "digit (0.875) are above")
    # Your turn 2: Hamming by hand
    c2 = hamming([0, 1, 1, 0])
    got2 = c2[:]
    got2[2] ^= 1
    a, b, g = checks(got2)
    show("16.Y2", f"data 0110: check 4 = 1+1+0 → 0, check 2 = 0+1+0 → 1, check 1 = 0+1+0 → 1: sent {digits(c2)}")
    show("16.Y2", f"place 3 flips: {digits(got2)}; groups 4567 {a}, 2367 {b}, 1357 {g}: {a}{b}{g} = "
         f"{4 * a + 2 * b + g}")
    # quiz
    show("quiz", f"capacity at p = 0.1: 1 − {f4(h2(0.1))} = {1 - h2(0.1):.3f}")
    show("quiz", "groups read 1, 1, 0: 110 in binary is 4 + 2 + 0 = 6")
    show("quiz", f"repeat 3 at p = 0.01: about 3 × 0.01^2 = 0.0003 ({r3:.6f})")
    show("quiz", f"33,152 slopes as signs, fp16 a block of 256: 33,152 + 16 × 130 = {33152 + 16 * 130:,}")
    # the review before Part 5
    show("P5.R1", f"chances 3/4 and 1/4: 3/4 × {math.log2(4 / 3):.3f} + 1/4 × 2 = {h2(0.25):.3f} bits")
    show("P5.R2", f"a letter with chance 0.9: log₂(1/0.9) = {math.log2(1 / 0.9):.3f} bits; a Huffman codeword is at least 1 digit")
    show("P5.R3", "4 bits a weight + 16 / 32 for the scale = 4 + 0.5 = 4.5 bits a weight")
    show("P5.R4", "4.529 − 3.489 = 1.040 bits a byte")
