#!/usr/bin/env python3
"""Chapter 13, "KL everywhere": every number the chapter works by hand, worked
again by python3's own arithmetic, one line per step, in the order the chapter
shows them. A second calculator, independent of taar's Rust: a bug in one
cannot both make a number and confirm it.

    python3 code/ch13-kl-everywhere/byhand.py            # the worked steps
    python3 code/ch13-kl-everywhere/byhand.py --answers  # and the answers
        to the Guess first boxes, Your turn and the quiz

Standard library only; Python 3.9 or newer. A line that starts from a
measurement names its results/raw/ file.
"""
import math
import os
import sys

ANSWERS = "--answers" in sys.argv[1:]

# Measurements (results/raw/), copied here so each line can name its file.
TEACHER_BITS = 1.825                     # ch13-kl-hard.txt, the teacher on the held-out text
HARD = (2.044, 0.542)                    # ch13-hard.txt: held-out bits a byte, KL(teacher || student)
SOFT = (2.056, 0.514)                    # ch13-soft.txt
KL_SOFT_BACK = 0.7547                    # ch13-kl-soft.txt: KL(student || teacher)
HARD_TENTH = ("2.687", "3.030")              # ch13-tenth.txt: held-out at step 6,000 and at 60,000
SOFT_TENTH = 2.264                       # ch13-tenth.txt
TUNE0 = (0.2310, 4.7288, 9.507)          # ch13-tune-0.txt: reward a byte, KL bits a byte, held-out bits a byte
TUNE25 = (0.0597, 0.1231, "1.900")         # ch13-tune-0.25.txt
REWARD0 = 0.0093                         # ch13-tune-0.txt, step 0: the original's reward a byte
# llama.cpp v1.2.0, tools/perplexity/README.md (research/notes-ch13.md): mean KL, nats a token
LLAMA = {"the 7.96 GiB copy": 0.001355, "the 4.58 GiB copy": 0.031273}


def show(section, text):
    print(f"§{section} {text}")


def kl(p, q):
    """KL(p || q) in bits; a choice p gives no share adds nothing."""
    total = 0.0
    for a, b in zip(p, q):
        if a > 0:
            if b == 0:
                return math.inf
            total += a * math.log2(a / b)
    return total


def cross(p, q):
    return sum(a * math.log2(1 / b) for a, b in zip(p, q) if a > 0)


def entropy(p):
    return sum(a * math.log2(1 / a) for a in p if a > 0)


def at_temperature(p, t):
    """The same chances with every score divided by t: each share to the
    power 1/t, shared out again."""
    w = [a ** (1 / t) for a in p]
    return [x / sum(w) for x in w]


def best(rho, r, beta):
    """The leash's best chances: the original's times 2^(reward / beta)."""
    w = [a * 2 ** (x / beta) for a, x in zip(rho, r)]
    return [x / sum(w) for x in w]


def f3(x):
    return f"{x:.3f}"


def row(p):
    return "(" + ", ".join(f3(x) for x in p) + ")"


# §13 opening: the multiplications a byte (the layers' weights; biases are added)
show("13", f"multiplications a byte: 128 × 256 + 256 × 256 + 256 × 256 = {128 * 256 + 2 * 256 * 256:,} "
     f"(the 8 bytes' 128 numbers into 256, then 256 into 256, then 256 into 256 scores)")

# §13.1: the senior clerk's register: four bytes after "th"
P = [0.5, 0.25, 0.125, 0.125]            # the teacher: e, a, i, o
Q = [0.25, 0.25, 0.25, 0.25]             # a new student: no idea yet
show("13.1", f"teacher p = {row(P)} for e, a, i, o; student q = {row(Q)}")
show("13.1", f"the byte that came, e: the student pays log2(1/{Q[0]}) = {f3(math.log2(1 / Q[0]))} bits")
show("13.1", f"the teacher's whole row: cross-entropy = {' + '.join(f'{a} × {f3(math.log2(1 / b))}' for a, b in zip(P, Q))} "
     f"= {f3(cross(P, Q))} bits")
show("13.1", f"the teacher's own entropy = {f3(entropy(P))} bits; KL(p || q) = {f3(cross(P, Q))} - {f3(entropy(P))} "
     f"= {f3(kl(P, Q))} bits")
Q2 = [0.4, 0.3, 0.2, 0.1]
show("13.1", f"a better student q = {row(Q2)}: cross-entropy {f3(cross(P, Q2))}, KL {f3(kl(P, Q2))} bits; "
     f"a perfect one, q = p: KL {f3(kl(P, P))}")

# §13.3: the two students, measured
show("13.3", f"held-out: teacher {TEACHER_BITS}, hard student {HARD[0]}, soft student {SOFT[0]} bits a byte "
     "(ch13-hard.txt, ch13-soft.txt)")
