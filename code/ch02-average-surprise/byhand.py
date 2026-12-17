#!/usr/bin/env python3
"""Chapter 2, "Average surprise": every number the chapter works by hand,
worked again by python3's own arithmetic (math.log2, fractions), one line per
step, in the order the chapter shows them. A second calculator, independent
of taar's Rust: a bug in one cannot both make a number and confirm it.

    python3 code/ch02-average-surprise/byhand.py            # the worked steps
    python3 code/ch02-average-surprise/byhand.py --answers  # and the answers to
        the Guess first boxes, Your turn and the quiz

Standard library only; Python 3.9 or newer. A line that starts from a
measurement names its results/raw/ file.
"""
import math
import sys
from fractions import Fraction

ANSWERS = "--answers" in sys.argv[1:]

# Measured, from results/raw/ (fixed: counts, and the bits computed from them)
NOVEL = 737914              # english.txt, bytes (ch02-novel.txt)
NOVEL_CHARS = 728714        # english.txt, characters (ch02-english-chars.txt)
HINDI = 1106879             # hindi.txt, bytes (ch02-hindi-bytes.txt)
HINDI_CHARS = 433989        # hindi.txt, characters (ch02-hindi-chars.txt)
H_NOVEL = 4.528851          # ch02-novel.txt: bits a byte, each byte on its own
H_CAPS = 4.409524           # ch02-capitals.txt: a and A as one
H_EN_CHARS = 4.475188       # ch02-english-chars.txt: bits a character
H_HI_CHARS = 4.893444       # ch02-hindi-chars.txt: bits a character
H_HI_BYTES = 3.586345       # ch02-hindi-bytes.txt: bits a byte
SPACE = 123079              # ch02-novel.txt, row 1
BYTE_224 = 335977           # ch02-hindi-bytes.txt, row 1
TELEGRAM_BITS = 292.595     # ch02-capitals.txt (and ch01-telegram.txt)
GREETING_BITS = 126.438     # ch02-wall.txt (and ch01-greeting.txt)
FIGURES_BITS = (13.118, 14.970)   # the 1 and the 5, ch01-telegram.txt
# chapter 1's table of the telegram's 21 different letters: bits each
# (log₂(737,914 / seen), rounded to three decimals) and times in the telegram
TABLE = [("space", 11, 2.584), ("S", 6, 4.400), ("T", 5, 3.903),
         ("A", 5, 4.074), ("O", 4, 4.134), ("D", 4, 4.992), ("Y", 4, 5.800),
         ("P", 4, 6.405), ("E", 3, 3.346), ("N", 3, 4.218), ("H", 2, 4.372),
         ("R", 2, 4.441), ("U", 2, 5.547), ("I", 1, 4.202), ("L", 1, 5.003),
         ("M", 1, 5.585), ("F", 1, 5.870), ("G", 1, 6.123), ("B", 1, 6.281),
         ("1", 1, 13.118), ("5", 1, 14.970)]
COMPRESSED = {"gzip -9": 264633, "bzip2 -9": 186250, "xz -9": 215932}  # ch02-compressors.txt
HINDI_GZIP = 224079         # ch02-compressors.txt
TAAR_WORD = 13.622          # ch02-taar-word.txt: तार by the Hindi novel's character shares


def b3(x):
    return f"{x:.3f}"


def rupees(x):
    return f"₹{x:,.2f}"


def show(section, text):
    print(f"§{section} {text}")


def entropy(counts):
    total = sum(counts)
    return sum(n / total * math.log2(total / n) for n in counts if n)


def two(p):
    """The average surprise of two messages with shares p and 1 - p."""
    return entropy([p, 1 - p]) if 0 < p < 1 else 0.0


def opening():
    show("2", f"chapter 1's totals: the telegram {TELEGRAM_BITS} bits in 63 bytes; "
         f"the greeting {GREETING_BITS} bits in 29 bytes (results/raw/ch02-wall.txt)")
    show("2", f"the novels: Hindi {HINDI:,} bytes, English {NOVEL:,} bytes: "
         f"{HINDI / NOVEL:.3f} times as many")


