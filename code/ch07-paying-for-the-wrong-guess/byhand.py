#!/usr/bin/env python3
"""Chapter 7, "Paying for the wrong guess": every number the chapter works by
hand, worked again by python3's own arithmetic (fractions, math.log2,
math.log), one line per step, in the order the chapter shows them. A second
calculator, independent of taar's Rust: a bug in one cannot both make a
number and confirm it.

    python3 code/ch07-paying-for-the-wrong-guess/byhand.py            # the worked steps
    python3 code/ch07-paying-for-the-wrong-guess/byhand.py --answers  # and the answers
        to the Guess first boxes, Your turn, the quiz and the Part 3 review

Standard library only; Python 3.9 or newer. A line that starts from a
measurement names its results/raw/ file.
"""
import math
import sys
from fractions import Fraction

ANSWERS = "--answers" in sys.argv[1:]

# The four messages, and how many of 8 forms said each on the two days
MESSAGES = ["ARRIVED SAFELY", "MANY HAPPY RETURNS OF THE DAY", "SEND MONEY",
            "FATHER SERIOUS"]
FAMILY = [4, 2, 1, 1]
MARKET = [2, 1, 4, 1]

# Measured: results/raw/ch07-novels.txt (the novel by the Hindi novel's
# order-0 model, and the other way round)
EN_BYTES, HI_BYTES = 737914, 1106879
EN_BY_HI_DIGITS, EN_OWN_DIGITS = 9971822, 3341903
EN_BY_HI_X, EN_H = 13.514, 4.529
HI_BY_EN_X, HI_H = 14.697, 3.586
# results/raw/ch07-frozen.txt: order 4, read the first 90%, fixed
FROZEN = {("english", "english"): 1.837, ("english", "hindi"): 14.779,
          ("hindi", "english"): 10.773, ("hindi", "hindi"): 1.334}
HI_HELD, HI_BY_EN_DIGITS = 110688, 1635897
EN_READ_BITS = 1.594
EN_HELD, EN_FROZEN_DIGITS, HI_FROZEN_DIGITS = 73792, 135581, 147696
# results/raw/ch07-alone.txt: each held-out 10% as a file of its own, coded
# by chapter 6's model starting empty (ctx --encode)
EN_ALONE_DIGITS, HI_ALONE_DIGITS = 182382, 156169
# results/raw/ch07-telegram.txt: the telegram, a and A as one
TELEGRAM_OWN, TELEGRAM_NOVEL = 252.276, 292.595
TELEGRAM_DIGITS, TELEGRAM_OWN_DIGITS, TELEGRAM_BYTES = 294, 253, 63
# results/raw/ch07-loss.txt and ch07-yourturn.txt: loss in nats a byte
LOSS4_READ, LOSS4_HELD = 1.105, 1.274
LOSS8_READ, LOSS8_HELD = 0.473, 1.435
# results/raw/ch07-untrained.txt
UNTRAINED_HI_KL = 4.414


def b3(x):
    return f"{x:.3f}"


def show(section, text):
    print(f"§{section} {text}")


def surprise(share):
    return math.log2(1 / share)


def sign(x, places=0):
    """A signed number with a true minus sign (U+2212), as the text prints it."""
    t = f"{abs(x):.{places}f}"
    return ("−" if x < 0 else "+") + t


def shares(counts):
    n = sum(counts)
    return [Fraction(c, n) for c in counts]


def s1():
    p = shares(FAMILY)
    q = shares(MARKET)
    for m, c, pi, qi in zip(MESSAGES, FAMILY, p, q):
        show("7.1", f"{m}: {c} of 8 forms, share {pi}; own book {b3(surprise(pi))} "
             f"bits, merchants' book (chance {qi}) {b3(surprise(qi))} bits")
    own = sum(c * surprise(pi) for c, pi in zip(FAMILY, p))
    show("7.1", "the family's day by its own book: 4 × 1 + 2 × 2 + 1 × 3 + 1 × 3 = "
         f"{own:.0f} bits, {own:.0f} / 8 = {b3(own / 8)} bits a form")


