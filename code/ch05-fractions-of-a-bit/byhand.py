#!/usr/bin/env python3
"""Chapter 5, "Fractions of a bit": every number the chapter works by hand,
worked again by python3's own arithmetic (fractions, math.log2), one line per
step, in the order the chapter shows them. A second calculator, independent of
taar's Rust: a bug in one cannot both make a number and confirm it.

    python3 code/ch05-fractions-of-a-bit/byhand.py            # the worked steps
    python3 code/ch05-fractions-of-a-bit/byhand.py --answers  # and the answers to
        the Guess first boxes, Your turn and the quiz

Standard library only; Python 3.9 or newer. A line that starts from a
measurement names its results/raw/ file.
"""
import math
import sys
from fractions import Fraction

ANSWERS = "--answers" in sys.argv[1:]


def bits(x):
    return f"{x:.3f}"


def show(section, text):
    print(f"§{section} {text}")


def binary(f, digits):
    """The first `digits` binary digits of a fraction between 0 and 1."""
    out = ""
    for _ in range(digits):
        f *= 2
        out += "1" if f >= 1 else "0"
        f -= int(f)
    return out


# Chapter 4's day of 8 forms (the story's): 7 ARRIVED SAFELY (A) and 1
# FATHER SERIOUS (F), the FATHER SERIOUS last. ARRIVED SAFELY takes the
# bottom 7/8 of the line, FATHER SERIOUS the top 1/8.
DAY = "AAAAAAAF"
SHARE = {"A": Fraction(7, 8), "F": Fraction(1, 8)}
START = {"A": Fraction(0), "F": Fraction(7, 8)}

# Measured (results/raw/ch05-wall.txt): chapter 4's Huffman code, one code a
# row, with 4 bytes known
H4, HUFF4 = 1.562, 1.892
# results/raw/ch03-after-q.txt: after Q, U 648 times and a full stop once
Q_U, Q_ALL = 648, 649
# results/raw/ch05-telegram.txt: the telegram by the novel's counts
TELEGRAM_BITS, TELEGRAM_DIGITS, FIRST11 = 292.595, 294, 51.900
# results/raw/ch04-telegram.txt (chapter 4's run)
TELEGRAM_HUFF = 297
# results/raw/ch05-floats.txt: the last stretch's width in f64
FLOAT_WIDTH = 8.317888004048667e-89
# results/raw/ch05-novel.txt; chapter 4's file and gzip: ch04-encode.txt,
# ch04-compressors.txt
NOVEL = 737914
NOVEL_SURPRISES = 3341902.6
NOVEL_DIGITS, NOVEL_BODY, NOVEL_TABLE, NOVEL_FILE = 3341903, 417738, 482, 418225
HUFF_FILE, HUFF_DIGITS = 421361, 3368730
GZIP = 264633
# results/raw/ch05-afterq.txt
AFTERQ_DIGITS, AFTERQ_FILE, AFTERQ_HUFF_FILE = 12, 19, 351
# results/raw/ch05-hindi.txt, ch04's Huffman on the same file
HINDI, HINDI_FILE, HINDI_DIGITS, HINDI_HUFF = 1106879, 496699, 3969650, 3.619


def s0():
    show("5.0", f"4 bytes known: Huffman {HUFF4} digits a byte − entropy {H4} bits = "
         f"{HUFF4 - H4:.3f} wasted (results/raw/ch05-wall.txt)")
    u = math.log2(Q_ALL / Q_U)
    show("5.0", f"the U after Q: log₂({Q_ALL}/{Q_U}) = {u:.4f} bits; a codeword is at "
         f"least 1 binary digit: {1 / u:.0f} times as much")


def s1():
    lo, hi = 0, 1000
    for w, heavier in ((500, False), (250, True), (375, False)):
        if heavier:
            lo = w
        else:
            hi = w
        show("5.1", f"weigh against {w} g: the packet is {'heavier' if heavier else 'lighter'}; "
             f"it lies between {lo} g and {hi} g, {hi - lo} g wide")
    show("5.1", f"three weighings: 1000 / 2^3 = {1000 / 8:.0f} g; ten: 1000 / 2^10 = "
         f"{1000 / 1024:.3f} g")


