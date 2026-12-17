#!/usr/bin/env python3
"""Chapter 4, "A code you cannot misread": every number the chapter works by
hand, worked again by python3's own arithmetic (math.log2, fractions), one line
per step, in the order the chapter shows them. A second calculator, independent
of taar's Rust: a bug in one cannot both make a number and confirm it.

    python3 code/ch04-a-code-you-cannot-misread/byhand.py            # the steps
    python3 code/ch04-a-code-you-cannot-misread/byhand.py --answers  # and the
        answers to the Guess first boxes, Your turn and the quiz

Standard library only; Python 3.9 or newer. A line that starts from a
measurement names its results/raw/ file.
"""
import heapq
import math
import sys
from fractions import Fraction

ANSWERS = "--answers" in sys.argv[1:]


def show(section, text):
    print(f"§{section} {text}")


def entropy(counts):
    total = sum(counts)
    return sum(n / total * math.log2(total / n) for n in counts if n)


def huffman(counts):
    """Huffman's joins: the two smallest piles, again and again (ties to the
    pile made first, as taar breaks them). Returns the code lengths and the
    joins, each as (a, b, a + b)."""
    piles = [(n, i, [i]) for i, n in enumerate(counts) if n]
    heapq.heapify(piles)
    length = [0] * len(counts)
    joins = []
    made = len(counts)
    if len(piles) == 1:
        length[piles[0][2][0]] = 1
        return length, joins
    while len(piles) > 1:
        a = heapq.heappop(piles)
        b = heapq.heappop(piles)
        for s in a[2] + b[2]:
            length[s] += 1
        joins.append((a[0], b[0], a[0] + b[0]))
        heapq.heappush(piles, (a[0] + b[0], made, a[2] + b[2]))
        made += 1
    return length, joins


def codewords(length):
    """The counting rule: shortest first, one more than the last, a 0 added
    on the right when the length grows (RFC 1951, 3.2.2)."""
    order = sorted((l, s) for s, l in enumerate(length) if l)
    code, nxt, at = {}, 0, 0
    for l, s in order:
        nxt <<= l - at
        at = l
        code[s] = format(nxt, f"0{l}b")
        nxt += 1
    return [code.get(s, "") for s in range(len(length))]


def kraft(lengths):
    return sum(Fraction(1, 2 ** l) for l in lengths)


def decode(digits, book):
    """Read digits until they spell a codeword; write it; start again."""
    out, word = [], ""
    for d in digits:
        word += d
        if word in book:
            out.append(book[word])
            word = ""
    return out


SPIKE = ["ARRIVED SAFELY", "MANY HAPPY RETURNS OF THE DAY", "SEND MONEY",
         "FATHER SERIOUS", "RESULT DECLARED FIRST DIVISION"]
SHORT = ["AS", "MHR", "SM", "FS", "RDFD"]
DAY20 = [12, 4, 2, 1, 1]
DAY16 = [8, 4, 2, 1, 1]

# International Morse, ITU-R M.1677-1 (research/telegraph.md §6): a dot is 1
# unit, a dash 3, 1 unit between the signals of a letter, 3 between letters.
MORSE = {"E": ".", "T": "-", "I": "..", "A": ".-", "N": "-.", "S": "...",
         "O": "---", "P": ".--.", "Q": "--.-"}

# Measured (results/raw/ch04-novel.txt, ch04-encode.txt, ch04-rank.txt,
# ch04-orders.txt, ch04-telegram.txt, ch04-compressors.txt)
NOVEL = 737914
H_NOVEL, HUFF_NOVEL = 4.529, 4.565
DIGITS_NOVEL, BODY_NOVEL, FILE_NOVEL, HEAD = 3368730, 421092, 421361, 13
RANK_AVG = 2.481
GZIP, BZIP2, XZ = 264633, 186250, 215932
ORDERS = [(0, 4.529, 4.565), (1, 3.489, 3.542), (2, 2.644, 2.753),
          (3, 1.972, 2.190), (4, 1.562, 1.892)]