def s2():
    p = shares(FAMILY)
    q = shares(MARKET)
    wrong = sum(c * surprise(qi) for c, qi in zip(FAMILY, q))
    show("7.2", f"the family's day by the merchants' book: {wrong:.0f} bits, "
         f"{b3(wrong / 8)} bits a form (4 × 2 + 2 × 3 + 1 × 1 + 1 × 3 = 8 + 6 + 1 + 3)")
    x = sum(pi * surprise(qi) for pi, qi in zip(p, q))
    show("7.2", f"cross-entropy: 1/2 × 2 + 1/4 × 3 + 1/8 × 1 + 1/8 × 3 = {b3(x)} bits "
         "a form")
    extras = [surprise(qi) - surprise(pi) for pi, qi in zip(p, q)]
    show("7.2", "extra bits a message: " + ", ".join(
        f"{m} {sign(e)}" for m, e in zip(MESSAGES, extras)))
    kl = sum(pi * e for pi, e in zip(p, extras))
    show("7.2", "the extras weighed by the family's shares: 1/2 × 1 + 1/4 × 1 + "
         f"1/8 × (−2) + 1/8 × 0 = {b3(kl)} bits a form")
    show("7.2", f"KL divergence: {b3(x)} − 1.750 = {b3(x - 1.75)} bits a form, "
         f"× 8 forms = {(x - 1.75) * 8:.0f} bits on the day (18 − 14)")
    show("7.2", "the family's own book: every extra 0, KL divergence 0 bits")
    show("7.2", "never below 0: 2.250 ≥ 1.750 by the merchants' book, 2.375 ≥ 1.750 the "
         "other way (§7.3); 0 only with the day's own book")


def s3():
    p = shares(MARKET)
    q = shares(FAMILY)
    wrong = sum(c * surprise(qi) for c, qi in zip(MARKET, q))
    show("7.3", f"the merchants' day by the family's book: SEND MONEY 4 × 3 + ARRIVED "
         f"SAFELY 2 × 1 + FATHER SERIOUS 1 × 3 + MANY HAPPY RETURNS 1 × 2 = "
         f"{wrong:.0f} bits, {b3(wrong / 8)} bits a form")
    h = sum(pi * surprise(pi) for pi in p)
    show("7.3", f"the merchants' entropy {b3(h)} bits a form; KL divergence "
         f"{b3(wrong / 8)} − {b3(h)} = {b3(wrong / 8 - h)} bits a form, against "
         "0.500 the other way")


def s4():
    show("7.4", f"the novel by the Hindi novel's chances: ({EN_BY_HI_DIGITS} − "
         f"{EN_OWN_DIGITS}) / {EN_BYTES} = "
         f"{b3((EN_BY_HI_DIGITS - EN_OWN_DIGITS) / EN_BYTES)} digits a byte more "
         "(results/raw/ch07-novels.txt)")
    show("7.4", f"KL divergence {b3(EN_BY_HI_X)} − {b3(EN_H)} = "
         f"{b3(EN_BY_HI_X - EN_H)} bits a byte; the other way {b3(HI_BY_EN_X)} "
         f"bits a byte, against the Hindi novel's own {b3(HI_H)}")
    show("7.4", f"the coded novel: {EN_BY_HI_DIGITS} / 8 = "
         f"{EN_BY_HI_DIGITS / 8:,.0f} bytes, {EN_BY_HI_DIGITS / 8 / EN_BYTES:.2f} × "
         "the novel's own size")
    show("7.4", f"a byte the model never saw: 1 mark of 65,536, log₂ 65,536 = "
         f"{b3(math.log2(65536))} bits")


def s5():
    show("7.5", f"the English held-out {EN_HELD:,} bytes: {EN_ALONE_DIGITS:,} digits "
         f"starting empty (results/raw/ch07-alone.txt), {EN_FROZEN_DIGITS:,} with "
         f"the frozen English model (ch07-frozen.txt): "
         f"{EN_ALONE_DIGITS - EN_FROZEN_DIGITS:,} fewer; "
         f"{b3(EN_ALONE_DIGITS / EN_HELD)} against {b3(EN_FROZEN_DIGITS / EN_HELD)} "
         f"bits a byte; {EN_ALONE_DIGITS - EN_FROZEN_DIGITS:,} / {EN_HELD:,} = "
         f"{b3((EN_ALONE_DIGITS - EN_FROZEN_DIGITS) / EN_HELD)} saved; "
         f"on the text it read {b3(EN_READ_BITS)}")
    show("7.5", f"Hindi held-out by the English model: {HI_BY_EN_DIGITS} digits / 8 = "
         f"{HI_BY_EN_DIGITS / 8:,.1f}, so {math.ceil(HI_BY_EN_DIGITS / 8):,} bytes for {HI_HELD:,} bytes of text, "
         f"{HI_BY_EN_DIGITS / 8 / HI_HELD:.2f} × its size")
    show("7.5", f"the Hindi held-out {HI_HELD:,} bytes: {HI_ALONE_DIGITS:,} digits "
         f"starting empty, {HI_FROZEN_DIGITS:,} with the frozen Hindi model: "
         f"{HI_ALONE_DIGITS - HI_FROZEN_DIGITS:,} fewer; "
         f"{b3(HI_ALONE_DIGITS / HI_HELD)} against {b3(HI_FROZEN_DIGITS / HI_HELD)} "
         f"bits a byte, {b3((HI_ALONE_DIGITS - HI_FROZEN_DIGITS) / HI_HELD)} saved")
    eh, hh = FROZEN[("english", "hindi")], FROZEN[("hindi", "hindi")]
    show("7.5", f"on the Hindi held-out text: {b3(eh)} − {b3(hh)} = {b3(eh - hh)} bits "
         "a byte between the two models (the text's entropy cancels)")
    he, ee = FROZEN[("hindi", "english")], FROZEN[("english", "english")]
    show("7.5", f"on the English held-out text: {b3(he)} − {b3(ee)} = {b3(he - ee)} "
         "bits a byte")


