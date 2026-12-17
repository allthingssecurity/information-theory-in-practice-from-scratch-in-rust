#!/usr/bin/env python3
"""Chapter 12, "The temperature dial": every number the chapter works by hand,
worked again by python3's own arithmetic, one line per step, in the order the
chapter shows them. A second calculator, independent of taar's Rust: a bug in
one cannot both make a number and confirm it.

    python3 code/ch12-the-temperature-dial/byhand.py            # the worked steps
    python3 code/ch12-the-temperature-dial/byhand.py --answers  # and the answers
        to the Guess first boxes, Your turn and the quiz

Standard library only; Python 3.9 or newer. A line that starts from a
measurement names its results/raw/ file.
"""
import math
import sys

ANSWERS = "--answers" in sys.argv[1:]

# The chai stall (research/ai-links.md §2.5): five drinks and their scores.
CHAI = [("chai", 3.0), ("coffee", 1.5), ("lassi", 1.0), ("nimbu-pani", 0.5), ("kadha", 0.0)]

# Measurements (results/raw/), copied here so each line can name its file.
# ch12-show.txt: twelve bytes after "Elizabeth ", temperature 1
SHOW_N, SHOW_H, SHOW_BITS = 12, 1.769, 1.320
# ch12-dial.txt: 2,000 bytes at each temperature, and the held-out text
HELD_H, HELD_BITS = 1.566, 1.825
DIAL = {0.0: (0.000, 0.891), 0.5: (0.887, 1.100), 1.0: (1.630, 1.633), 1.5: (2.488, 2.808)}
# ch12-cuts.txt: the held-out text, every step, cut
CUT_HELD = 73792
CUT_AWAY = {"top-k 10": 4000, "top-k 2": 18179, "top-p 0.9": 7098}
# ch12-watermark.txt: nudge 2, the samples' bits a byte by the model
WM_BITS, PLAIN_BITS = 1.713, 1.583
WINDOWS_25 = 2838                       # 25-byte windows of the held-out text
FLAGGED_25 = 3
# ch12-detect.txt: one marked sample of 200 bytes after "Elizabeth "
DET_GREEN, DET_N = 150, 209
# ch12-keys.txt: key 9 on the held-out text
K9_GREEN, K9_N = 43558, 73791


def show(section, text):
    print(f"§{section} {text}")


def softmax(scores, t):
    e = [math.exp(s / t) for s in scores]
    total = sum(e)
    return e, total, [x / total for x in e]


def entropy(p):
    return sum(-x * math.log2(x) for x in p if x > 0)


def b3(x):
    return f"{x:.3f}"


def z_score(green, n):
    return (green - n / 2) / math.sqrt(n / 4)


def tail_above(z):
    """The chance a fair count lands more than z spreads above its middle."""
    return 0.5 * math.erfc(z / math.sqrt(2))


scores = [s for _, s in CHAI]

# §12.2: the dial by hand
p1_ = softmax(scores, 1.0)[2]
for t in (1.0, 0.5, 2.0):
    e, total, p = softmax(scores, t)
    show("12.2", f"temperature {t}: scores / {t} = {[round(s / t, 2) for s in scores]}")
    show("12.2", f"  e^ each = {[round(x, 3) for x in e]}, total {total:.3f}")
    show("12.2", f"  shares = {[b3(x) for x in p]} (add to {sum(p):.3f})")
    show("12.2", f"  entropy = {b3(entropy(p))} bits")
for (name, _), q in zip(CHAI, p1_):
    show("12.2", f"  {name}: share {q:.3f}, surprise {math.log2(1 / q):.3f}, product {q * math.log2(1 / q):.3f}")
show("12.2", f"surprises at temperature 1: chai log2(1/{p1_[0]:.3f}) = {math.log2(1 / p1_[0]):.3f}, "
     f"coffee log2(1/{p1_[1]:.3f}) = {math.log2(1 / p1_[1]):.3f} bits")
show("12.2", f"chai's lead over coffee: {math.exp(3) / math.exp(1.5):.1f} times at 1, "
     f"{math.exp(6) / math.exp(3):.1f} times at 0.5")
