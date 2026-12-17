#!/usr/bin/env python3
"""Chapter 1, "The price of a word": every number the chapter works by hand,
worked again by python3's own arithmetic (math.log2), one line per step, in
the order the chapter shows them. A second calculator, independent of taar's
Rust: a bug in one cannot both make a number and confirm it.

    python3 code/ch01-the-price-of-a-word/byhand.py            # the worked steps
    python3 code/ch01-the-price-of-a-word/byhand.py --answers  # and the answers to
        the Guess first boxes, Your turn and the quiz

Standard library only; Python 3.9 or newer. A line that starts from a
measurement names its results/raw/ file.
"""
import math
import sys
from fractions import Fraction

ANSWERS = "--answers" in sys.argv[1:]

# The novel's counts, capitals and small letters as one, from
# results/raw/ch01-telegram.txt (taar surprise --from data/english.txt ...)
NOVEL = 737914
SEEN = {" ": 123079, "A": 43825, "B": 9491, "D": 23183, "E": 72582,
        "F": 12617, "G": 10588, "H": 35632, "I": 40097, "L": 23004,
        "M": 15378, "N": 39650, "O": 42025, "P": 8709, "R": 33978,
        "S": 34943, "T": 49335, "U": 15786, "Y": 13241, "1": 83, "5": 23}
# From results/raw/ch01-yourturn.txt (the word QUIZ)
SEEN_QUIZ = {"Q": 649, "U": 15786, "I": 40097, "Z": 970}

TELEGRAM = "MANY HAPPY RETURNS OF THE DAY STOP 15 TODAY STOP BLESSINGS DADU"
GREETING = "MANY HAPPY RETURNS OF THE DAY"


def bits(x):
    return f"{x:.3f}"


def rupees(x):
    return f"₹{x:,.2f}"


def surprise(seen, total):
    return math.log2(total / seen)


def name(c):
    return "space" if c == " " else c


def show(section, text):
    print(f"§{section} {text}")


def opening():
    show("1", f"the invoice: Hindi {rupees(8710)} / English {rupees(1840)}"
         f" = {8710 / 1840:.2f} (almost five times)")


def s1():
    words = TELEGRAM.split()
    show("1.1", f"the telegram: {len(words)} words of text "
         f"(15 is one word: up to five figures make a word, Rule 52)")
    show("1.1", f"with the address, 7 words: {len(words)} + 7 = "
         f"{len(words) + 7} words, within 30: {rupees(25)} (tariff from 16 May 2009)")
    old = 3.50 + (len(words) + 7 - 10) * 0.50
    show("1.1", f"before 2009, ordinary: {rupees(3.50)} for 10 words + "
         f"{len(words) + 7 - 10} × {rupees(0.50)} = {rupees(old)}")
    coded = len(words) + 7 - 6 + 1
    old_coded = 3.50 + (coded - 10) * 0.50
    show("1.1", f"with greeting 5 for the six words: {len(words) + 7} − 6 + 1 = "
         f"{coded} words; before 2009 {rupees(3.50)} + {coded - 10} × "
         f"{rupees(0.50)} = {rupees(old_coded)}, saving {rupees(old - old_coded)}; "
         f"from 2009 {rupees(25)} either way")


SPIKE = [("ARRIVED SAFELY", 12), ("MANY HAPPY RETURNS OF THE DAY", 4),
         ("SEND MONEY", 2), ("FATHER SERIOUS", 1),
         ("RESULT DECLARED FIRST DIVISION", 1)]


def s2():
    total = sum(n for _, n in SPIKE)
    show("1.2", f"the spike: 12 + 4 + 2 + 1 + 1 = {total} forms")
    for m, n in SPIKE:
        show("1.2", f"{m}: {n}/{total} = {Fraction(n, total)} = {n / total:.3f}")
    s = sum(Fraction(n, total) for _, n in SPIKE)
    show("1.2", f"the shares add up: 12/20 + 4/20 + 2/20 + 1/20 + 1/20 = "
         f"20/20 = {s}")
    show("1.2", "all 20 forms the same: 20/20 = 1 (certain); a message never "
         "seen: 0/20 = 0")