def s6():
    show("7.6", f"the telegram: {TELEGRAM_NOVEL} − {TELEGRAM_OWN} = "
         f"{b3(TELEGRAM_NOVEL - TELEGRAM_OWN)} bits, / {TELEGRAM_BYTES} = "
         f"{b3((TELEGRAM_NOVEL - TELEGRAM_OWN) / TELEGRAM_BYTES)} bits a letter "
         "(results/raw/ch07-telegram.txt)")
    show("7.6", f"from the printed surprises: 14.970 − 5.977 = {b3(14.970 - 5.977)}, "
         f"where taar subtracts the unrounded ones and prints 8.992")
    show("7.6", f"in the coder's digits: {TELEGRAM_DIGITS} − {TELEGRAM_OWN_DIGITS} = "
         f"{TELEGRAM_DIGITS - TELEGRAM_OWN_DIGITS}")
    show("7.6", f"the 5 of 15: own share 1/63, {b3(math.log2(63))} bits; in the "
         f"novel 23 of 737,914, {b3(math.log2(737914 / 23))} bits; extra "
         f"{b3(math.log2(737914 / 23) - math.log2(63))}")
    show("7.6", f"the E: own share 3/63, {b3(math.log2(63 / 3))} bits; in the novel "
         f"72,582 of 737,914, {b3(math.log2(737914 / 72582))} bits; extra "
         f"{sign(math.log2(737914 / 72582) - math.log2(63 / 3), 3)}")


def s7():
    for n, label in [(1, "once a year"), (2, "twice"), (4, "four times"),
                     (12, "every month"), (365, "every day")]:
        show("7.7", f"₹1 at 100% a year, credited {label}: (1 + 1/{n})^{n} = "
             f"₹{(1 + 1 / n) ** n:.3f}")
    show("7.7", f"e = {math.e:.6f}")
    x, steps = 256.0, []
    while x > 1:
        x /= math.e
        steps.append(f"{x:.2f}")
    show("7.7", "256 divided by e again and again: " + " → ".join(steps)
         + f": between 5 and 6 divisions; ln 256 = {b3(math.log(256))}")
    show("7.7", f"ln 2 = {math.log(2):.4f}: one bit is 0.693 nats; "
         f"8 × {math.log(2):.4f} = {b3(8 * math.log(2))} nats")
    show("7.7", f"one nat = 1 / {math.log(2):.4f} = {math.log2(math.e):.4f} bits")
    show("7.7", f"a chance of 1/e = {1 / math.e:.3f} costs 1 nat, "
         f"{math.log2(math.e):.3f} bits")
    show("7.7", f"the family's day by the merchants' book: 2.250 bits × ln 2 "
         f"({math.log(2):.6f}) = {b3(2.25 * math.log(2))} nats a form; KL "
         f"divergence 0.500 × ln 2 = {b3(0.5 * math.log(2))} nats")