def s2():
    lo, width = Fraction(0), Fraction(1)
    for i, f in enumerate(DAY, 1):
        lo += width * START[f]
        width *= SHARE[f]
        show("5.2", f"form {i} ({'ARRIVED SAFELY' if f == 'A' else 'FATHER SERIOUS'}): "
             f"from {float(lo):.6f} to {float(lo + width):.6f}, width {float(width):.6f}")
    show("5.2", f"the width: (7/8)^7 × 1/8 = {width.numerator}/{width.denominator} = "
         f"{float(width):.6f}")
    a = math.log2(8 / 7)
    total = 7 * a + 3
    show("5.2", f"surprises: ARRIVED SAFELY log₂(8/7) = {bits(a)}, FATHER SERIOUS log₂ 8 = 3; "
         f"7 × {bits(a)} + 3 = {bits(total)} bits")
    show("5.2", f"log₂(1 / width) = log₂({width.denominator}/{width.numerator}) = "
         f"{bits(math.log2(1 / width))} bits: the same number")
    show("5.2", f"chapter 2's entropy for shares 7/8 and 1/8: {bits(total / 8)} bits a form; "
         f"× 8 forms = {bits(total)}")
    for n in (4, 5):
        size = Fraction(1, 2 ** n)
        show("5.2", f"{n} binary digits name a stretch 1/2^{n} = {size} = {float(size):.5f} wide")
    x = Fraction(int("01011", 2), 32)
    show("5.2", f"0.01011 in binary = 0/2 + 1/4 + 0/8 + 1/16 + 1/32 = {x} = {float(x):.5f}; "
         f"its stretch runs to {x + Fraction(1, 32)} = {float(x + Fraction(1, 32)):.5f}")
    show("5.2", f"inside? {float(lo):.6f} <= {float(x):.5f} and {float(x + Fraction(1, 32)):.5f} "
         f"<= {float(lo + width):.6f}: {lo <= x and x + Fraction(1, 32) <= lo + width}")
    x4 = Fraction(int("0110", 2), 16)
    show("5.2", f"no 4 digits do: 0.0110 = {float(x4):.4f} to {float(x4 + Fraction(1, 16)):.4f} "
         f"overshoots {float(lo + width):.6f}; 0.0101 = 0.3125 starts below "
         f"{float(lo):.6f}")
    show("5.2", "Huffman: two messages, codewords 0 and 1: 8 forms, 8 binary digits")


def s3():
    x = Fraction(11, 32)
    lo, width = Fraction(0), Fraction(1)
    for i in range(1, 9):
        cut = lo + width * Fraction(7, 8)
        f = "A" if x < cut else "F"
        show("5.3", f"read {i}: the cut is at {float(cut):.6f}; 0.34375 is "
             f"{'below: ARRIVED SAFELY' if f == 'A' else 'above: FATHER SERIOUS'}")
        lo += width * START[f]
        width *= SHARE[f]


def s4():
    show("5.4", f"f64 keeps 53 binary digits: 2^-52 = {2 ** -52:.3e}, the step after 1")
    show("5.4", f"the telegram's first 11 letters: {FIRST11:.3f} bits (results/raw/ch05-telegram.txt)")
    show("5.4", f"the last stretch's width: 2^-{TELEGRAM_BITS} = {2 ** -TELEGRAM_BITS:.3e} "
         f"(the float run printed {FLOAT_WIDTH:.3e}, results/raw/ch05-floats.txt)")


def ruler(counts, message, digits=8, out=None):
    """The integer coder on a ruler of 2^digits marks, step by step."""
    top, half, quarter = 2 ** digits - 1, 2 ** (digits - 1), 2 ** (digits - 2)
    starts = [0]
    for n in counts:
        starts.append(starts[-1] + n)
    total = starts[-1]
    low, high, waiting, wire = 0, top, 0, ""
    steps = []
    for s in message:
        width = high - low + 1
        high = low + width * starts[s + 1] // total - 1
        low = low + width * starts[s] // total
        acts = [f"[{low}, {high}]"]
        while True:
            if high < half:
                wire += "0" + "1" * waiting
                waiting = 0
                act = "write 0"
            elif low >= half:
                wire += "1" + "0" * waiting
                waiting = 0
                low, high = low - half, high - half
                act = "write 1"
            elif low >= quarter and high < half + quarter:
                waiting += 1
                low, high = low - quarter, high - quarter
                act = "wait"
            else:
                break
            low, high = 2 * low, 2 * high + 1
            acts.append(f"{act}, stretch: [{low}, {high}]")
        steps.append((width, acts))
    waiting += 1
    end = "0" if low < quarter else "1"
    wire += end + ("1" if end == "0" else "0") * waiting
    return steps, wire, (low, waiting)