def s3():
    for n, q in ((2, 1), (4, 2), (8, 3), (16, 4)):
        steps = []
        k = n
        while k > 1:
            steps.append(str(k))
            k //= 2
        steps.append("1")
        show("1.3", f"{n} equally likely: {' → '.join(steps)}: {q} "
             f"question{'s' if q > 1 else ''} (2^{q} = {2 ** q})")
    show("1.3", f"log₂ 8 = {math.log2(8):.0f}, because 2 × 2 × 2 = 2^3 = 8")
    show("1.3", f"a die: 2^2 = 4 < 6 < 8 = 2^3, so between 2 and 3: "
         f"log₂ 6 = {bits(math.log2(6))}")
    show("1.3", f"26 letters: 2^4 = 16 < 26 < 32 = 2^5, so between 4 and 5: "
         f"log₂ 26 = {bits(math.log2(26))}")


def s4():
    show("1.4", f"FATHER SERIOUS, one in 20: 16 < 20 < 32, log₂ 20 = "
         f"{bits(math.log2(20))} bits")
    show("1.4", f"SEND MONEY, one in 10: log₂ 10 = {bits(math.log2(10))} bits "
         f"(one bit less than one in 20)")
    show("1.4", f"MANY HAPPY RETURNS, one in 5: log₂ 5 = {bits(math.log2(5))} "
         f"bits (one bit less again)")
    show("1.4", f"halving 1 three times: 1 → 1/2 → 1/4 → 1/8, so a chance of "
         f"1/8 is {bits(math.log2(8))} bits")
    show("1.4", f"certain, one in 1: log₂ 1 = {bits(math.log2(1))} bits")
    show("1.4", f"two separate choices: 1/8 × 1/4 = {Fraction(1, 8) * Fraction(1, 4)};"
         f" 3 + 2 = 5 bits; 2^5 = {2 ** 5}; log₂ 32 = {bits(math.log2(32))}")


def s5():
    show("1.5", f"ARRIVED SAFELY, 12 of 20: one in 20/12 = {20 / 12:.3f}; "
         f"1 < {20 / 12:.3f} < 2, so between 0 and 1 bits")


def answers_s5():
    show("1.5", f"G1.1: log₂(20/12) = log₂ {20 / 12:.3f} = "
         f"{bits(surprise(12, 20))} bits, below 1")


def s6():
    show("1.6", "Rohan: a letter is a byte, 8 binary digits; 63 bytes are "
         f"63 × 8 = {63 * 8} binary digits")
    show("1.6", f"E: {SEEN['E']} of {NOVEL} (results/raw/ch01-telegram.txt): "
         f"one in {NOVEL / SEEN['E']:.3f}; 8 < {NOVEL / SEEN['E']:.3f} < 16, "
         "so between 3 and 4 bits")
    show("1.6", f"space: one in {NOVEL / SEEN[' ']:.3f}; between 2 and 3 bits")
    show("1.6", f"5: {SEEN['5']} of {NOVEL}: one in {NOVEL / SEEN['5']:.3f}; "
         "2^14 = 16384 < it < 32768 = 2^15")
    show("1.6", f"1: {SEEN['1']} of {NOVEL}: one in {NOVEL / SEEN['1']:.3f}; "
         "2^13 = 8192 < it < 16384 = 2^14")


def answers_s6():
    show("1.6", f"G1.2: E {bits(surprise(SEEN['E'], NOVEL))} bits, "
         f"5 {bits(surprise(SEEN['5'], NOVEL))} bits; neither is 8")


def s7():
    counts = {}
    for c in TELEGRAM:
        counts[c] = counts.get(c, 0) + 1
    show("1.7", f"the telegram: {len(TELEGRAM)} letters (spaces and figures "
         f"included), {len(counts)} different ones")
    total = 0.0
    rounded = 0.0
    for c, k in sorted(counts.items(), key=lambda kv: (-kv[1], -SEEN[kv[0]])):
        s = surprise(SEEN[c], NOVEL)
        total += k * s
        rounded += round(k * round(s, 3), 3)
        show("1.7", f"{name(c)}: {k} × {bits(s)} = {bits(k * round(s, 3))} bits "
             f"(seen {SEEN[c]} of {NOVEL})")
    show("1.7", f"the 63 surprises added: {bits(total)} bits "
         f"(the rounded rows add to {bits(rounded)})")
    show("1.7", f"the 11 spaces: 11 × {bits(surprise(SEEN[' '], NOVEL))} = "
         f"{bits(11 * round(surprise(SEEN[' '], NOVEL), 3))} bits; the two figures: "
         f"{bits(surprise(SEEN['1'], NOVEL))} + {bits(surprise(SEEN['5'], NOVEL))}"
         f" = {bits(surprise(SEEN['1'], NOVEL) + surprise(SEEN['5'], NOVEL))} bits")
    g = sum(surprise(SEEN[c], NOVEL) for c in GREETING)
    show("1.7", f"the greeting from the chart: one of 8, log₂ 8 = "
         f"{bits(math.log2(8))} bits; from the spike, one in 5: "
         f"{bits(math.log2(5))} bits")
    return g


