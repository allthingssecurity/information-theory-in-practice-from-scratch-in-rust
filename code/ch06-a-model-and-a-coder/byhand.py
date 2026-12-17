#!/usr/bin/env python3
"""Chapter 6, "A model and a coder": every number the chapter works by hand,
worked again by python3's own arithmetic (fractions, math.log2), one line per
step, in the order the chapter shows them. A second calculator, independent of
taar's Rust: a bug in one cannot both make a number and confirm it.

    python3 code/ch06-a-model-and-a-coder/byhand.py            # the worked steps
    python3 code/ch06-a-model-and-a-coder/byhand.py --answers  # and the answers
        to the Guess first boxes, Your turn and the quiz

Standard library only; Python 3.9 or newer. A line that starts from a
measurement names its results/raw/ file.
"""
import math
import sys
from fractions import Fraction

ANSWERS = "--answers" in sys.argv[1:]

# Measurements (results/raw/), copied here so each line can name its file.
NOVEL = 737914                 # code/data/english.txt
HINDI, HINDI_CHARS = 1106879, 433989
ARITH_FILE = 418225            # ch06-wall.txt (chapter 5's file)
CTX_FILE, CTX_CODED = 182432, 182418   # ch06-novel.txt
CTX_DIGITS, CTX_BITS = 1459339, 1459337.6
TENTH_FIRST, TENTH_LAST = 2.507, 1.822
GZIP, BZIP2, XZ = 264633, 186250, 215932          # ch06-compressors.txt
HI_GZIP, HI_BZIP2, HI_XZ = 224079, 146076, 168448
HI_BEST = 1.100                # ch06-hindi.txt, 9 bytes known
REF_NOVEL = 1465048.3          # ch06-referee.txt, the chances without marks
TELEGRAM_DIGITS, TELEGRAM_BITS = 210, 208.069      # ch06-telegram.txt
TELEGRAM_ALONE = 373           # ch06-telegram-alone.txt
CH05_TELEGRAM, CH04_TELEGRAM, CH01_TELEGRAM = 294, 297, 292.595
FIXED3_ROWS, FIXED3_ENTRIES, FIXED3_DATA = 9093, 33587, 181852   # ch06-fixed.txt
FIXED4_ROWS, FIXED4_ENTRIES, FIXED4_DATA = 33587, 83803, 144062
ADAPT3_FILE = 200309
ORDERS = [4.534, 3.508, 2.716, 2.172, 1.978, 1.977, 2.055, 2.159, 2.261]   # ch06-orders.txt
ITSELF = [4.529, 3.489, 2.644, 1.972, 1.562, 1.277, 1.031, 0.802, 0.602]
ORDER2, ORDER6 = 238, 219      # ch06-yourturn.txt
# The 1 of 15 after "TOP " (telegram row 36), up the ladder, a and A as one,
# after the novel and the telegram's first 35 letters. Each rung: (count,
# total, kinds). The 64 and the 5 are rows 37 and 36 of ch06-telegram.txt;
# taar ctx --order 1, 2, 3 prints the 123085, 228 and 12; the kinds are
# counted with referee.py's rule.
ONE_LADDER = [("nothing known", 83, 737949, 71), ("a space", 64, 123085, 45),
              ('"P "', 0, 228, 22), ('"OP "', 0, 12, 8), ('"TOP "', 0, 5, 5)]


def bits(x):
    return f"{x:.3f}"


def show(section, text):
    print(f"§{section} {text}")


def bpb(nbytes, n=NOVEL):
    return nbytes * 8 / n


def s0():
    show("6.0", f"chapter 5's file: {ARITH_FILE} × 8 / {NOVEL} = {bits(bpb(ARITH_FILE))} bits a byte "
         "(results/raw/ch06-wall.txt); gzip -9: "
         f"{GZIP} × 8 / {NOVEL} = {bits(bpb(GZIP))}")
    show("6.1", "chapter 5's count table at order 0: 2 + 96 × 5 = "
         f"{2 + 96 * 5} bytes; at 3 bytes known, {FIXED3_ROWS:,} rows")


