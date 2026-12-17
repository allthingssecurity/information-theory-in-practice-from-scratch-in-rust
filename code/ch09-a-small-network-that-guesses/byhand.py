#!/usr/bin/env python3
"""Chapter 9, "A small network that guesses": every number the chapter works
by hand, worked again by python3's own arithmetic (math.exp, math.log2,
math.tanh), one line per step, in the order the chapter shows them. A second
calculator, independent of taar's Rust: a bug in one cannot both make a number
and confirm it.

    python3 code/ch09-a-small-network-that-guesses/byhand.py            # the worked steps
    python3 code/ch09-a-small-network-that-guesses/byhand.py --answers  # and the answers
        to the Guess first boxes, Your turn and the quiz

Standard library only; Python 3.9 or newer. A line that starts from a
measurement names its results/raw/ file.
"""
import math
import sys

ANSWERS = "--answers" in sys.argv[1:]
LN2 = math.log(2)

# The toy network of sections 9.2 and 9.3: two inputs, three outputs (the
# next letter H, E or U), six weights. T is the input (1, 0), Q is (0, 1).
LETTERS = ["H", "E", "U"]
W0 = [[1.0, 0.0, -1.0],    # the weights from input 1 to H, E, U
      [-1.0, -1.0, 2.0]]   # the weights from input 2 to H, E, U
T, Q = (1.0, 0.0), (0.0, 1.0)
# Gopal dadu's register (chapter 3), the rows of T and Q: 12 pairs
REGISTER = [(T, 0)] * 4 + [(T, 1)] * 4 + [(Q, 2)] * 4


def b3(x):
    return f"{x:.3f}"


def scores(x, w):
    return [x[0] * w[0][j] + x[1] * w[1][j] for j in range(3)]


def shares(s):
    e = [math.exp(v) for v in s]
    t = sum(e)
    return e, t, [v / t for v in e]


def slopes(p, came):
    """The slope of the cost (in nats) for each score: its share, less 1 for
    the letter that came."""
    return [p[j] - (1.0 if j == came else 0.0) for j in range(3)]


def register_cost(w):
    """The average cost of the register's 12 pairs, in bits a letter."""
    total = 0.0
    for x, came in REGISTER:
        _, _, p = shares(scores(x, w))
        total += math.log2(1 / p[came])
    return total / len(REGISTER)


def register_step(w, rate):
    """One step on the whole register: the 12 pairs' weight slopes added,
    divided by 12, and each weight moved by rate times its slope, downhill."""
    g = [[0.0] * 3 for _ in range(2)]
    for x, came in REGISTER:
        _, _, p = shares(scores(x, w))
        d = slopes(p, came)
        for i in range(2):
            for j in range(3):
                g[i][j] += x[i] * d[j]
    return [[w[i][j] - rate * g[i][j] / len(REGISTER) for j in range(3)]
            for i in range(2)]


