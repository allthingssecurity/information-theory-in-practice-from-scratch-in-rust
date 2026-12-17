#!/usr/bin/env python3
"""Chapter 10, "Prediction is compression": every number the chapter works
by hand, worked again by python3's own arithmetic, one line per step, in the
order the chapter shows them. A second calculator, independent of taar's
Rust: a bug in one cannot both make a number and confirm it.

    python3 code/ch10-prediction-is-compression/byhand.py            # the worked steps
    python3 code/ch10-prediction-is-compression/byhand.py --answers  # and the answers
        to the Guess first boxes, Your turn and the quiz

Standard library only; Python 3.9 or newer. A line that starts from a
measurement names its results/raw/ file; a published number names its paper,
table and version (research/notes-ch10.md).
"""
import math
import sys
from fractions import Fraction

ANSWERS = "--answers" in sys.argv[1:]
SHARED = 65536 - 256  # chapter 6's rule: 1 mark a byte, 65,280 shared out


def b3(x):
    return f"{x:.3f}"


def show(section, text):
    print(f"§{section} {text}")


def marks(chances, shared):
    """1 mark each, then `shared` marks shared out by the chances, each
    share rounded down to a whole number."""
    return [1 + math.floor(p * shared) for p in chances]


# §10.2: Gopal dadu's four telegrams on a pencil ruler: 1 mark each, then 12
# more shared out by the chances
SMALL = 12
GUESS = [("ARRIVED SAFELY", Fraction(3, 4)), ("MANY HAPPY RETURNS", Fraction(1, 8)),
         ("SEND MONEY", Fraction(1, 16)), ("FATHER SERIOUS", Fraction(1, 16))]


def s2():
    m = marks([p for _, p in GUESS], SMALL)
    for (name, p), k in zip(GUESS, m):
        share = p * SMALL
        show("10.2", f"{name}: chance {p}; {p} × {SMALL} = {share} ({float(share)}), "
             f"rounded down {math.floor(share)}; 1 + {math.floor(share)} = {k} mark{'s' if k > 1 else ''}")
    total = sum(m)
    show("10.2", f"the marks add up to {' + '.join(map(str, m))} = {total}")
    for (name, p), k in zip(GUESS, m):
        show("10.2", f"{name}: by its chance log₂ {1 / p} = {b3(math.log2(1 / p))} bits; "
             f"by its marks log₂({total}/{k}) = {b3(math.log2(total / k))} bits")
    avg_p = sum(p * math.log2(1 / p) for _, p in GUESS)
    avg_m = sum(p * math.log2(total / k) for (_, p), k in zip(GUESS, m))
    show("10.2", f"on average, weighing each by its chance: {b3(float(avg_p))} bits by the chances, "
         f"{b3(float(avg_m))} by the marks: {b3(float(avg_m - avg_p))} bits more a telegram")
    # taar's ruler: 256 bytes, 1 mark each, 65,280 shared out
    for p in (Fraction(1, 2), Fraction(1, 4)):
        k = 1 + math.floor(p * SHARED)
        show("10.2", f"taar's ruler, a chance of {p}: {p} × 65,280 = {p * SHARED}; 1 + {p * SHARED} = {k} marks")
    show("10.2", "every total is at most 256 + 65,280 = 65,536 marks: the rounding down only takes marks away")
    return total


# §10.3: the far end's calculator gives the first chance a hair lower
def s3():
    far_p = Fraction(7_499_999, 10_000_000)
    show("10.3", "near end: 3/4 × 12 = 9 exactly; 1 + 9 = 10 marks for ARRIVED SAFELY, 14 in all")
    show("10.3", f"far end: 0.7499999 × 12 = {float(far_p * 12)}, rounded down 8; 1 + 8 = 9 marks, 13 in all")
    show("10.3", f"the line ends at the cut after ARRIVED SAFELY: near end 10/14 = {b3(10 / 14)} of the line, "
         f"far end 9/13 = {b3(9 / 13)}")
    show("10.3", f"a point between {b3(9 / 13)} and {b3(10 / 14)} reads ARRIVED SAFELY at the near end "
         "and MANY HAPPY RETURNS at the far end")