TELEGRAM_BITS, TELEGRAM_DIGITS, TELEGRAM_BYTES = 292.595, 297, 63
# the telegram's letters: times in it, surprise in bits by the novel's shares
# (a and A as one; results/raw/ch01-telegram.txt), digits of its codeword
# (results/raw/ch04-telegram.txt)
TELEGRAM = [("space", 11, 2.584, 3), ("S", 6, 4.400, 4), ("T", 5, 3.903, 4),
            ("A", 5, 4.074, 4), ("O", 4, 4.134, 4), ("D", 4, 4.992, 5),
            ("Y", 4, 5.800, 6), ("P", 4, 6.405, 7), ("E", 3, 3.346, 3),
            ("N", 3, 4.218, 4), ("H", 2, 4.372, 4), ("R", 2, 4.441, 5),
            ("U", 2, 5.547, 6), ("I", 1, 4.202, 4), ("L", 1, 5.003, 5),
            ("M", 1, 5.585, 6), ("F", 1, 5.870, 6), ("G", 1, 6.123, 6),
            ("B", 1, 6.281, 6), ("1", 1, 13.118, 13), ("5", 1, 14.970, 15)]
# the Hindi novel (results/raw/ch04-hindi.txt; ch02: 433,989 characters)
HINDI_BYTES, HINDI_CHARS = 1106879, 433989
HINDI_HUFF_BYTE, HINDI_H_BYTE, HINDI_HUFF_CHAR, HINDI_H_CHAR = 3.619, 3.586, 4.927, 4.893


def s1():
    units = {k: sum(1 if c == "." else 3 for c in v) + len(v) - 1
             for k, v in MORSE.items()}
    for k in ["E", "T", "A", "I", "O", "Q"]:
        show("4.1", f"Morse {k} {MORSE[k]}: {units[k]} unit{'s' if units[k] > 1 else ''}")
    stop = [units[c] for c in "STOP"]
    total = sum(stop) + 3 * 3
    show("4.1", f"STOP in Morse: {' + '.join(map(str, stop))} = {sum(stop)} units of "
         f"signal, + 3 gaps × 3 units = {total} units, 9 of them the gaps between letters, "
         f"{9 / total:.0%}")
    show("4.1", "without the gaps, .- reads as A, or as E then T")
    show("4.1", f"5 messages, all codewords the same length: 2^2 = 4 < 5 ≤ 8 = 2^3, "
         f"so 3 binary digits a form, 20 forms × 3 = 60 digits")
    code = ["0", "10", "110", "1110", "1111"]
    book = dict(zip(code, SHORT))
    wire = "0" + "10" + "0" + "110"
    show("4.1", f"the prefix code 0, 10, 110, 1110, 1111: {wire} reads "
         f"{' | '.join(decode(wire, book))}")
    bad = {"0": "AS", "1": "MHR", "01": "SM"}
    show("4.1", f"the code 0, 1, 01: 01 reads AS then MHR ({' | '.join(decode('01', bad))}), "
         f"or SM: two readings")


def s2():
    code = ["0", "10", "110", "1110", "1111"]
    k = kraft(len(c) for c in code)
    parts = " + ".join(f"1/{2 ** len(c)}" for c in code)
    show("4.2", f"Kraft's sum for 0, 10, 110, 1110, 1111: {parts} = {k}")
    k = kraft([1, 1, 2])
    show("4.2", f"Kraft's sum for 0, 1, 01: 1/2 + 1/2 + 1/4 = {k} = {float(k):.2f}, more than 1")
    k = kraft([3] * 5)
    show("4.2", f"Kraft's sum for five 3-digit codewords: 5 × 1/8 = {k} = {float(k):.3f}: "
         f"{1 - k} of the room unused")
    k = kraft([1, 1, 2, 2, 2])
    show("4.2", f"Kraft's sum for lengths 1, 1, 2, 2, 2: 1/2 + 1/2 + 1/4 + 1/4 + 1/4 = {k} = "
         f"{float(k):.2f}, more than 1: no prefix code has them")


def s3():
    length, joins = huffman(DAY20)
    for a, b, c in joins:
        show("4.3", f"the spike of 20: join {a} + {b} = {c}")
    code = codewords(length)
    for m, n, l, c in zip(SPIKE, DAY20, length, code):
        show("4.3", f"{m}: {n} form{'s' if n > 1 else ''}, {l} digit{'s' if l > 1 else ''}, "
             f"codeword {c}")
    digits = sum(n * l for n, l in zip(DAY20, length))
    terms = " + ".join(f"{n} × {l}" for n, l in zip(DAY20, length))
    show("4.3", f"digits for the day: {terms} = {digits}; {digits} / 20 = "
         f"{digits / 20:.3f} binary digits a form")
    h = entropy(DAY20)
    show("4.3", f"entropy of the day (chapter 2): {h:.3f} bits a form; the code spends "
         f"{digits / 20 - h:.3f} more")
    l16, _ = huffman(DAY16)
    d16 = sum(n * l for n, l in zip(DAY16, l16))
    show("4.3", f"the day of 16: lengths {l16}, {d16} / 16 = {d16 / 16:.3f} digits a form, "
         f"entropy {entropy(DAY16):.3f}: every share is a halving, so no waste")