def s5():
    show("5.5", "a ruler of 256 marks, 0 to 255: halves at 128, quarters at 64 and 192")
    msg = [0 if f == "A" else 1 for f in DAY]
    steps, wire, (low, waiting) = ruler([7, 1], msg)
    for i, (width, acts) in enumerate(steps, 1):
        f = "ARRIVED SAFELY" if DAY[i - 1] == "A" else "FATHER SERIOUS"
        show("5.5", f"form {i} ({f}): {width} marks open; " + "; ".join(acts))
    show("5.5", f"the end: low {low} is below 64, so write 0 and the {waiting} waiting as 1s")
    show("5.5", f"the wire: {wire} ({len(wire)} binary digits)")
    show("5.5", f"the first high end: 0 + 256 × 7 / 8 − 1 = {256 * 7 // 8 - 1}; "
         f"the second: 224 × 7 / 8 = {224 * 7 / 8} − 1 = {224 * 7 // 8 - 1}")
    show("5.5", f"the third: 196 × 7 / 8 = {196 * 7 / 8}, rounded down to "
         f"{196 * 7 // 8}, − 1 = {196 * 7 // 8 - 1}")
    show("5.5", f"taar's ruler: 2^32 = {2 ** 32:,} marks; a quarter is 2^30 = {2 ** 30:,}")


def s7():
    show("5.7", f"the novel's surprises add to {NOVEL_SURPRISES:,.1f} bits; coded text "
         f"{NOVEL_DIGITS:,} binary digits: {NOVEL_DIGITS - NOVEL_SURPRISES:.1f} more "
         f"(results/raw/ch05-novel.txt)")
    show("5.7", f"{NOVEL_DIGITS:,} / {NOVEL:,} = {NOVEL_DIGITS / NOVEL:.3f} bits a byte; "
         f"{NOVEL_DIGITS:,} / 8 = {NOVEL_DIGITS / 8:,.3f}, so {NOVEL_BODY:,} bytes")
    show("5.7", f"the file: 5 + {NOVEL_TABLE} + {NOVEL_BODY:,} = "
         f"{5 + NOVEL_TABLE + NOVEL_BODY:,} bytes; × 8 / {NOVEL:,} = "
         f"{NOVEL_FILE * 8 / NOVEL:.3f} bits a byte")
    show("5.7", f"the count table: 2 + 96 × 5 = {2 + 96 * 5} bytes")
    show("5.7", f"chapter 4's Huffman file: {HUFF_FILE:,} bytes, {HUFF_FILE * 8 / NOVEL:.3f} bits a "
         f"byte; {HUFF_FILE - NOVEL_FILE:,} bytes more than taar arith's")
    show("5.7", f"Huffman's coded text: {HUFF_DIGITS:,} − {NOVEL_SURPRISES:,.1f} = "
         f"{HUFF_DIGITS - NOVEL_SURPRISES:,.1f} binary digits above the surprises")
    show("5.7", f"gzip -9: {GZIP:,} bytes, {GZIP * 8 / NOVEL:.3f} bits a byte (results/raw/ch04-compressors.txt)")