# §10.4: the held-out texts, by chapter 9's networks (results/raw/ch10-heldout.txt,
# ch10-hindi.txt, ch10-referees.txt)
HELD, HI_HELD = 73792, 110688
CHANCE_BITS, MARK_BITS, DIGITS, CODED, HEAD = 134689.2, 134964.9, 134966, 16871, 21
FILE = CODED + HEAD
HI_FILE = 13579
MIXED, HI_MIXED = 15709, 13320
REFS_EN = [("xz -9, the held-out text alone", 26124), ("xz -9, whole less first 90%", 20256),
           ("bzip2 -9, whole less first 90%", 17147)]
COUNTS_EN = [("counts, 4 bytes known (ch 7)", 135581), ("counts, 5 bytes known (ch 8)", 132746)]


def s4():
    show("10.4", f"by the chances: {CHANCE_BITS} bits / {HELD} bytes = {b3(CHANCE_BITS / HELD)} bits a byte "
         "(results/raw/ch10-heldout.txt)")
    show("10.4", f"by the marks: {MARK_BITS} / {HELD} = {b3(MARK_BITS / HELD)}; the marks cost "
         f"{MARK_BITS - CHANCE_BITS:.1f} bits more, {b3((MARK_BITS - CHANCE_BITS) / HELD)} a byte")
    show("10.4", f"coded: {DIGITS} binary digits; {DIGITS} / 8 = {DIGITS / 8:.2f}, so {CODED} bytes; "
         f"{DIGITS} − {MARK_BITS} = {DIGITS - MARK_BITS:.1f} digits more than the marks' bits")
    show("10.4", f"the file: {CODED} + {HEAD} (header) = {FILE} bytes; {FILE} × 8 / {HELD} = "
         f"{b3(FILE * 8 / HELD)} bits a byte")
    for name, n in REFS_EN:
        show("10.4", f"{name}: {n} bytes, {n} × 8 / {HELD} = {b3(n * 8 / HELD)} bits a byte; "
             f"the network's file is {n - FILE} bytes smaller")
    for name, d in COUNTS_EN:
        show("10.4", f"{name}: {d} binary digits = {math.ceil(d / 8)} bytes, {b3(d / HELD)} bits a byte "
             "(results/raw/ch10-referees.txt)")
    d5 = math.ceil(COUNTS_EN[-1][1] / 8)
    show("10.4", f"against the counts with 5 bytes known: {FILE} − {d5} = {FILE - d5} bytes with the "
         f"network's header; {CODED} − {d5} = {CODED - d5} on coded text alone")
    show("10.4", f"Hindi: {HI_FILE} bytes × 8 / {HI_HELD} = {b3(HI_FILE * 8 / HI_HELD)} bits a byte "
         "(results/raw/ch10-hindi.txt)")

# §10.5: two guessers on one ruler. The pencil ruler's guesser above (A), and
# a second (B) that has seen many birthdays: each 1 mark, then 12 shared out
B = [Fraction(1, 4), Fraction(5, 8), Fraction(1, 16), Fraction(1, 16)]


def s5():
    a = marks([p for _, p in GUESS], SMALL)
    b = marks(B, SMALL)
    both = [x + y for x, y in zip(a, b)]
    ta, tb, tt = sum(a), sum(b), sum(both)
    show("10.5", f"guesser B's marks: {' + '.join(map(str, b))} = {tb}")
    show("10.5", f"on one ruler: {' + '.join(f'{x}+{y}' for x, y in zip(a, b))} = "
         f"{' + '.join(map(str, both))} = {tt}")
    for (name, _), x, y, z in zip(GUESS, a, b, both):
        show("10.5", f"{name}: A alone log₂({ta}/{x}) = {b3(math.log2(ta / x))}, B alone log₂({tb}/{y}) = "
             f"{b3(math.log2(tb / y))}, both log₂({tt}/{z}) = {b3(math.log2(tt / z))} bits")
    show("10.5", f"a byte's marks on the joined ruler are at least its marks on either one, and the ruler is "
         f"about twice as long: at most log₂ 2 = 1 bit more than the better guesser")
    for name, file in (("the network alone", FILE), ("the network and the counts", MIXED)):
        show("10.5", f"{name}: {file} bytes × 8 / {HELD} = {b3(file * 8 / HELD)} bits a byte "
             "(results/raw/ch10-heldout.txt, ch10-mixed.txt)")
    show("10.5", f"Hindi, the network and the counts: {HI_MIXED} × 8 / {HI_HELD} = {b3(HI_MIXED * 8 / HI_HELD)}; "
         f"the network alone {b3(HI_FILE * 8 / HI_HELD)}")