def s1():
    show("2.1", f"four cups: 3 × {rupees(10)} + 1 × {rupees(20)} = {rupees(3 * 10 + 20)}; "
         f"{rupees(50)} / 4 = {rupees(50 / 4)} a cup")
    show("2.1", f"the board's two prices: ({rupees(10)} + {rupees(20)}) / 2 = "
         f"{rupees(15)}; 4 × {rupees(15)} = {rupees(60)}, {rupees(10)} more than the till")
    show("2.1", f"by shares: 3/4 × {rupees(10)} + 1/4 × {rupees(20)} = "
         f"{rupees(0.75 * 10)} + {rupees(0.25 * 20)} = {rupees(0.75 * 10 + 0.25 * 20)}")


SPIKE16 = [("ARRIVED SAFELY", 8), ("MANY HAPPY RETURNS OF THE DAY", 4),
           ("SEND MONEY", 2), ("FATHER SERIOUS", 1),
           ("RESULT DECLARED FIRST DIVISION", 1)]
SPIKE20 = [("ARRIVED SAFELY", 12), ("MANY HAPPY RETURNS OF THE DAY", 4),
           ("SEND MONEY", 2), ("FATHER SERIOUS", 1),
           ("RESULT DECLARED FIRST DIVISION", 1)]


def s2():
    total = Fraction(0)
    for m, n in SPIKE16:
        share = Fraction(n, 16)
        s = int(math.log2(16 // n))
        total += share * s
        show("2.2", f"16 forms, {m}: share {share}, surprise {s} "
             f"bit{'s' if s > 1 else ''}, "
             f"{share} × {s} = {share * s} bits")
    show("2.2", f"added: 1/2 + 1/2 + 3/8 + 1/4 + 1/4 = {total} = {float(total):.3f} "
         "bits a form")
    rows = 0.0
    for m, n in SPIKE20:
        s = math.log2(20 / n)
        rows += round(n / 20 * s, 3)
        show("2.2", f"20 forms, {m}: {n}/20 = {n / 20:.3f} × {b3(s)} = "
             f"{b3(n / 20 * s)} bits")
    h = entropy([n for _, n in SPIKE20])
    show("2.2", f"added: {b3(h)} bits a form (the rounded rows add to {b3(rows)})")


def s3():
    show("2.3", "all 20 forms ARRIVED SAFELY: 20/20 × log₂ 1 = 1 × 0 = 0 bits a form")
    for p, label in ((Fraction(1, 2), "1/2"), (Fraction(3, 4), "3/4"),
                     (Fraction(7, 8), "7/8"), (Fraction(15, 16), "15/16")):
        q = 1 - p
        sp, sq = math.log2(1 / p), math.log2(1 / q)
        show("2.3", f"two messages, {label} and {q}: {label} × {b3(sp)} + {q} × "
             f"{b3(sq)} = {b3(float(p) * sp)} + {b3(float(q) * sq)} = "
             f"{b3(two(float(p)))} bits")
    show("2.3", "two messages, 1 and 0: 0 bits; 1/4 and 3/4: "
         f"{b3(two(0.25))} bits, the same as 3/4 and 1/4")
    show("2.3", f"five messages: the spike {b3(entropy([12, 4, 2, 1, 1]))} bits; "
         f"all five equally likely, 4 forms each: log₂ 5 = {b3(math.log2(5))} bits")
    show("2.3", f"20 different messages, one form each: log₂ 20 = {b3(math.log2(20))} bits")


def s4():
    plain = sum(b for _, _, b in TABLE)
    show("2.4", f"Rohan: the 21 different letters' surprises added: {b3(plain)} "
         f"bits; / 21 = {b3(plain / 21)} bits a letter")
    show("2.4", f"× 63 letters = {plain / 21 * 63:.1f} bits; the meter added "
         f"{TELEGRAM_BITS}: {plain / 21 * 63 - TELEGRAM_BITS:.1f} bits too many")
    show("2.4", "in Rohan's average the figure 5 and the space each weigh 1/21; "
         "in the telegram the 5 is 1 letter of 63, the spaces 11 of 63")
    show("2.4", f"by the telegram's own shares: {TELEGRAM_BITS} / 63 = "
         f"{b3(TELEGRAM_BITS / 63)} bits a letter")
    show("2.4", f"the spike by taar: {b3(entropy([12, 4, 2, 1, 1]))} bits a message "
         "(results/raw/ch02-spike.txt)")
    show("2.4", f"96 different bytes, equally likely: log₂ 96 = {b3(math.log2(96))}; "
         "2^6 = 64 < 96 < 128 = 2^7")
    s = math.log2(NOVEL / SPACE)
    show("2.4", f"space: {SPACE} / {NOVEL} = {SPACE / NOVEL:.3f}; surprise "
         f"{b3(s)}; {SPACE / NOVEL:.3f} × {b3(s)} = {b3(SPACE / NOVEL * s)} bits "
         "(results/raw/ch02-novel.txt)")
    show("2.4", f"8 − {b3(math.log2(96))} = {b3(8 - math.log2(96))}; "
         f"{b3(math.log2(96))} − {b3(H_NOVEL)} = {b3(math.log2(96) - H_NOVEL)} "
         "bits a byte")
    bits = H_NOVEL * NOVEL
    show("2.4", f"the novel: {b3(H_NOVEL)} × {NOVEL:,} = {bits:,.0f} bits = "
         f"{bits / 8:,.0f} bytes' worth, against {NOVEL:,} bytes of room "
         f"({H_NOVEL / 8 * 100:.1f}%)")


def s5():
    show("2.5", f"the telegram: {TELEGRAM_BITS} / 63 = {b3(TELEGRAM_BITS / 63)} bits "
         f"a byte; the novel, a and A as one: {b3(H_CAPS)} (results/raw/ch02-capitals.txt)")
    f = sum(FIGURES_BITS)
    show("2.5", f"the two figures: {b3(FIGURES_BITS[0])} + {b3(FIGURES_BITS[1])} = "
         f"{b3(f)} bits")
    show("2.5", f"without them: ({TELEGRAM_BITS} − {b3(f)}) / 61 = "
         f"{b3(TELEGRAM_BITS - f)} / 61 = {b3((TELEGRAM_BITS - f) / 61)} bits a letter")
    show("2.5", f"a and A apart: {b3(H_NOVEL)} − {b3(H_CAPS)} = "
         f"{b3(H_NOVEL - H_CAPS)} bits a byte")
    show("2.5", f"the spike: {b3(entropy([12, 4, 2, 1, 1]))} bits a form; ARRIVED "
         "SAFELY letter by letter: 63.514 bits (results/raw/ch02-arrived.txt)")


def s6():
    show("2.6", "तार: त 224 164 164, ा 224 164 190, र 224 164 176: 3 characters, "
         "3 × 3 = 9 bytes; TAAR: 84 65 65 82, 4 bytes")
    show("2.6", f"Hindi: {HINDI:,} / {HINDI_CHARS:,} = {HINDI / HINDI_CHARS:.3f} "
         f"bytes a character; English: {NOVEL:,} / {NOVEL_CHARS:,} = "
         f"{NOVEL / NOVEL_CHARS:.3f}")
    show("2.6", f"bytes a letter, Hindi against English: {HINDI / HINDI_CHARS:.3f} / "
         f"{NOVEL / NOVEL_CHARS:.3f} = {(HINDI / HINDI_CHARS) / (NOVEL / NOVEL_CHARS):.2f}")
    show("2.6", f"bits a character: Hindi {b3(H_HI_CHARS)}, English {b3(H_EN_CHARS)}: "
         f"Hindi {b3(H_HI_CHARS - H_EN_CHARS)} more")
    hb = H_HI_CHARS * HINDI_CHARS / HINDI
    eb = H_EN_CHARS * NOVEL_CHARS / NOVEL
    show("2.6", f"bits a byte from characters: Hindi {b3(H_HI_CHARS)} × {HINDI_CHARS:,}"
         f" / {HINDI:,} = {b3(hb)}; English {b3(H_EN_CHARS)} × {NOVEL_CHARS:,} / "
         f"{NOVEL:,} = {b3(eb)}")
    show("2.6", f"the same: {b3(H_HI_CHARS)} / {HINDI / HINDI_CHARS:.3f} = {b3(hb)} "
         "bits a byte")


def s7():
    per_char = H_HI_BYTES * HINDI / HINDI_CHARS
    show("2.7", f"Hindi byte by byte: {b3(H_HI_BYTES)} bits a byte × "
         f"{HINDI / HINDI_CHARS:.3f} bytes a character = {b3(per_char)} bits a "
         f"character, against {b3(H_HI_CHARS)} counted by characters")
    show("2.7", f"byte 224: {BYTE_224:,} of {HINDI:,} = {BYTE_224 / HINDI:.3f}; "
         f"surprise log₂({HINDI} / {BYTE_224}) = {b3(math.log2(HINDI / BYTE_224))} bits "
         "(results/raw/ch02-hindi-bytes.txt)")
    for name, n in COMPRESSED.items():
        show("2.7", f"{name}: {n:,} bytes × 8 = {n * 8:,} binary digits; / {NOVEL:,} = "
             f"{b3(n * 8 / NOVEL)} bits a byte (results/raw/ch02-compressors.txt)")
    show("2.7", f"gzip -9 on hindi.txt: {HINDI_GZIP:,} × 8 / {HINDI:,} = "
         f"{b3(HINDI_GZIP * 8 / HINDI)} bits a byte")


def s8():
    show("2.8", f"bits a character = bits a byte × bytes a character: "
         f"{b3(H_HI_CHARS * HINDI_CHARS / HINDI)} × {HINDI / HINDI_CHARS:.3f} = "
         f"{b3(H_HI_CHARS)}")
    show("2.8", f"256 bytes, every one the same chance: log₂ 256 = {b3(math.log2(256))} "
         "bits a byte")


def answers_guess():
    show("2.4", f"G2.1: below {b3(math.log2(96))}: {b3(H_NOVEL)} bits a byte "
         "(results/raw/ch02-novel.txt)")
    show("2.5", f"G2.2: above: {b3(TELEGRAM_BITS / 63)} against {b3(H_CAPS)}; "
         f"without the figures {b3((TELEGRAM_BITS - sum(FIGURES_BITS)) / 61)}")
    show("2.6", f"G2.3: above: Hindi {b3(H_HI_CHARS)}, English {b3(H_EN_CHARS)} "
         "bits a character")
    show("2.7", f"G2.4: below: gzip -9 {b3(COMPRESSED['gzip -9'] * 8 / NOVEL)} "
         f"bits a byte against {b3(H_NOVEL)}")


def answers_yourturn():
    show("2.9", f"2.Y1: 4, 2 and 2 of 8 forms: 1/2 × 1 + 1/4 × 2 + 1/4 × 2 = "
         f"{entropy([4, 2, 2])} bits a form; all 8 the same: 0; 8 different: "
         f"log₂ 8 = {math.log2(8):.0f}")
    show("2.9", f"2.Y2: 6 cups at {rupees(10)}, 3 at {rupees(20)}, 1 at {rupees(40)}: "
         f"0.6 × 10 + 0.3 × 20 + 0.1 × 40 = 6 + 6 + 4 = {rupees(16)}; "
         f"(6 × 10 + 3 × 20 + 1 × 40) / 10 = {rupees((60 + 60 + 40) / 10)}; "
         f"the board's plain average ({rupees(10)} + {rupees(20)} + {rupees(40)}) / 3 = "
         f"{rupees(70 / 3)}")
    show("2.9", f"2.Y3: तार by the Hindi novel's character shares: {TAAR_WORD} bits "
         f"for 3 characters, {TAAR_WORD / 3:.3f} a character, "
         f"{TAAR_WORD / 9:.3f} a byte (results/raw/ch02-taar-word.txt)")


def answers_quiz():
    show("quiz", f"ch02-1: 6 at {rupees(10)}, 2 at {rupees(30)}: 3/4 × 10 + 1/4 × 30 = "
         f"{rupees(0.75 * 10 + 0.25 * 30)} a cup; the till (6 × 10 + 2 × 30) / 8 = "
         f"{rupees(120)} / 8 = {rupees(120 / 8)}")
    show("quiz", f"ch02-2: the 16-form spike: {entropy([8, 4, 2, 1, 1])} bits a form")
    show("quiz", f"ch02-3: 4 equally likely messages: log₂ 4 = {b3(math.log2(4))} bits; "
         f"1/4 × 2 × 4 = {entropy([1, 1, 1, 1])}")
    show("quiz", f"ch02-10: {b3(H_HI_CHARS * HINDI_CHARS / HINDI)} × "
         f"{HINDI / HINDI_CHARS:.3f} = {b3(H_HI_CHARS * HINDI_CHARS / HINDI * HINDI / HINDI_CHARS)}"
         " bits a character")


def main():
    opening()
    s1()
    s2()
    s3()
    s4()
    s5()
    s6()
    s7()
    s8()
    if ANSWERS:
        print("-- answers --")
        answers_guess()
        answers_yourturn()
        answers_quiz()


if __name__ == "__main__":
    main()