def s4():
    show("4.4", f"the novel: Huffman {HUFF_NOVEL} binary digits a byte, entropy {H_NOVEL} "
         f"bits a byte, {HUFF_NOVEL - H_NOVEL:.3f} more (results/raw/ch04-novel.txt)")
    show("4.4", f"space: 3 digits, surprise 2.584 bits; e: 3 digits, 3.362 bits; "
         f"a byte seen once: 19 digits, {math.log2(NOVEL):.3f} bits")
    lg43, lg87 = math.log2(4 / 3), math.log2(8 / 7)
    show("4.4", f"the day of 3/4 and 1/4 (chapter 2): entropy {entropy([3, 1]):.3f} bits a form")
    show("4.4", f"coded by its own shares: 3/4 × {lg43:.3f} + 1/4 × 2 = "
         f"{0.75 * lg43 + 0.25 * 2:.3f} bits a form")
    show("4.4", f"coded as if 1/2 and 1/2: 3/4 × 1 + 1/4 × 1 = {0.75 + 0.25:.0f} binary digit a form")
    show("4.4", f"coded as if 7/8 and 1/8: 3/4 × {lg87:.3f} + 1/4 × 3 = "
         f"{0.75 * lg87 + 0.25 * 3:.3f} bits a form (0.895 with the rounded {lg87:.3f})")
    show("4.4", f"bits carried by one binary digit: {H_NOVEL} / {HUFF_NOVEL} = "
         f"{H_NOVEL / HUFF_NOVEL:.3f}; stored as 8 digits a byte: {H_NOVEL} / 8 = {H_NOVEL / 8:.3f}")


def s5():
    digits = sum(t * d for _, t, _, d in TELEGRAM)
    bits = sum(t * b for _, t, b, _ in TELEGRAM)
    show("4.5", f"the telegram: {sum(t for _, t, _, _ in TELEGRAM)} letters, "
         f"{digits} binary digits by the novel's code (results/raw/ch04-telegram.txt)")
    show("4.5", f"the same letters' surprises, rounded rows: {bits:.3f} bits (the meter, "
         f"unrounded: {TELEGRAM_BITS})")
    show("4.5", f"{TELEGRAM_DIGITS} digits − {TELEGRAM_BITS} bits = "
         f"{TELEGRAM_DIGITS - TELEGRAM_BITS:.3f}: what whole digits cost the telegram")
    for name, t, b, d in TELEGRAM:
        if name in ("E", "P", "5", "space"):
            show("4.5", f"{name}: surprise {b:.3f} bits, codeword {d} digits "
                 f"({'shorter' if d < b else 'longer'} than its surprise)")
    show("4.5", f"{TELEGRAM_DIGITS} digits / 8 = {TELEGRAM_DIGITS / 8:.3f}, so "
         f"{math.ceil(TELEGRAM_DIGITS / 8)} bytes on the wire against {TELEGRAM_BYTES}")
    show("4.5", "reading the first digits back: 111000 is M, 0100 is A, 0111 is N, "
         "111011 is Y, 000 is space")


def s6():
    body = math.ceil(DIGITS_NOVEL / 8)
    show("4.6", f"the coded novel: {DIGITS_NOVEL} digits / 8 = {DIGITS_NOVEL / 8:.3f}, "
         f"so {body} bytes, the last padded with {body * 8 - DIGITS_NOVEL} zeros")
    total = body + 256 + HEAD
    show("4.6", f"the file: {body} + 256 (the code table) + {HEAD} (the name and the "
         f"length) = {total} bytes (results/raw/ch04-encode.txt: {FILE_NOVEL})")
    show("4.6", f"bits a byte: {total} × 8 / {NOVEL} = {total * 8 / NOVEL:.3f}; the table "
         f"and the rest add {(256 + HEAD) * 8 / NOVEL:.4f}")
    show("4.6", f"the file is {total / NOVEL:.1%} of the novel's {NOVEL} bytes")
    lengths = [1, 2, 3, 4, 4]
    show("4.6", f"the counting rule on lengths 1, 2, 3, 4, 4 gives "
         f"{', '.join(codewords(lengths))}")
    for name, size in (("gzip -9", GZIP), ("xz -9", XZ), ("bzip2 -9", BZIP2)):
        show("4.6", f"{name}: {size} bytes, {size * 8 / NOVEL:.3f} bits a byte "
             f"(results/raw/ch04-compressors.txt)")