show("12.2", f"the ceiling: five drinks alike, log2 5 = {b3(math.log2(5))} bits")
show("12.2", "temperature 0: chai every time, 1 of 1, entropy 0 bits")

# §12.3: a draw by marks on a ruler of 1,000
_, _, p1 = softmax(scores, 1.0)
marks = [int(x * 1000) for x in p1]
starts = [sum(marks[:i]) for i in range(len(marks))]
show("12.3", f"chai's share unrounded: {p1[0]:.5f}, x 1000 = {p1[0] * 1000:.2f}")
show("12.3", f"marks out of 1,000: {marks} (total {sum(marks)})")
show("12.3", f"stretches start at {starts}; a drawn 700 falls in coffee's ({starts[1]} to {starts[2] - 1})")
show("12.3", f"twelve draws, {SHOW_H} bits a byte on average: {SHOW_N * SHOW_H:.1f} bits of chance in all "
     "(ch12-show.txt)")
show("12.3", f"as many texts as 2^{SHOW_N * SHOW_H:.1f} = {2 ** (SHOW_N * SHOW_H):,.0f} equally likely ones")

# §12.4: the network's own text against the held-out text
show("12.4", "GPT-2 Large against taar's network: 762,000,000 / 168,704 = "
     f"{762_000_000 / 168_704:,.0f} times (Holtzman et al. 2020, section 4.1; ch09-english.txt)")
show("12.4", f"held-out: the model pays {HELD_BITS}, its chances' entropy averages {HELD_H}: "
     f"{HELD_BITS - HELD_H:.3f} bits a byte apart (ch12-dial.txt)")
for t, (h, b) in DIAL.items():
    show("12.4", f"temperature {t}: entropy {h}, bits a byte by the model {b}, "
         f"{b - HELD_BITS:+.3f} against the held-out {HELD_BITS}")

# §12.5: cutting the tail of the chai stall, temperature 1
for name, keep in (("top-k 2", 2), ("top-p 0.9", None)):
    order = sorted(range(5), key=lambda i: -p1[i])
    if keep is None:
        held, keep = 0.0, 0
        for i in order:
            if held >= 0.9:
                break
            held += p1[i]
            keep += 1
    kept = order[:keep]
    held = sum(p1[i] for i in kept)
    q = [p1[i] / held if i in kept else 0.0 for i in range(5)]
    show("12.5", f"{name}: keep {[CHAI[i][0] for i in kept]}, holding {b3(held)}; "
         f"shared out again {[b3(x) for x in q]}")
    show("12.5", f"  kept surprises {[b3(math.log2(1 / q[i])) for i in kept]}")
    show("12.5", f"  entropy {b3(entropy(p1))} -> {b3(entropy(q))}: "
         f"{b3(entropy(p1) - entropy(q))} bits removed; {b3(1 - held)} of the chance cut")
for name, n in CUT_AWAY.items():
    show("12.5", f"{name}: {n} of {CUT_HELD} held-out bytes cut away, {100 * n / CUT_HELD:.1f}% "
         "(ch12-cuts.txt)")

# §12.6: what the nudge costs
show("12.6", f"the nudge's price: {WM_BITS} - {PLAIN_BITS} = {WM_BITS - PLAIN_BITS:.3f} bits a byte by the "
     "model (ch12-watermark.txt)")

# §12.7: the z-score by hand
from math import comb
ways = [comb(4, k) for k in range(5)]
show("12.7", f"4 tosses, the home captain's wins 0 to 4: {ways} ways of 16")
sq = sum(w * (k - 2) ** 2 for k, w in enumerate(ways))
show("12.7", f"  average squared distance from 2: {sq}/16 = {sq / 16:g}; spread sqrt({sq / 16:g}) = "
     f"{math.sqrt(sq / 16):g} = sqrt(4/4)")