def toy():
    # §9.2 the weighted sums
    for name, x in (("T", T), ("Q", Q)):
        s = scores(x, W0)
        parts = ", ".join(
            f"{LETTERS[j]} = {x[0]:g} × {W0[0][j]:g} + {x[1]:g} × {W0[1][j]:g} = {s[j]:g}"
            for j in range(3))
        print(f"§9.2 the scores after {name} {x}: {parts}")
    # §9.2 scores into shares
    for name, x in (("T", T), ("Q", Q)):
        s = scores(x, W0)
        e, t, p = shares(s)
        print(f"§9.2 after {name}: e to the power of each score: "
              + ", ".join(f"e^{s[j]:g} = {b3(e[j])}" for j in range(3))
              + f"; total {b3(t)}")
        print(f"§9.2 after {name}: shares "
              + ", ".join(f"{LETTERS[j]} {b3(e[j])} / {b3(t)} = {b3(p[j])}"
                          for j in range(3))
              + f"; added: {b3(sum(p))}")
    _, _, p = shares(scores(T, W0))
    print(f"§9.2 H after T costs log₂(1 / {b3(p[0])}) = {b3(math.log2(1 / p[0]))} bits"
          f" = {b3(math.log(1 / p[0]))} nats")
    _, _, pq = shares(scores(Q, W0))
    cH, cE, cU = (math.log2(1 / p[0]), math.log2(1 / p[1]), math.log2(1 / pq[2]))
    print(f"§9.2 E after T costs log₂(1 / {b3(p[1])}) = {b3(cE)} bits; U after Q log₂(1 / {b3(pq[2])}) ="
          f" {b3(cU)}; the register: (4 × {b3(cH)} + 4 × {b3(cE)} + 4 × {b3(cU)}) / 12 ="
          f" {b3((4 * cH + 4 * cE + 4 * cU) / 12)} bits a letter")
    # §9.3 the nudges
    base = math.log(1 / p[0])
    for j in range(3):
        w = [r[:] for r in W0]
        w[0][j] += 0.01
        _, _, q = shares(scores(T, w))
        change = math.log(1 / q[0]) - base
        print(f"§9.3 nudge {LETTERS[j]}'s score after T up by 0.01: the cost of H moves by"
              f" {change:+.5f} nats, a slope of {change / 0.01:+.3f}")
    d = slopes(p, 0)
    print("§9.3 the rule, share minus 1 for what came: "
          + ", ".join(f"{LETTERS[j]} {b3(p[j])}{' − 1' if j == 0 else ''} = {d[j]:+.3f}"
                      for j in range(3)))
    print("§9.3 the weights from input 1 move by input 1 × the slope: "
          + ", ".join(f"1 × {d[j]:+.3f}" for j in range(3))
          + "; from input 2: 0 × each slope = 0")
    w1 = [[W0[0][j] - 1.0 * d[j] for j in range(3)], W0[1][:]]
    print("§9.3 one step, rate 1: the weights from input 1 become "
          + ", ".join(f"{LETTERS[j]} {W0[0][j]:g} − ({d[j]:+.3f}) = {w1[0][j]:+.3f}"
                      for j in range(3)))
    s1 = scores(T, w1)
    e1, t1, p1 = shares(s1)
    print("§9.3 after the step: e^ "
          + ", ".join(f"{s1[j]:+.3f} = {b3(e1[j])}" for j in range(3))
          + f"; total {b3(t1)}; H's share {b3(p1[0])}; H costs"
          f" {b3(math.log2(1 / p1[0]))} bits, was {b3(math.log2(1 / p[0]))}")
    # §9.3 a batch of two: T then H, T then E
    dE = slopes(p, 1)
    avg = [(d[j] + dE[j]) / 2 for j in range(3)]
    print("§9.3 T then E: slopes " + ", ".join(f"{LETTERS[j]} {dE[j]:+.3f}" for j in range(3)))
    print("§9.3 the two slopes averaged: "
          + ", ".join(f"{LETTERS[j]} ({d[j]:+.3f} {dE[j]:+.3f}) / 2 = {avg[j]:+.3f}"
                      for j in range(3)))
    before = (math.log2(1 / p[0]) + math.log2(1 / p[1])) / 2
    w2 = [[W0[0][j] - avg[j] for j in range(3)], W0[1][:]]
    _, _, p2 = shares(scores(T, w2))
    after = (math.log2(1 / p2[0]) + math.log2(1 / p2[1])) / 2
    print(f"§9.3 the two pairs cost {b3(before)} bits a letter on average before the step,"
          f" {b3(after)} after (H's share {b3(p2[0])}, E's {b3(p2[1])})")
    g = (4 * d[0] + 4 * dE[0] + 4 * 0) / 12
    print(f"§9.3 the register's slope for the weight from T to H: (4 × ({d[0]:+.3f}) + 4 × ({dE[0]:+.3f}) + 4 × 0)"
          f" / 12 = {g:.3f}; 1 − {g:.3f} = {1 - g:.3f}")
    # §9.3 the whole register, step by step
    w = [r[:] for r in W0]
    costs = []
    for _ in range(21):
        costs.append(register_cost(w))
        w = register_step(w, 1.0)
    print("§9.3 the register's 12 pairs, rate 1, bits a letter at steps 0 to 5: "
          + ", ".join(b3(c) for c in costs[:6]) + f"; at step 20: {b3(costs[20])}")
    print(f"§9.3 the best possible: 8 pairs at 1 bit (H or E after T, half each),"
          f" 4 at 0 bits (U after Q): 8 / 12 = {b3(8 / 12)} bits a letter")
    w = [r[:] for r in W0]
    big = []
    for _ in range(6):
        big.append(register_cost(w))
        w = register_step(w, 10.0)
    print("§9.3 rate 10, bits a letter at steps 0 to 5: " + ", ".join(b3(c) for c in big))
    # For the curious box: the rule from ln(total) - score
    print(f"§9.3 box: (share − 1) × h = ({b3(p[0])} − 1) × 0.01 = {(p[0] - 1) * 0.01:.5f} nats")