show("13.3", f"KL(teacher || student): hard {HARD[1]}, soft {SOFT[1]} bits a byte; "
     f"the soft one is {f3(HARD[1] - SOFT[1])} nearer the teacher and {f3(SOFT[0] - HARD[0])} further from the text")

# §13.4: a tenth of the text; a softer teacher
show("13.4", f"a tenth: hard student {HARD_TENTH[0]} at step 6,000, {HARD_TENTH[1]} at 60,000 "
     f"(rose {f3(float(HARD_TENTH[1]) - float(HARD_TENTH[0]))}); soft student {SOFT_TENTH} (ch13-tenth.txt)")
P2 = at_temperature(P, 2)
show("13.4", f"temperature 2: each share to the power 1/2: {row([a ** 0.5 for a in P])}, "
     f"total {f3(sum(a ** 0.5 for a in P))}, shared out {row(P2)}")
show("13.4", f"entropy {f3(entropy(P))} bits at temperature 1, {f3(entropy(P2))} at 2; i against e: "
     f"{f3(P[2] / P[0])} at 1, {f3(P2[2] / P2[0])} at 2")

# §13.5: which way round
A, B = [0.9, 0.1], [0.5, 0.5]
show("13.5", f"p = {row(A)}, q = {row(B)}: KL(p || q) = 0.9 × log2(0.9/0.5) + 0.1 × log2(0.1/0.5) "
     f"= {f3(0.9 * math.log2(1.8))} + ({f3(0.1 * math.log2(0.2))}) = {f3(kl(A, B))} bits")
show("13.5", f"KL(q || p) = 0.5 × log2(0.5/0.9) + 0.5 × log2(0.5/0.1) = {f3(0.5 * math.log2(0.5 / 0.9))} + "
     f"{f3(0.5 * math.log2(5))} = {f3(kl(B, A))} bits")
show("13.5", f"measured: KL(teacher || soft student) {SOFT[1]}, KL(soft student || teacher) {KL_SOFT_BACK} bits a byte "
     "(ch13-kl-soft.txt)")

# §13.6: the leash, by hand
RHO = [0.5, 0.25, 0.25]
R = [0, 0, 1]
show("13.6", f"the original rho = {row(RHO)}; the reward pays 1 for the third")
show("13.6", f"no leash: all on the third, (0, 0, 1): reward 1, KL(tuned || original) = 1 × log2(1/0.25) = "
     f"{f3(kl([0, 0, 1], RHO))} bits; KL(original || tuned) = {kl(RHO, [0, 0, 1])}")
for tried in ([0.5, 0.25, 0.25], [0.2, 0.1, 0.7], [0.4, 0.2, 0.4]):
    rew = sum(a * x for a, x in zip(tried, R))
    show("13.6", f"price 1 a bit, tried {row(tried)}: reward {f3(rew)}, KL(tried || original) "
         f"{f3(kl(tried, RHO))} bits, reward - 1 × KL = {f3(rew - kl(tried, RHO))}")
for beta in (1.0, 0.25):
    w = [a * 2 ** (x / beta) for a, x in zip(RHO, R)]
    pi = best(RHO, R, beta)
    rew = sum(a * x for a, x in zip(pi, R))
    show("13.6", f"beta = {beta:g}: weights rho × 2^(reward/beta) = {row(w)}, total {f3(sum(w))}, "
         f"pi = {row(pi)}")
    show("13.6", f"beta = {beta:g}: reward {f3(rew)}, KL(pi || rho) {f3(kl(pi, RHO))} bits, "
         f"reward - beta × KL = {f3(rew - beta * kl(pi, RHO))} = beta × log2({f3(sum(w))}) = "
         f"{f3(beta * math.log2(sum(w)))}; KL(rho || pi) {f3(kl(RHO, pi))} bits")
show("13.6", f"a paper's beta in nats a token, in bits: 0.02 × ln 2 = {0.02 * math.log(2):.4f}; "
     f"0.05 × ln 2 = {0.05 * math.log(2):.4f}")

# §13.7: the leash on the network, measured
show("13.7", f"no leash: reward {REWARD0} -> {TUNE0[0]} a byte, KL {TUNE0[1]} bits a byte, held-out {TUNE0[2]} "
     f"(log2 256 = {math.log2(256):g}) (ch13-tune-0.txt)")
# the most any network could earn on the held-out text: positions where some byte earns
HERE = os.path.dirname(os.path.abspath(__file__))
TEXT = os.path.join(HERE, "..", "data", "english.txt")
if os.path.exists(TEXT):
    with open(TEXT, "rb") as fh:
        t = fh.read()
    held = range(len(t) - 73792, len(t))
    earn = 0
    for i in held:
        j = i
        while j > 0 and chr(t[j - 1]).isascii() and chr(t[j - 1]).isalpha():
            j -= 1
        part = t[j:i]
        if any(len(w) > len(part) and w.startswith(part) for w in (b"radio", b"news")):
            earn += 1
    show("13.7", f"held-out positions where some byte earns 1: {earn} of 73792 = {earn / 73792:.4f} a byte, "
         "the most any network could earn (data/english.txt)")