# §10.7: what the far end must hold (results/raw/ch10-mdl.txt, ch09-english.txt)
NOVEL = 737914
LAYERS = [("embeddings", 256 * 16), ("hidden layer 1", 8 * 16 * 256 + 256),
          ("hidden layer 2", 256 * 256 + 256), ("scores", 256 * 256 + 256)]
NET_FILE, NOVEL_TZ, XZ, CTX = 674849, 141969, 215932, 182432


def s6():
    params = sum(n for _, n in LAYERS)
    show("10.7", " + ".join(f"{n:,} ({name})" for name, n in LAYERS) + f" = {params:,} parameters")
    show("10.7", f"the file: 33 bytes of header + {params:,} × 4 bytes = {33 + 4 * params:,} bytes")
    total = NET_FILE + NOVEL_TZ
    show("10.7", f"the network and the coded novel: {NET_FILE:,} + {NOVEL_TZ:,} = {total:,} bytes; "
         f"× 8 / {NOVEL:,} = {b3(total * 8 / NOVEL)} bits a byte")
    show("10.7", f"against xz's {XZ:,}: {total / XZ:.2f} times as big; chapter 6's {CTX:,}: "
         f"{total / CTX:.2f} times")
    show("10.7", f"the coded novel alone: {NOVEL_TZ:,} × 8 / {NOVEL:,} = {b3(NOVEL_TZ * 8 / NOVEL)} bits a byte")
    save = 2.196 - FILE * 8 / HELD
    show("10.7", f"each new byte like the held-out ones saves {b3(2.196)} − {b3(FILE * 8 / HELD)} = {b3(save)} "
         f"bits against xz; the network's {NET_FILE:,} bytes are {NET_FILE * 8:,} bits; "
         f"{NET_FILE * 8:,} / {b3(save)} = {NET_FILE * 8 / save / 1e6:.1f} million bytes before it pays")


# §10.8: the telegram (results/raw/ch10-telegram.txt)
def s7():
    show("10.8", f"byte 41, the D of TODAY: 1 mark of 65,517: log₂ 65,517 = {b3(math.log2(65517))} bits")
    show("10.8", f"byte 9, the second P: 62,949 marks of 65,520: log₂(65,520/62,949) = "
         f"{b3(math.log2(65520 / 62949))} bits")
    show("10.8", f"the telegram: 257 binary digits; its 261.444 bits by the chances are {261.444 - 257:.3f} more: "
         "the 1 mark each lifts the bytes the network all but ruled out")