# Measurements (results/raw/), copied here so each line can name its file.
EN_HELD, EN_TRAIN, EN_TRAIN_SAMPLE = 1.825, 1.502, 1.505   # ch09-english.txt
EN_EXAMPLES_A_SECOND = 87627                               # ch09-english.txt
COUNTS5, COUNTS4, HALF5 = 1.799, 1.837, 1.698             # ch09-against.txt
TABLE4, TABLE5 = 596534, 1305959                           # ch09-tables.txt
W16_HELD, W16_TRAIN = 1.961, 1.453                         # ch09-window.txt
HI_HELD, HI_COUNTS7, HI_TRAIN = 0.975, 1.070, 0.838        # ch09-hindi.txt
EN_BYTES_TRAIN, HI_BYTES_TRAIN = 664122, 996191            # data::split_point
TG_NET, TG_COUNTS = 261.444, 209.478     # ch09-telegram.txt; ch08-telegram.txt
FEW_HELD, FEW_TRAIN = 2.593, 1.524                         # ch09-yourturn.txt


def params(known, width=16, hidden=256, out=256):
    emb = 256 * width
    l1 = known * width * hidden + hidden
    l2 = hidden * hidden + hidden
    l3 = hidden * out + out
    return emb, l1, l2, l3


def network():
    for x in (0, 1, 2, 3, -1):
        t = math.tanh(x)
        print(f"§9.4 tanh({x}) = {b3(t)}; its slope 1 − tanh² = {b3(1 - t * t)}")
    t1 = math.tanh(1)
    sH = -0.335   # H's score slope after T when H came (§9.3, to three decimals)
    print(f"§9.4 one hidden number: tanh(1) = {b3(t1)}; the weight 2 to H gets {b3(t1)} × ({sH}) ="
          f" {t1 * sH:.3f}; the hidden number's blame 2 × ({sH}) = {2 * sH:.3f}; through tanh × (1 − {b3(t1)} ×"
          f" {b3(t1)}) = × {b3(1 - t1 * t1)}: {2 * sH * (1 - t1 * t1):.3f}")
    emb, l1, l2, l3 = params(8)
    n = emb + l1 + l2 + l3
    print(f"§9.4 parameters: embeddings 256 × 16 = {emb:,}; first layer 128 × 256 + 256 = {l1:,};"
          f" second 256 × 256 + 256 = {l2:,}; scores 256 × 256 + 256 = {l3:,}; total {n:,}")
    print(f"§9.4 at 4 bytes each: {n:,} × 4 = {4 * n:,} bytes; the saved file adds 33: {4 * n + 33:,}")
    print(f"§9.5 60,000 steps × 256 = {60000 * 256:,} examples, {60000 * 256 / EN_BYTES_TRAIN:.2f} passes"
          f" over {EN_BYTES_TRAIN:,} bytes")
    print(f"§9.5 python3: (0.1 + 0.2) + 0.3 = {(0.1 + 0.2) + 0.3!r}; 0.1 + (0.2 + 0.3) = {0.1 + (0.2 + 0.3)!r}")
    macs = 128 * 256 + 256 * 256 + 256 * 256
    ops = 2 * 3 * macs
    print(f"§9.6 multiply-adds a guess: 128 × 256 + 256 × 256 + 256 × 256 = {macs:,}; with the way back"
          f" (twice as many), 3 × {macs:,} = {3 * macs:,}, each two operations: {ops:,}")
    print(f"§9.6 {ops:,} × {EN_EXAMPLES_A_SECOND:,} examples a second = {ops * EN_EXAMPLES_A_SECOND / 1e9:.0f}"
          f" billion operations a second (ch09-english.txt)")
    print(f"§9.6 loss: {EN_HELD} × 0.6931 = {EN_HELD * 0.6931:.3f} nats a byte; untrained: log₂ 256 = 8 bits"
          f" = 8 × 0.6931 = {8 * 0.6931:.3f} nats")
    print(f"§9.6 the gap: {EN_HELD} − {EN_TRAIN} = {EN_HELD - EN_TRAIN:.3f} bits a byte (ch09-english.txt)")
    print(f"§9.6 against the counts: {EN_HELD} − {COUNTS5} = {EN_HELD - COUNTS5:.3f};"
          f" {COUNTS4} − {EN_HELD} = {COUNTS4 - EN_HELD:.3f} (ch09-against.txt)")
    print(f"§9.7 half each against the counts: {COUNTS5} − {HALF5} = {COUNTS5 - HALF5:.3f} bits a byte")
    print(f"§9.7 sizes: {4 * n:,} / {TABLE5:,} = {4 * n / TABLE5:.3f}; {4 * n:,} / {TABLE4:,} ="
          f" {4 * n / TABLE4:.3f} (ch09-tables.txt)")
    print(f"§9.8 16 bytes known: the gap {W16_HELD} − {W16_TRAIN} = {W16_HELD - W16_TRAIN:.3f};"
          f" parameters {sum(params(16)):,} (ch09-window.txt)")
    d = HI_COUNTS7 - HI_HELD
    print(f"§9.8 Hindi: {b3(HI_COUNTS7)} − {HI_HELD} = {d:.3f} bits a byte, {100 * d / HI_COUNTS7:.0f}% of the"
          f" counts' bits; the gap {HI_HELD} − {HI_TRAIN} = {HI_HELD - HI_TRAIN:.3f};"
          f" 40,000 × 256 / {HI_BYTES_TRAIN:,} = {40000 * 256 / HI_BYTES_TRAIN:.2f} passes (ch09-hindi.txt)")
    print(f"§9.9 a surprise of 10.179 bits is a chance of 2^-10.179 = {2 ** -10.179:.5f}")
    print(f"§9.9 the telegram: {TG_NET} − {TG_COUNTS} = {TG_NET - TG_COUNTS:.3f} bits more than the counts;"
          f" {TG_NET} / 63 = {TG_NET / 63:.3f} a byte; plain bytes 63 × 8 = {63 * 8} bits")