def s8():
    u = math.log2(Q_ALL / Q_U)
    dot = math.log2(Q_ALL)
    show("5.8", f"after Q: U {Q_U} of {Q_ALL}: log₂({Q_ALL}/{Q_U}) = {u:.5f} bits each; "
         f"× {Q_U} = {Q_U * u:.3f} bits")
    show("5.8", f"the full stop, 1 of {Q_ALL}: log₂ {Q_ALL} = {bits(dot)} bits")
    show("5.8", f"all {Q_ALL} letters: {Q_U * u:.3f} + {bits(dot)} = {bits(Q_U * u + dot)} bits; "
         f"{bits((Q_U * u + dot) / Q_ALL)} bits a letter")
    show("5.8", f"arithmetic coding: {AFTERQ_DIGITS} binary digits (results/raw/ch05-afterq.txt); "
         f"Huffman: {Q_ALL}, 1 a letter")
    show("5.8", f"the files: taar arith {AFTERQ_FILE} bytes (5 + 2 + 2 × 5 + 2), Huffman "
         f"{AFTERQ_HUFF_FILE} bytes (13 + 256 + {(Q_ALL + 7) // 8})")


def s9():
    show("5.9", f"the telegram: {TELEGRAM_DIGITS} binary digits against {TELEGRAM_BITS} bits: "
         f"{TELEGRAM_DIGITS - TELEGRAM_BITS:.3f} more; Huffman {TELEGRAM_HUFF}, "
         f"{TELEGRAM_HUFF - TELEGRAM_BITS:.3f} more")
    show("5.9", f"a letter a time: {TELEGRAM_DIGITS / 63:.3f} binary digits a letter; "
         f"surprises {TELEGRAM_BITS / 63:.3f} bits a letter")


def answers():
    print("-- answers --")
    show("5.2", "G5.1: 5 binary digits, 01011, for the 8 forms; the surprises add to "
         f"{bits(7 * math.log2(8 / 7) + 3)} bits; Huffman needs 8")
    show("5.4", f"G5.2: no: the telegram reads back right for 11 letters ({FIRST11:.3f} bits), "
         f"then goes wrong (results/raw/ch05-floats.txt)")
    show("5.7", f"G5.3: {NOVEL_DIGITS - NOVEL_SURPRISES:.1f} binary digits more than the "
         f"surprises (Huffman: {HUFF_DIGITS - NOVEL_SURPRISES:,.1f} more)")
    show("5.8", f"G5.4: {AFTERQ_DIGITS} binary digits for {Q_ALL} letters "
         f"({bits(Q_U * math.log2(Q_ALL / Q_U) + math.log2(Q_ALL))} bits of surprise)")
    # Your turn 1: shares 3/4 and 1/4, the day A A A S
    w = Fraction(3, 4) ** 3 * Fraction(1, 4)
    a = math.log2(4 / 3)
    show("5.11", f"5.Y1: width (3/4)^3 × 1/4 = {w} = {float(w):.3f}; surprises 3 × "
         f"{bits(a)} + 2 = {bits(3 * a + 2)} bits; Huffman 4 binary digits")
    # Your turn 2: FATHER SERIOUS first, on the 256-mark ruler
    steps, wire, _ = ruler([7, 1], [1])
    show("5.11", "5.Y2: FATHER SERIOUS first: " + "; ".join(steps[0][1]))
    settled = wire[:3]
    show("5.11", f"5.Y2: {settled}: three digits settled, log₂ 8 = 3 bits")
    show("5.11", f"5.Y3: the Hindi novel: {HINDI_FILE:,} bytes, {HINDI_FILE * 8 / HINDI:.3f} "
         f"bits a byte with the table, {HINDI_DIGITS / HINDI:.3f} without; Huffman "
         f"{HINDI_HUFF} without (results/raw/ch05-hindi.txt, ch04-hindi.txt)")
    # quiz
    w = Fraction(1, 2) * Fraction(1, 2) * Fraction(1, 4)
    show("quiz", f"ch05-1: 1/2 × 1/2 × 1/4 = {w}: log₂ {w.denominator} = "
         f"{bits(math.log2(w.denominator))} bits")
    show("quiz", f"ch05-2: 7 × log₂(8/7) + 3 = {bits(7 * math.log2(8 / 7) + 3)} bits")
    show("quiz", "ch05-5: both ends below 128 on a 256-mark ruler: write 0")


def main():
    s0()
    s1()
    s2()
    s3()
    s4()
    s5()
    s7()
    s8()
    s9()
    if ANSWERS:
        answers()


if __name__ == "__main__":
    main()