def eight(day, symbols=2):
    """The day's forms learned as they come: nothing known (order 0), the
    escape shared out over the `symbols` messages alike."""
    counts = [0] * symbols
    steps = []
    for f in day:
        n = sum(counts)
        u = sum(1 for c in counts if c)
        if n == 0:
            p = Fraction(1, symbols)
        else:
            p = (counts[f] + u * Fraction(1, symbols)) / (n + u)
        steps.append((f, n, u, counts[f], p))
        counts[f] += 1
    return steps


DAY = [0] * 7 + [1]          # 7 ARRIVED SAFELY (A), then FATHER SERIOUS (F)
NAMES = "AF"


def s2():
    total = 0.0
    for i, (f, n, u, c, p) in enumerate(eight(DAY), 1):
        b = math.log2(1 / p)
        total += b
        if n == 0:
            how = "nothing seen yet: both messages alike"
        else:
            how = f"({c} + {u} × 1/2) / ({n} + {u})"
        show("6.2", f"form {i} {NAMES[f]}: {how} = {p} = {float(p):.3f}, {bits(b)} bits")
    show("6.2", f"the eight forms learned as they come: {bits(total)} bits")
    fixed = 7 * math.log2(8 / 7) + 3
    show("6.2", f"with the counts 7 and 1 known in advance (chapter 5): {bits(fixed)} bits; "
         f"learning cost {bits(total - fixed)} bits more, and no counts were sent")
    show("6.2", "FATHER SERIOUS after seven ARRIVED SAFELY: the escape 1/(7 + 1) = 1/8, "
         "half of it for each message: 1/16, log₂ 16 = 4 bits")


def s3():
    p0 = {"H": Fraction(4, 16), "E": Fraction(4, 16), "U": Fraction(4, 16),
          "T": Fraction(2, 16), "O": Fraction(2, 16)}
    n, u = 4, 1
    keep = Fraction(n, n + u)
    esc = Fraction(u, n + u)
    show("6.3", f"Q's row: {n} letters seen, {u} kind: keeps {keep} for U, escape {esc}")
    p = {x: esc * v for x, v in p0.items()}
    p["U"] += Fraction(4, n + u)
    show("6.3", f"U: 4/5 + 1/5 × 4/16 = {Fraction(4, 5)} + {esc * p0['U']} = {p['U']} = "
         f"{float(p['U']):.3f}, {bits(math.log2(1 / p['U']))} bits (chapter 3: 4/4, 0 bits)")
    show("6.3", f"E: 0/5 + 1/5 × 4/16 = {p['E']} = {float(p['E']):.3f}, "
         f"{bits(math.log2(1 / p['E']))} bits (chapter 3: never seen, no finite number)")
    show("6.3", f"H {p['H']}, T {p['T']}, O {p['O']}; all five add to {sum(p.values())}")


def s4():
    show("6.4", f"the line: 2^16 = {2 ** 16:,} marks at most: 1 for each of 256 bytes, "
         f"{2 ** 16 - 256:,} shared out by the chances")
    show("6.4", f"the most a byte can cost: 1 mark of {2 ** 16:,}, log₂ {2 ** 16:,} = "
         f"{bits(math.log2(2 ** 16))} bits")
    show("6.4", f"the file: 14 + {CTX_CODED} = {14 + CTX_CODED} bytes; × 8 / {NOVEL} = "
         f"{bits(bpb(CTX_FILE))} bits a byte (results/raw/ch06-novel.txt)")
    show("6.4", f"the coded text: {CTX_DIGITS} binary digits, the surprises {CTX_BITS} bits: "
         f"{CTX_DIGITS - CTX_BITS:.1f} more")
    show("6.4", f"against gzip {bits(bpb(GZIP))}, xz {bits(bpb(XZ))}, bzip2 {bits(bpb(BZIP2))} "
         "(results/raw/ch06-compressors.txt)")
    show("6.4", f"smaller than gzip's file by 1 − {bits(bpb(CTX_FILE))} / {bits(bpb(GZIP))} = "
         f"{100 * (1 - CTX_FILE / GZIP):.1f}%, than chapter 5's by "
         f"{100 * (1 - CTX_FILE / ARITH_FILE):.1f}%")
    show("6.4", f"the tenths: first {TENTH_FIRST}, last {TENTH_LAST} bits a byte; "
         f"the first costs {TENTH_FIRST - TENTH_LAST:.3f} more")
    show("6.4", f"the referee without marks: {REF_NOVEL} / {NOVEL} = {bits(REF_NOVEL / NOVEL)} "
         f"bits a byte; with marks {bits(CTX_BITS / NOVEL)} (results/raw/ch06-referee.txt)")