def answers_s7(g):
    show("1.7", f"G1.3: the greeting's {len(GREETING)} letters by the novel's "
         f"shares: {bits(g)} bits (results/raw/ch01-greeting.txt)")


def s8():
    show("1.8", f"a chance of 1/4 for the piece that came: log₂ 4 = "
         f"{bits(math.log2(4))} bits")
    show("1.8", f"a chance of 0.9: log₂(1/0.9) = {bits(math.log2(1 / 0.9))} "
         f"bits; a chance of 1/1000: log₂ 1000 = {bits(math.log2(1000))} bits")


def answers_yourturn():
    show("1.9", f"1.Y1: 16 equally likely greetings: 16 → 8 → 4 → 2 → 1, "
         f"{math.log2(16):.0f} questions; 32 greetings: {math.log2(32):.0f}")
    show("1.9", f"1.Y2: the toss and a die face: 1/2 × 1/6 = "
         f"{Fraction(1, 2) * Fraction(1, 6)}; 1 + {bits(math.log2(6))} = "
         f"{bits(1 + math.log2(6))} bits = log₂ 12 = {bits(math.log2(12))}")
    spike16 = [("ARRIVED SAFELY", 8), ("MANY HAPPY RETURNS OF THE DAY", 4),
               ("SEND MONEY", 2), ("FATHER SERIOUS", 1),
               ("RESULT DECLARED FIRST DIVISION", 1)]
    parts = []
    for m, n in spike16:
        parts.append(f"{m} {n}/16 {bits(surprise(n, 16))}")
    show("1.9", "1.Y3: the 16-form spike: " + "; ".join(parts) + " bits")
    q = 0.0
    parts = []
    for c in "QUIZ":
        s = surprise(SEEN_QUIZ[c], NOVEL)
        q += s
        parts.append(f"{c} {bits(s)}")
    show("1.9", "1.Y4: QUIZ (results/raw/ch01-yourturn.txt): "
         + " + ".join(parts) + f" = {bits(q)} bits; Q costs most")


def answers_quiz():
    show("quiz", f"ch01-1: one of 8 greetings: 8 → 4 → 2 → 1, "
         f"{math.log2(8):.0f} questions")
    show("quiz", f"ch01-2: one of 32 greetings: log₂ 32 = {bits(math.log2(32))} bits")
    show("quiz", f"ch01-3: 4 of 20 forms: one in 5, log₂ 5 = {bits(math.log2(5))} bits")
    show("quiz", f"ch01-4: 12 of 20 forms: log₂(20/12) = {bits(surprise(12, 20))} bits")
    show("quiz", f"ch01-5: 1/4 × 1/2 = {Fraction(1, 4) * Fraction(1, 2)}: "
         f"2 + 1 = {bits(math.log2(8))} bits")


def answers_part1():
    show("part 1", f"p1-1: 2^10 = {2 ** 10}")
    cups = [10, 10, 10, 20]
    show("part 1", f"p1-2: (10 + 10 + 10 + 20) / 4 = {sum(cups)} / 4 = "
         f"{rupees(sum(cups) / 4)} a cup")
    show("part 1", f"p1-3: 3/20 = {3 / 20:.2f}, 1/5 = 4/20 = {1 / 5:.2f}: 1/5 is bigger")
    show("part 1", f"p1-4: 12/20 = (12 ÷ 4)/(20 ÷ 4) = {Fraction(12, 20)} = {12 / 20}")


def main():
    opening()
    s1()
    s2()
    s3()
    s4()
    s5()
    s6()
    g = s7()
    s8()
    if ANSWERS:
        print("-- answers --")
        answers_s5()
        answers_s6()
        answers_s7(g)
        answers_yourturn()
        answers_quiz()
        answers_part1()


if __name__ == "__main__":
    main()
