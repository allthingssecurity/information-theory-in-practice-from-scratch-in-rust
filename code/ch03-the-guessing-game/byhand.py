#!/usr/bin/env python3
"""Chapter 3, "The guessing game": every number the chapter works by hand,
worked again by python3's own arithmetic (math.log2), one line per step, in
the order the chapter shows them. A second calculator, independent of taar's
Rust: a bug in one cannot both make a number and confirm it.

    python3 code/ch03-the-guessing-game/byhand.py            # the worked steps
    python3 code/ch03-the-guessing-game/byhand.py --answers  # and the answers to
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


def surprise(seen, total):
    return math.log2(total / seen)


def show(section, text):
    print(f"§{section} {text}")


# Gopal dadu's practice register (the story's): 16 letter pairs, the letter he
# heard and the one that came next.
REGISTER = {"T": {"H": 4, "E": 4}, "Q": {"U": 4}, "S": {"T": 2, "O": 2}}

# Measured with taar (case folded, as chapter 1's meter counts).
# results/raw/ch03-after-star.txt and ch03-after-q.txt
STAR = [("T", 11), ("E", 5), ("V", 1)]
Q = [("U", 648), (".", 1)]
# results/raw/ch03-shannon.txt: the novel in Shannon's 27 letters
LETTERS = 692488
NOVEL = {0: 4.098, 1: 3.305, 2: 2.573, 3: 1.941}
# Shannon 1951, section 2, the 27-letter row (research/notes-ch03.md)
SHANNON = {"all 27 equally likely": 4.76, 0: 4.03, 1: 3.32, 2: 3.1}
# Shannon 1951, section 6: with 99 letters known, between these bounds
LOWER_100, UPPER_100 = 0.6, 1.3
# results/raw/ch03-heldout.txt: counted on the first 90%, tested on the last 10%
HELD = 69419
NEVER = {2: 26, 3: 287, 9: 34529}
TOOGOOD = 0.529   # nine letters known, counted on the whole novel
ROWS9 = 342727    # results/raw/ch03-order9.txt: contexts with nine letters known
# results/raw/ch03-telegram-3.txt: the telegram, up to 3 letters known
GUESSED_BITS, GUESSED, FIRST_RIGHT = 128.281, 52, 22
# chapter 1's surprises (results/raw/ch01-telegram.txt, three decimals) of the
# 11 letters never seen with 3 known: 1, 5, space, T, O, D, A, Y; B; D, U
NEVER_CH1 = [13.118, 14.970, 2.584, 3.903, 4.134, 4.992, 4.074, 5.800, 6.281,
             4.992, 5.547]
TELEGRAM_CH1 = 292.595
# results/raw/ch02-compressors.txt and ch03-wall.txt
NOVEL_BYTES, XZ = 737914, 215932


def s1():
    # Morse units (research/telegraph.md §6): dot 1, dash 3, 1 between signals
    show("3.1", "T is one dash: 3 units; V is dot dot dot dash: 1 + 1 + 1 + 1 + 1 "
         "+ 1 + 3 = 9 units")


def s2():
    show("3.2", f"Shannon's subject: 79 of 102 right at the first guess = "
         f"{79 / 102:.1%}; 89 of 129 = {89 / 129:.0%}")


def s3():
    total = sum(sum(r.values()) for r in REGISTER.values())
    show("3.3", f"the register: {total} pairs; rows T {sum(REGISTER['T'].values())}, "
         f"Q {sum(REGISTER['Q'].values())}, S {sum(REGISTER['S'].values())}")
    cols = {}
    for r in REGISTER.values():
        for c, n in r.items():
            cols[c] = cols.get(c, 0) + n
    show("3.3", "the letter after, all rows together: " + ", ".join(
        f"{c} {n}/{total} = {Fraction(n, total)}" for c, n in cols.items()))
    t = REGISTER["T"]
    tt = sum(t.values())
    show("3.3", f"given that T came before: H {t['H']}/{tt} = {Fraction(t['H'], tt)}, "
         f"E {t['E']}/{tt} = {Fraction(t['E'], tt)}")
    show("3.3", f"p(H | T) = 1/2: surprise log₂ 2 = {bits(surprise(t['H'], tt))} bit; "
         f"without T known, H is 4/16 = 1/4: {bits(surprise(4, 16))} bits")
    show("3.3", f"p(U | Q) = 4/4 = 1: surprise {bits(surprise(4, 4))} bits")


def s3_star():
    tot = sum(n for _, n in STAR)
    show("3.3", f"after STAR (results/raw/ch03-after-star.txt): 11 + 5 + 1 = {tot}")
    for c, n in STAR:
        show("3.3", f"  {c}: {n}/{tot} = {n / tot:.3f}, one in {tot / n:.3f}, "
             f"{bits(surprise(n, tot))} bits")
    avg = sum(n / tot * surprise(n, tot) for _, n in STAR)
    show("3.3", f"  the row's average surprise: {bits(avg)} bits")
    qt = sum(n for _, n in Q)
    show("3.3", f"after Q: U {Q[0][1]} of {qt}: log₂({qt}/{Q[0][1]}) = "
         f"{bits(surprise(Q[0][1], qt))} bits")


def answers_s3():
    tot = sum(n for _, n in STAR)
    show("3.3", f"G3.1: T comes most ({STAR[0][1]} of {tot}); V: log₂ {tot} = "
         f"{bits(surprise(1, tot))} bits, over 4 (16 < 17 < 32)")


def s4():
    cols = [4, 4, 4, 2, 2]
    parts = " + ".join(f"{n}/16 × {bits(surprise(n, 16))}" for n in cols)
    h0 = sum(n / 16 * surprise(n, 16) for n in cols)
    show("3.4", f"the next letter, nothing known: {parts} = {bits(h0)} bits")
    rows = []
    for name, r in REGISTER.items():
        n = sum(r.values())
        h = sum(v / n * surprise(v, n) for v in r.values())
        rows.append((name, n, h))
        show("3.4", f"row {name}: {n} pairs, average surprise {bits(h)} bits")
    h1 = sum(n / 16 * h for _, n, h in rows)
    show("3.4", "given the letter before: " + " + ".join(
        f"{n}/16 × {bits(h)}" for _, n, h in rows) + f" = {bits(h1)} bits")
    show("3.4", f"knowing the letter before saves {bits(h0)} − {bits(h1)} = "
         f"{bits(h0 - h1)} bits a letter")
    show("3.4", f"27 equally likely: 16 < 27 < 32, log₂ 27 = {bits(math.log2(27))} bits a letter")
    for k in (0, 1, 2):
        show("3.4", f"{k} known (results/raw/ch03-shannon.txt): novel {NOVEL[k]:.3f}, "
             f"Shannon {SHANNON[k]}, difference {NOVEL[k] - SHANNON[k]:+.3f}")
    show("3.4", f"3 letters known: novel {NOVEL[3]:.3f} (Shannon had no table for it)")


def answers_s5():
    show("3.5", "G3.3: the letters never seen are the 1 and 5, the TODAY after them "
         "(the novel writes to-day), the B after STOP and the end of DADU")


def answers_s4():
    show("3.4", f"G3.2: two letters known, the novel {NOVEL[2]:.3f} against Shannon's "
         f"{SHANNON[2]}: below, by {SHANNON[2] - NOVEL[2]:.3f}")


def s5():
    show("3.5", f"first guess right: {FIRST_RIGHT} of 63 = {FIRST_RIGHT / 63:.0%}")
    never = sum(NEVER_CH1)
    same = TELEGRAM_CH1 - never
    show("3.5", f"the 52 letters guessed: {GUESSED_BITS} bits, "
         f"{GUESSED_BITS / GUESSED:.3f} bits a letter")
    show("3.5", f"the same 52 in chapter 1 (each on its own): {TELEGRAM_CH1} − "
         f"{never:.3f} (the 11 never seen) = {same:.3f} bits, "
         f"{same / GUESSED:.3f} bits a letter")
    show("3.5", f"saved by the letters before: {same:.3f} − {GUESSED_BITS} = "
         f"{same - GUESSED_BITS:.3f} bits")


def s6():
    show("3.6", f"nine letters known: ({LETTERS:,} − 9) / {ROWS9:,} rows = "
         f"{(LETTERS - 9) / ROWS9:.3f} letters a row (results/raw/ch03-order9.txt)")
    show("3.6", f"nine letters known, counted on the whole novel: {TOOGOOD} bits a letter, "
         f"below Shannon's {LOWER_100} for a person who knew 99")
    for k, n in NEVER.items():
        show("3.6", f"{k} letters known: {n} of {HELD} held-out letters never seen "
             f"= {n / HELD:.2%}")


def s8():
    show("3.7", f"xz's file of the novel: {XZ:,} bytes × 8 / {NOVEL_BYTES:,} = "
         f"{XZ * 8 / NOVEL_BYTES:.3f} bits a byte")
    show("3.7", f"3 letters known, the novel in its bytes (results/raw/ch03-bytes.txt): "
         f"1.972 bits a byte × {NOVEL_BYTES:,} = {1.972 * NOVEL_BYTES / 8:,.0f} bytes' worth")


def answers_s6():
    show("3.6", f"G3.4: about half: {NEVER[9]} of {HELD} = {NEVER[9] / HELD:.1%}")


def answers_yourturn():
    row = {"E": 4, "A": 2, "I": 1, "O": 1}
    n = sum(row.values())
    show("3.9", f"3.Y1: p(E | H) = {row['E']}/{n} = {Fraction(row['E'], n)}")
    parts = " + ".join(f"{v}/{n} × {bits(surprise(v, n))}" for v in row.values())
    show("3.9", f"3.Y1: after H: {parts} = "
         f"{bits(sum(v / n * surprise(v, n) for v in row.values()))} bits")
    # results/raw/ch03-after-th.txt: E 8,237 of 14,474 after TH
    show("3.9", f"3.Y2: E after TH: 8,237 of 14,474, one in {14474 / 8237:.3f}, "
         f"{bits(surprise(8237, 14474))} bits, against 3.346 on its own (chapter 1): "
         f"{3.346 - surprise(8237, 14474):.3f} bits less")
    # results/raw/ch03-yourturn.txt: GOPAL DADU, up to 2 letters known
    show("3.9", "3.Y3: never seen: P after GO, A after OP, D after DA; "
         "7 letters guessed, 33.915 bits (results/raw/ch03-yourturn.txt)")


def answers_quiz():
    show("quiz", f"ch03-1: p(H | T) = 4/8: {bits(surprise(4, 8))} bit")
    show("quiz", f"ch03-2: rows T, Q, S: 8/16 × 1 + 4/16 × 0 + 4/16 × 1 = "
         f"{8 / 16 * 1 + 4 / 16 * 0 + 4 / 16 * 1:.2f} bits")
    show("quiz", f"ch03-4: V after STAR: log₂ 17 = {bits(math.log2(17))} bits")
    show("quiz", f"ch03-9: 27 equally likely letters: log₂ 27 = {bits(math.log2(27))} bits")


def main():
    s1()
    s2()
    s3()
    s3_star()
    s4()
    s5()
    s6()
    s8()
    if ANSWERS:
        print("-- answers --")
        answers_s3()
        answers_s4()
        answers_s5()
        answers_s6()
        answers_yourturn()
        answers_quiz()


if __name__ == "__main__":
    main()