# §10.9: the published numbers, converted (research/notes-ch10.md)
def s8():
    show("10.9", f"Chinchilla 70B, Table A5, gutenberg_pg_19: 0.548 bits a byte; a byte stored as it is "
         f"costs 8 bits, 8 / 0.548 = {8 / 0.548:.1f} times as many")
    show("10.9", f"Delétang et al., Table 1, Chinchilla 70B on enwik9: 8.3% of 8 bits = {b3(0.083 * 8)} bits a byte; "
         f"gzip's 32.3% = {b3(0.323 * 8)}")
    show("10.9", f"the adjusted rate: 70,000,000,000 parameters × 2 bytes = 140,000,000,000 bytes; "
         f"/ 1,000,000,000 = 140 = 14,000%; 14,000 + 8.3 = {14000 + 8.3:,.1f}%")
    show("10.9", f"ImageNet, the same paper: abstract 43.4%, Table 1 48.0%: {48.0 - 43.4:.1f} points apart")
    show("10.9", f"ts_zip on enwik8: 13,825,741 × 8 / 100,000,000 = {13825741 * 8 / 1e8:.3f} bits a byte; "
         f"xz 24,865,244 × 8 / 100,000,000 = {24865244 * 8 / 1e8:.3f}")
    show("10.9", f"ts_zip's model: 169,000,000 parameters × 1 byte = about {169:,} MB, "
         f"{169e6 / 13825741:.1f} times the coded enwik8")
    show("10.9", f"ts_zip at up to 1 MB a second: enwik9's 1,000 MB take at least 1,000 seconds = "
         f"{1000 / 60:.1f} minutes")
    show("10.9", f"the Hutter Prize record: 100,424,672 × 8 / 1,000,000,000 = {100424672 * 8 / 1e9:.3f} bits a byte, "
         "decompressor included")


s2()
s3()
s4()
s5()
s6()
s7()
s8()

if ANSWERS:
    print()
    print("Answers")
    show("G10.1", "the system's e^x: 134965 binary digits against 134966, both 16871 bytes coded; "
         "read back with taar's own e^x, wrong from byte 43 (results/raw/ch10-same.txt)")
    show("G10.2", f"{HELD} × 1.825 / 8 = {HELD * 1.825 / 8:.0f} bytes by the rounded 1.825 "
         f"({CHANCE_BITS} / 8 = {CHANCE_BITS / 8:.0f} by the chances' own bits); the file is {FILE}: "
         f"{FILE - round(HELD * 1.825 / 8)} more: the marks' rounding, {(MARK_BITS - CHANCE_BITS) / 8:.1f} bytes; "
         f"the {HEAD}-byte header; about {CHANCE_BITS / 8 - HELD * 1.825 / 8:.0f} from rounding 1.825; "
         f"the coder's last digits, {(DIGITS - MARK_BITS) / 8 + CODED - DIGITS / 8:.1f}")
    show("G10.3", "encode 2.42 s on 4 threads, decode 8.84 s on 1: 8.84 / 2.42 = "
         f"{8.84 / 2.42:.1f} times; the same guesses, shared among 4 threads or made one at a time "
         "(results/raw/ch10-novel.txt)")
    show("G10.4", f"{NET_FILE:,} + {NOVEL_TZ:,} = {NET_FILE + NOVEL_TZ:,} bytes, {(NET_FILE + NOVEL_TZ) / XZ:.2f} "
         f"times xz's {XZ:,}")
    small = 16 * 256 + (8 * 16 * 64 + 64) + (64 * 64 + 64) + (64 * 256 + 256)
    show("10.Y1", f"16 × 256 + (128 × 64 + 64) + (64 × 64 + 64) + (64 × 256 + 256) = {small:,} parameters; "
         f"33 + 4 × {small:,} = {33 + 4 * small:,} bytes of network")
    show("10.Y2", f"{NET_FILE:,} × 8 / (1.859 − 1.831) = {NET_FILE * 8 / 0.028:,.0f} bytes, "
         f"about {NET_FILE * 8 / 0.028 / NOVEL:.0f} novels")
    k = 1 + math.floor(Fraction(1, 4) * SHARED)
    show("ch10-1", f"1 + 1/4 × 65,280 = 1 + 16,320 = {k} marks")
    show("ch10-3", f"8.3% of 8 bits = {b3(0.083 * 8)} bits a byte")
    show("ch10-4", f"{NET_FILE:,} + {NOVEL_TZ:,} = {NET_FILE + NOVEL_TZ:,} bytes")
    show("ch10-7", f"100,424,672 × 8 / 10^9 = {b3(100424672 * 8 / 1e9)} bits a byte")
    show("ch10-10", f"(2 + 8) marks of 28: log₂(28/10) = {b3(math.log2(28 / 10))} bits")