def s8():
    show("7.8", f"a model that read nothing: every byte 1/256: log₂ 256 = "
         f"{b3(math.log2(256))} bits, ln 256 = {b3(math.log(256))} nats, whatever "
         "the text")
    show("7.8", f"the Hindi novel's entropy 3.586 bits a byte: KL divergence 8.000 − "
         f"3.586 = {b3(8 - 3.586)} bits a byte (results/raw/ch07-untrained.txt says "
         f"{UNTRAINED_HI_KL})")
    show("7.8", f"KL divergence of a model that read nothing: 8.000 − 4.529 = "
         f"{b3(8 - 4.529)} bits a byte for English, 8.000 − 3.586 = {b3(8 - 3.586)} "
         "for Hindi")
    show("7.8", f"the gap between held-out loss and training loss: {LOSS4_HELD} − "
         f"{LOSS4_READ} = {b3(LOSS4_HELD - LOSS4_READ)} nats a byte "
         "(results/raw/ch07-loss.txt)")
    show("7.8", f"held-out loss 1.837 bits a byte × 0.6931 = {b3(1.837 * math.log(2))} "
         f"nats; on the text it read 1.594 × 0.6931 = {b3(1.594 * math.log(2))} "
         "(taar converts the unrounded bits: 1.274 and 1.105, "
         "results/raw/ch07-loss.txt)")
    q = shares(MARKET)
    like = Fraction(1)
    for c, qi in zip(FAMILY, q):
        like *= qi ** c
    show("7.8", f"the family's day, the merchants' chances multiplied: "
         f"(1/4)^4 × (1/8)^2 × (1/2) × (1/8) = 1/256 × 1/64 × 1/2 × 1/8 = {like}")
    show("7.8", f"its surprise: log₂ {like.denominator:,} = "
         f"{b3(math.log2(like.denominator))} bits; in nats ln 262,144 = "
         f"{b3(math.log(262144))} (18 × ln 2 = 18 × {math.log(2):.6f}); a form "
         f"{b3(18 * math.log(2) / 8)} nats")


def s9():
    show("7.9", f"loss 2.31 nats a piece × 1.4427 = {b3(2.31 * math.log2(math.e))} "
         "bits a piece")
    show("7.9", f"a model of 256 choices, before any reading: ln 256 = "
         f"{b3(math.log(256))} nats")
    show("7.9", f"the English model on Hindi held-out: 14.779 bits × 0.6931 = "
         f"{b3(14.779 * math.log(2))} nats a byte, above the 5.545 of a model "
         "that read nothing")


def answers():
    print("-- answers --")
    show("G7.1", "the merchants' day by the family's book: 2.375 bits a form, KL "
         "divergence 0.625, more than 0.500")
    show("G7.2", f"above 8: {b3(EN_BY_HI_X)} bits a byte (results/raw/ch07-novels.txt)")
    show("G7.3", f"about the same: {b3(FROZEN[('english', 'hindi')])} bits a byte with "
         f"four bytes known, against {b3(HI_BY_EN_X)} at order 0")
    show("G7.4", f"the same: ln 256 = {b3(math.log(256))} nats a byte on both texts")
    p = shares(FAMILY)
    x = sum(pi * 2 for pi in p)
    show("7.10", f"7.Y1: the family's day by a book of four equal chances: every "
         f"message 2 bits, {b3(x)} bits a form; KL divergence {b3(x)} − 1.750 = "
         f"{b3(x - 1.75)}")
    show("7.10", f"7.Y2: 1.386 nats × 1.4427 = {b3(1.386 * math.log2(math.e))} bits "
         f"(ln 4 = {b3(math.log(4))}); 1 bit = {math.log(2):.3f} nats; "
         f"5.545 nats = {b3(5.545 * math.log2(math.e))} bits")
    show("7.10", f"7.Y3: order 8: loss on the text it read {LOSS8_READ}, held-out "
         f"{LOSS8_HELD} nats a byte, a gap of {b3(LOSS8_HELD - LOSS8_READ)}; order 4: "
         f"{LOSS4_READ} and {LOSS4_HELD}, a gap of {b3(LOSS4_HELD - LOSS4_READ)} "
         "(results/raw/ch07-yourturn.txt, ch07-loss.txt)")
    # quiz
    show("quiz", "ch07-1: 1/2 × 2 + 1/4 × 3 + 1/8 × 1 + 1/8 × 3 = 2.250 bits a form")
    show("quiz", "ch07-2: 2.250 − 1.750 = 0.500 bits a form")
    show("quiz", f"ch07-4: 8 bits × {math.log(2):.4f} = {b3(8 * math.log(2))} nats")
    show("quiz", f"ch07-5: 2.31 × 1.4427 = {b3(2.31 * math.log2(math.e))} bits")
    # Part 3 review
    show("P3", f"p3-2: Kraft's sum for lengths 1, 2, 3, 3: 1/2 + 1/4 + 1/8 + 1/8 = "
         f"{Fraction(1, 2) + Fraction(1, 4) + Fraction(1, 8) + Fraction(1, 8)}")
    show("P3", f"p3-4: 182,432 bytes × 8 / 737,914 bytes = "
         f"{b3(182432 * 8 / 737914)} bits a byte (results/raw/ch06-novel.txt)")


def main():
    s1()
    s2()
    s3()
    s4()
    s5()
    s6()
    s7()
    s8()
    s9()
    if ANSWERS:
        answers()


if __name__ == "__main__":
    main()