def s5():
    for k in (3, 4, 5, 8):
        show("6.5", f"{k} bytes known: learned as it goes {ORDERS[k]}, counted on itself "
             f"{ITSELF[k]}: {ORDERS[k] - ITSELF[k]:.3f} apart (results/raw/ch06-orders.txt)")
    show("6.5", f"8 bytes known: {NOVEL} bytes / 338856 contexts = {NOVEL / 338856:.1f} times each on "
         "average (results/raw/ch06-orders.txt)")
    show("6.5", f"Hindi, 9 bytes known: {HI_BEST:.3f} bits a byte × {HINDI} / {HINDI_CHARS} = "
         f"{bits(HI_BEST * HINDI / HINDI_CHARS)} bits a character")
    show("6.5", f"Hindi referees: gzip {bits(bpb(HI_GZIP, HINDI))}, xz {bits(bpb(HI_XZ, HINDI))}, "
         f"bzip2 {bits(bpb(HI_BZIP2, HINDI))} bits a byte (results/raw/ch06-compressors.txt)")


def s6():
    show("6.6", f"the telegram: {TELEGRAM_DIGITS} binary digits ({TELEGRAM_BITS} bits); chapter 5 "
         f"{CH05_TELEGRAM}, chapter 4 {CH04_TELEGRAM}, chapter 1's surprises {CH01_TELEGRAM}")
    show("6.6", f"{CH05_TELEGRAM} − {TELEGRAM_DIGITS} = {CH05_TELEGRAM - TELEGRAM_DIGITS} digits fewer "
         f"than chapter 5; {TELEGRAM_DIGITS / 63:.3f} a letter")
    show("6.6", f"alone, the counts empty: {TELEGRAM_ALONE} binary digits, against 63 × 8 = {63 * 8}")
    p = 1.0 / 256
    for name, c, n, u in ONE_LADDER[:2]:
        p = (c + u * p) / (n + u)
    marks = p * (2 ** 16 - 256)
    show("6.6", f"the 1 after \"TOP \": after a space it came 64 times in 123,085: {marks:.3f} marks, "
         f"about 34; log₂(65,536 / 34) = {bits(math.log2(65536 / 34))} bits, about 11 "
         "(results/raw/ch06-telegram.txt row 37)")
    share = Fraction(1)
    for name, c, n, u in ONE_LADDER[2:]:
        share *= Fraction(u, n + u)
        p = (c + u * p) / (n + u)
    show("6.6", "the rows after \"P \", \"OP \" and \"TOP \" never saw a 1: their escapes "
         f"22/250 × 8/20 × 5/10 = 0.088 × 0.4 × 0.5 = {float(share):.4f}")
    show("6.6", f"34 × {float(share):.4f} = {34 * float(share):.1f} of a mark "
         f"({marks:.3f} × {float(share):.4f} = {p * (2 ** 16 - 256):.3f}): below the floor of 1 mark, "
         f"so 1 mark of 65,536, {bits(math.log2(2 ** 16))} bits (row 36: 16.000 bits)")