def s7():
    room = []
    left, n = 96, 1
    while left:
        take = min(2 ** n, left)
        room.append((n, take))
        left -= take
        n += 1
    k = sum(Fraction(t, 2 ** n) for n, t in room)
    parts = " + ".join(f"{t}/{2 ** n}" for n, t in room)
    show("4.7", "Rohan's code: " + ", ".join(f"{t} codewords of {n} digit{'s' if n > 1 else ''}"
                                               for n, t in room))
    show("4.7", f"its Kraft's sum: {parts} = {float(k):.5f}")
    show("4.7", f"its average: {RANK_AVG} binary digits a byte, {H_NOVEL - RANK_AVG:.3f} "
         f"below the entropy (results/raw/ch04-rank.txt)")


def s8():
    h = entropy([7, 1])
    show("4.8", f"two messages, 7/8 and 1/8: entropy {h:.3f} bits a form; any code "
         f"spends at least 1 digit: {1 - h:.3f} wasted")
    show("4.8", f"U after Q: {math.log2(649 / 648):.3f} bits, and 1 digit: "
         f"{1 - math.log2(649 / 648):.3f} wasted (chapter 3, results/raw/ch03-after-q.txt)")
    for k, h, d in ORDERS:
        show("4.8", f"{k} known: entropy {h:.3f}, Huffman a code a row {d:.3f}, wasted "
             f"{d - h:.3f} (results/raw/ch04-orders.txt)")


def s9():
    show("4.9", "DFloat11: 1 + 7 binary digits kept as they are + about 2.6 for the coded 8-digit "
         f"field = {1 + 7 + 2.6:.1f} binary digits for a 16-digit number, {(1 + 7 + 2.6) / 16:.0%} of it")


def answers():
    print("-- answers --")
    show("G4.1", f"Huffman on the novel: {HUFF_NOVEL}, {HUFF_NOVEL - H_NOVEL:.3f} above "
         f"the entropy {H_NOVEL}")
    show("G4.2", "the figure 5: surprise 14.970 bits, codeword 15 digits")
    show("G4.3", f"the file: {FILE_NOVEL} bytes, {FILE_NOVEL * 8 / NOVEL:.3f} bits a byte; "
         f"gzip {GZIP}, xz {XZ}, bzip2 {BZIP2}")
    show("G4.4", f"Rohan's code: {RANK_AVG} digits a byte, Kraft's sum 5.531: it reads "
         f"back a different text")
    y1 = [6, 2, 1, 1]
    l1, j1 = huffman(y1)
    d1 = sum(n * l for n, l in zip(y1, l1))
    show("4.Y1", f"6, 2, 1, 1 forms: joins {', '.join(f'{a} + {b} = {c}' for a, b, c in j1)}; "
         f"lengths {l1}; codewords {', '.join(codewords(l1))}; {d1} / 10 = {d1 / 10:.3f} "
         f"digits a form; entropy {entropy(y1):.3f}, {d1 / 10 - entropy(y1):.3f} above")
    k = kraft([1, 2, 2, 3])
    show("4.Y2", f"0, 10, 11, 110: Kraft's sum 1/2 + 1/4 + 1/4 + 1/8 = {k} = {float(k):.3f}; "
         f"11 is the start of 110")
    per_byte = HINDI_HUFF_CHAR * HINDI_CHARS / HINDI_BYTES
    show("4.Y3", f"Hindi by bytes: {HINDI_HUFF_BYTE} digits a byte (entropy {HINDI_H_BYTE}); "
         f"by characters: {HINDI_HUFF_CHAR} digits a character (entropy {HINDI_H_CHAR}), "
         f"× {HINDI_CHARS} / {HINDI_BYTES} = {per_byte:.3f} digits a byte "
         f"(results/raw/ch04-hindi.txt)")
    show("quiz", f"the spike of 20: 34 / 20 = 1.700 digits a form; Kraft for lengths 1, 2, 2, 3: "
         f"{float(kraft([1, 2, 2, 3])):.3f}; 7/8 and 1/8: {1 - entropy([7, 1]):.3f} wasted")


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