def answers():
    print("-- answers --")
    print("G9.1 after T, H and E 4 times each: shares 1/2 and 1/2 (U 0), 1 bit each; after Q, U share 1,"
          f" 0 bits: (8 × 1 + 4 × 0) / 12 = {b3(8 / 12)} bits a letter")
    print(f"G9.2 above: {EN_HELD} held-out against the counts' {COUNTS5} (ch09-english.txt, ch09-against.txt)")
    print(f"G9.3 more: {W16_HELD} with 16 bytes known (ch09-window.txt)")
    print(f"G9.4 more: {TG_NET} bits against {TG_COUNTS} (ch09-telegram.txt)")
    e, t, p = shares([2.0, 0.0, 0.0])
    d = slopes(p, 1)
    print(f"9.Y1 e^2 = {b3(e[0])}, e^0 = 1, e^0 = 1, total {b3(t)}; shares {b3(p[0])}, {b3(p[1])}, {b3(p[2])};"
          f" the second came: slopes {d[0]:+.3f}, {d[1]:+.3f}, {d[2]:+.3f}")
    print(f"9.Y2 held-out {FEW_HELD}, training text {FEW_TRAIN}: the gap about {FEW_HELD - FEW_TRAIN:.3f}"
          f" from the rounded numbers, 1.068 as taar prints it from the unrounded ones (ch09-yourturn.txt);"
          f" the full run: {EN_HELD} and {EN_HELD - EN_TRAIN:.3f}")
    emb, l1, l2, l3 = params(16)
    print(f"9.Y3 16 bytes known: {emb:,} + (256 × 256 + 256 = {l1:,}) + {l2:,} + {l3:,} = {emb + l1 + l2 + l3:,}")
    print(f"quiz ch09-4: 256 × 16 = {256 * 16:,}; ch09-10: {EN_HELD} × 0.6931 = {EN_HELD * 0.6931:.3f}")


toy()
network()
if ANSWERS:
    answers()