ways16 = [comb(16, k) for k in range(17)]
sq16 = sum(w * (k - 8) ** 2 for k, w in enumerate(ways16)) / 2 ** 16
show("12.7", f"16 tosses: average squared distance from 8 = {sq16:g}; spread {math.sqrt(sq16):g} = sqrt(16/4)")
for g, n in ((8, 16), (16, 16), (60, 100), (150, 200)):
    show("12.7", f"{g} green of {n}: expected {n / 2:g}, spread sqrt({n}/4) = {math.sqrt(n / 4):.3f}, "
         f"z = ({g} - {n / 2:g}) / {math.sqrt(n / 4):.3f} = {z_score(g, n):.2f}")
show("12.7", f"z above 4 by chance alone: {tail_above(4):.2e} (one-sided; the paper's 3 x 10^-5)")
show("12.7", f"z = 2 or more by chance alone: {tail_above(2):.4f}, about 1 text in {1 / tail_above(2):.0f}")
show("12.7", f"the marked sample: {DET_GREEN} - {DET_N / 2} = {DET_GREEN - DET_N / 2}; spread sqrt({DET_N}/4) = "
     f"{math.sqrt(DET_N / 4):.3f}")
show("12.7", f"the plain sample: 100 green of {DET_N}, z = {z_score(100, DET_N):.2f} (ch12-detect.txt)")
show("12.7", f"nudge 4's price: 1.976 - {PLAIN_BITS} = {1.976 - PLAIN_BITS:.3f} bits a byte (ch12-watermark.txt)")
show("12.7", f"the marked sample: {DET_GREEN} green of {DET_N}, z = {z_score(DET_GREEN, DET_N):.2f} "
     "(ch12-detect.txt)")

# §12.8: text with no key
show("12.8", f"{WINDOWS_25} windows of 25 bytes, fair coins: {WINDOWS_25 * tail_above(4):.2f} expected above z = 4; "
     f"seen {FLAGGED_25} (ch12-watermark.txt)")
show("12.8", f"key 9, the whole held-out text: {K9_GREEN} green of {K9_N} ({K9_GREEN / K9_N:.3f}), "
     f"z = {z_score(K9_GREEN, K9_N):.2f} (ch12-keys.txt)")

if ANSWERS:
    print("-- answers --")
    _, _, p2 = softmax(scores, 2.0)
    show("G12.1", f"temperature 2: entropy {b3(entropy(p2))} bits, against the ceiling {b3(math.log2(5))}")
    show("G12.2", f"greedy: entropy {DIAL[0.0][0]}, a 17-byte loop from byte 8 (ch12-dial.txt)")
    show("G12.3", "nudge 2: 21 of 50 found at 50 bytes, 48 of 50 at 200 (ch12-watermark.txt)")
    show("G12.4", "key 9: 64 of 184 held-out windows of 400 bytes pass z = 4 (ch12-keys.txt)")
    show("12.Y2", "each pair once: 111 green of 181, z = %.2f (ch12-yourturn.txt)" % z_score(111, 181))
    # Your turn 1: the chai stall at temperature 4
    _, _, p4 = softmax(scores, 4.0)
    show("12.Y1", f"temperature 4: shares {[b3(x) for x in p4]}, entropy {b3(entropy(p4))} bits "
         f"({b3(math.log2(5) - entropy(p4))} below the ceiling)")
    show("12.Y3", "seed 1: 1.751 bits a byte of entropy in 400 draws, against 1.630 over 2,000 with the default "
         "seed (ch12-yourturn.txt, ch12-dial.txt)")
    # Your turn 2: a 400-byte sample with 290 green of 409
    show("12.Y2", f"290 green of 409: z = ({290} - {409 / 2}) / {math.sqrt(409 / 4):.3f} = {z_score(290, 409):.2f}")
    # quiz
    _, _, ph = softmax(scores, 0.5)
    show("ch12-1", f"temperature 0.5: p(chai) = {b3(ph[0])}")
    show("ch12-3", f"40 green of 64: z = {z_score(40, 64):.2f}")
    show("ch12-4", f"16 green of 16: z = {z_score(16, 16):.2f}")