def s7():
    t3 = FIXED3_ROWS * (3 + 2) + FIXED3_ENTRIES * 5
    show("6.7", f"Rohan's number: 1.972 × {NOVEL} / 8 = {1.972 * NOVEL / 8:,.0f} bytes")
    show("6.7", f"the order-3 table: {FIXED3_ROWS} rows × (3 + 2) + {FIXED3_ENTRIES} entries × 5 = "
         f"{FIXED3_ROWS * 5} + {FIXED3_ENTRIES * 5} = {t3} bytes")
    show("6.7", f"together: {FIXED3_DATA} + {t3} = {FIXED3_DATA + t3} bytes, "
         f"{bits(bpb(FIXED3_DATA + t3))} bits a byte (results/raw/ch06-fixed.txt)")
    show("6.7", f"learned as it goes at order 3: {ADAPT3_FILE} bytes, {bits(bpb(ADAPT3_FILE))} "
         f"bits a byte")
    low = FIXED3_DATA + FIXED3_ENTRIES
    show("6.7", f"even at one byte an entry, nothing for the rows: {FIXED3_DATA} + {FIXED3_ENTRIES} = "
         f"{low} bytes, {bits(bpb(low))} bits a byte")
    t4 = FIXED4_ROWS * (4 + 2) + FIXED4_ENTRIES * 5
    show("6.7", f"the order-4 table: {FIXED4_ROWS} × 6 + {FIXED4_ENTRIES} × 5 = {t4} bytes; "
         f"with the text {FIXED4_DATA + t4} bytes, more than the novel's {NOVEL}")
    show("6.7", f"what learning cost at order 4: {ORDERS[4]} − {ITSELF[4]} = "
         f"{ORDERS[4] - ITSELF[4]:.3f} bits a byte, about {CTX_FILE:,} − {FIXED4_DATA:,} = "
         f"{CTX_FILE - FIXED4_DATA:,} bytes; the table {t4:,} bytes")


def answers():
    print("-- answers --")
    show("6.4", f"G6.1: {bits(bpb(CTX_FILE))} bits a byte: below gzip {bits(bpb(GZIP))}, "
         f"xz {bits(bpb(XZ))} and bzip2 {bits(bpb(BZIP2))}")
    show("6.5", f"G6.2: 8 bytes known: {ORDERS[8]} bits a byte, more than 4 bytes known "
         f"({ORDERS[4]})")
    show("6.6", "G6.3: the D of TODAY after \" TO\": 16.000 bits, finite: the floor of 1 mark "
         "in 65,536, so at most 16 bits (results/raw/ch06-telegram.txt)")
    t3 = FIXED3_ROWS * 5 + FIXED3_ENTRIES * 5
    show("6.7", f"G6.4: {FIXED3_DATA + t3} bytes with the table, about twice the "
         f"{ADAPT3_FILE} learned as it goes")
    # Your turn 1: FATHER SERIOUS first, then seven ARRIVED SAFELY
    day = [1] + [0] * 7
    total = 0.0
    parts = []
    for f, n, u, c, p in eight(day):
        total += math.log2(1 / p)
        parts.append(str(p))
    show("6.9", f"6.Y1: F first: {', '.join(parts)}; {bits(total)} bits "
         f"(seven A first, then F: {bits(sum(math.log2(1 / s[4]) for s in eight(DAY)))})")
    # Your turn 2: the register's T row
    esc = Fraction(2, 10)
    h = Fraction(4, 10) + esc * Fraction(4, 16)
    o = esc * Fraction(2, 16)
    show("6.9", f"6.Y2: after T: escape 2/(8 + 2) = {esc}; H 4/10 + 1/5 × 4/16 = {h} = "
         f"{float(h):.3f}, {bits(math.log2(1 / h))} bits; O 1/5 × 2/16 = {o}, "
         f"{bits(math.log2(1 / o))} bits")
    show("6.9", f"6.Y3: the telegram with 2 bytes known {ORDER2} binary digits, with 6 "
         f"{ORDER6}, with 4 {TELEGRAM_DIGITS} (results/raw/ch06-yourturn.txt)")
    # quiz
    show("quiz", f"ch06-1: after 7 ARRIVED SAFELY: FATHER SERIOUS 1/8 × 1/2 = 1/16, "
         f"{bits(math.log2(16))} bits")
    show("quiz", f"ch06-2: U after Q in the register: 17/20, {bits(math.log2(20 / 17))} bits")
    show("quiz", f"ch06-7: the order-4 table and text: {FIXED4_DATA + FIXED4_ROWS * 6 + FIXED4_ENTRIES * 5} "
         f"bytes, {bits(bpb(FIXED4_DATA + FIXED4_ROWS * 6 + FIXED4_ENTRIES * 5))} bits a byte")


def main():
    s0()
    s2()
    s3()
    s4()
    s5()
    s6()
    s7()
    if ANSWERS:
        answers()


if __name__ == "__main__":
    main()