show("13.7", f"beta = 0.25: reward {TUNE25[0]} ({TUNE25[0] / REWARD0:.1f} times the original's), KL {TUNE25[1]}, "
     f"held-out {TUNE25[2]} (+{f3(float(TUNE25[2]) - TEACHER_BITS)}) (ch13-tune-0.25.txt)")

# §13.8: judging a changed copy, in llama.cpp's unit
show("13.8", f"the tuned copy, beta = 0.25: KL(original || tuned) in nats = bits × ln 2; llama.cpp prints nats a token")
for name, nats in LLAMA.items():
    show("13.8", f"LLaMA 3 8B, {name} against the 14.97 GiB original: {nats} nats a token = "
         f"{nats / math.log(2):.5f} bits a token")

# §13.8, Indu's box: a small nudge to a two-outcome share
p0, d = 0.5, 0.05
q0 = p0 + d
exact = q0 * math.log(q0 / p0) + (1 - q0) * math.log((1 - q0) / (1 - p0))
show("13.8", f"nudge p = {p0} by {d}: d^2 / (2 p (1 - p)) = {d * d:.4f} / {2 * p0 * (1 - p0):g} = "
     f"{d * d / (2 * p0 * (1 - p0)):.5f} nats; exact KL((0.55, 0.45) || (0.5, 0.5)) = 0.55 × ln 1.1 + 0.45 × ln 0.9 = "
     f"{q0 * math.log(q0 / p0):.4f} - {-(1 - q0) * math.log((1 - q0) / (1 - p0)):.4f} = {exact:.5f} nats "
     f"({exact / math.log(2):.4f} bits)")
show("13.8", f"Fisher information 1 / (p (1 - p)): {1 / (0.5 * 0.5):g} at p = 0.5, {1 / (0.01 * 0.99):.1f} at "
     f"p = 0.01, {1 / (0.01 * 0.99) / 4:.1f} times as much")
show("13.8", f"three times in four, counted on 100 forms: sqrt(0.75 × 0.25 / 100) = {math.sqrt(0.75 * 0.25 / 100):.3f}")

# §13.9: the telegram, 56 bytes after the first 8 (ch13-telegram.txt)
for who, bits in (("the capitals network", 4.421), ("its student", 4.112)):
    show("13.9", f"{who}: {bits} bits a byte × 56 bytes = {bits * 56:.1f} bits")

if ANSWERS:
    print("-- answers --")
    show("G13.1", f"hard student {HARD[0]}, soft {SOFT[0]} bits a byte held-out; KL {HARD[1]} and {SOFT[1]} "
         "(ch13-hard.txt, ch13-soft.txt)")
    show("G13.2", f"a tenth, hard: {HARD_TENTH[0]} at step 6,000, {HARD_TENTH[1]} at 60,000; soft {SOFT_TENTH} "
         "(ch13-tenth.txt)")
    show("G13.3", f"KL(soft student || teacher) {KL_SOFT_BACK}, against {SOFT[1]} the other way (ch13-kl-soft.txt)")
    show("G13.4", f"no leash: held-out {TUNE0[2]} bits a byte, above log2 256 = 8 (ch13-tune-0.txt)")
    # Your turn 1: the leash at beta = 0.5
    pi = best(RHO, R, 0.5)
    w = [a * 2 ** (x / 0.5) for a, x in zip(RHO, R)]
    rew = sum(a * x for a, x in zip(pi, R))
    show("13.Y1", f"beta = 0.5: weights {row(w)}, total {f3(sum(w))}, pi = {row(pi)}; reward {f3(rew)}, "
         f"KL(pi || rho) {f3(kl(pi, RHO))} bits; reward - 0.5 × KL = {f3(rew - 0.5 * kl(pi, RHO))} "
         f"= 0.5 × log2({f3(sum(w))})")
    # Your turn 2: forward and reverse KL with a zero
    a, b = [0.5, 0.5, 0.0], [0.25, 0.25, 0.5]
    show("13.Y2", f"p = {row(a)}, q = {row(b)}: KL(p || q) = {f3(kl(a, b))} bits; KL(q || p) = {kl(b, a)}")
    # quiz
    show("ch13-1", f"teacher {row(P)}, student {row(Q)}: KL = {f3(kl(P, Q))} bits")
    q3 = [0.5, 0.5]
    show("ch13-2", f"p = (0.75, 0.25), q = (0.5, 0.5): KL(p || q) = {f3(kl([0.75, 0.25], q3))} bits")
    pi1 = best(RHO, R, 1.0)
    show("ch13-4", f"beta = 1: pi = {row(pi1)}, reward {f3(pi1[2])}")
    show("ch13-6", f"0.031273 nats = {0.031273 / math.log(2):.4f} bits")
