#!/usr/bin/env python3
"""Chapter 17, "What no model can learn, and the close": every number the
chapter works by hand, worked again by python3's own arithmetic, one line per
step, in the order the chapter shows them. A second calculator, independent of
taar's Rust: a bug in one cannot both make a number and confirm it.

    python3 code/ch17-what-no-model-can-learn/byhand.py            # the worked steps
    python3 code/ch17-what-no-model-can-learn/byhand.py --answers  # and the answers
        to the Guess first boxes, Your turn and the quiz

Standard library only; Python 3.9 or newer. A line that starts from a
measurement names its results/raw/ file; a published number names its paper
(research/notes-ch17.md has the quotations).
"""
import math
import sys

ANSWERS = "--answers" in sys.argv[1:]
LN2 = math.log(2)

# Measurements (results/raw/), copied here so each line can name its file.
TOSS_LINES, TOSS_LINE = 40000, 17          # ch17-tosses.txt: lines, bytes a line
TOSS_FLOOR = (0.064, 0.065)                # ch17-tosses.txt: after 1/64 and after all
TOSS_CTX = 5516                            # ch17-programs.txt: taar ctx, bytes
NOVEL = {41507: 2.645, 83015: 2.291, 166030: 2.077, 332061: 1.927, 664122: 1.799}  # ch17-novel.txt
NOVEL_SMALL = {10376: 3.371, 20753: 3.021}  # ch17-novel.txt, 1/64 and 1/32
FIT5 = (1.577, 372.8, 0.551)               # ch17-novel.txt: E, B, β on the five largest
FIT7 = 1.153                               # ch17-novel.txt: E on all seven
PI_DIGITS, PI_CTX, PI_XZ = 10000, 5215, 4540      # ch17-programs.txt
NOISE, NOISE_CTX, NOISE_XZ = 100000, 110703, 100064  # ch17-programs.txt
PROGRAMS = {"tosses": 294, "pi": 638, "noise": 137}  # ch17-programs.txt: bytes of Rust
BITS = (3679.650, 4405.614)                # ch17-bill.txt: the bulletins by chapter 6's model
CODED = (3681, 4406)                       # ch17-bill.txt: digits
TAAR_TOKENS = (377, 467)                   # ch17-bill.txt
CL100K = (220, 1041)                       # ch11-tiktoken.txt (tiktoken 0.14.0)
O200K = (211, 339)                         # ch11-tiktoken.txt
BULLETIN_BYTES = (799, 2593)               # ch11 bulletins
INVOICE = (1840, 8710)                     # rupees, October (chapter 1)
OCTOBER_HI_BYTES = 616000                  # chapter 8: the October Hindi file
TELEGRAM_CL100K = 19                       # ch11-tiktoken.txt
HINDI_FIT5 = 0.902                         # ch17-hindi.txt

# Published (research/notes-ch17.md)
CHIN_E, CHIN_A, CHIN_B, CHIN_ALPHA, CHIN_BETA = 1.69, 406.4, 410.7, 0.34, 0.28  # Hoffmann 2022, Eq. 10
BES_E = 1.8172                              # Besiroglu 2024, Eq. 3
KAPLAN_LSTAR = 1.7                          # Kaplan 2020, Eq. 6.8

RATE = 35.22                                # rupees for 1,000 tokens, §17.5


def show(section, text):
    print(f"§{section} {text}")


def f3(x):
    return f"{x:.3f}"


def rupees(tokens):
    return tokens * RATE / 1000


# §17.1 a season of tosses
show("17.1", f"one toss a line, HOME or AWAY, each half the time: log₂ 2 = 1 bit a line")
show("17.1", f"a line is {TOSS_LINE} bytes: 1 / {TOSS_LINE} = {1 / TOSS_LINE:.4f} bits a byte, the text's own floor")
reserve = math.log2(65536 / 65280)
show("17.1", f"chapter 6's coder keeps 1 mark of 65,536 for each of 256 bytes: a sure byte gets at most "
     f"65,280 marks, log₂(65,536 / 65,280) = {reserve:.5f} bits")
line = 16 * reserve + math.log2(65536 / 32640)
show("17.1", f"a line: 16 sure bytes × {reserve:.5f} + the toss, log₂(65,536 / 32,640) = "
     f"{math.log2(65536 / 32640):.4f}: {line:.4f} bits; / 17 = {line / 17:.4f} bits a byte "
     f"(taar: {TOSS_FLOOR[0]} to {TOSS_FLOOR[1]}, ch17-tosses.txt)")
show("17.1", f"{TOSS_LINES:,} tosses × 1 bit = {TOSS_LINES:,} bits = {TOSS_LINES // 8:,} bytes at the least; "
     f"taar ctx wrote {TOSS_CTX:,} (ch17-programs.txt)")



def splitmix64(seed):
    """Chapter 9's random number maker, again in python3 (Steele, Lea and Flood, 2014)."""
    m = (1 << 64) - 1
    while True:
        seed = (seed + 0x9E3779B97F4A7C15) & m
        z = seed
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & m
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & m
        yield z ^ (z >> 31)


draws = splitmix64(20130714)
home = [next(draws) >> 63 == 1 for _ in range(TOSS_LINES)]
held = home[36000:]
show("17.1", f"the same 40,000 tosses drawn again in python3: {sum(home):,} HOME; held-out tenth {sum(held):,} HOME "
     f"of {len(held):,} ({sum(held) / len(held):.3f}); the first 562 lines {sum(home[:562]) / 562:.3f}; "
     f"all 36,000 {sum(home[:36000]) / 36000:.3f}")

# §17.2 the novel's curve, by hand at β = 0.5
unit = 41507
pts = [(41507, NOVEL[41507]), (166030, NOVEL[166030]), (664122, NOVEL[664122])]
xs = [1 / math.sqrt(k) for k in (1, 4, 16)]   # 166,030 and 664,122 are 4 and 16 units, to a few bytes
show("17.2", f"sizes in units of 1/16 = {unit:,} bytes: 1, 4, 16; x = 1/√D: "
     + ", ".join(f"{x:g}" for x in xs))
slope = (pts[0][1] - pts[2][1]) / (xs[0] - xs[2])
e_hand = pts[2][1] - slope * xs[2]
falls = [3.371, 3.021, 2.645, 2.291, 2.077, 1.927, 1.799]
show("17.2", "each doubling: " + ", ".join(f3(x - y) for x, y in zip(falls, falls[1:])) + " bits a byte less")
show("17.2", "the curve on five sizes against the points: 2.641/2.645, 2.303/2.291, 2.072/2.077, 1.915/1.927, "
     "1.808/1.799: the largest miss 0.012 (ch17-novel.txt)")
show("17.2", f"the line through the ends: slope ({pts[0][1]} − {pts[2][1]}) / (1 − 0.25) = {f3(slope)}; "
     f"at x = 0: {pts[2][1]} − {f3(slope)} × 0.25 = {f3(e_hand)} bits a byte")
mid = e_hand + slope * 0.5
show("17.2", f"the middle point: {f3(e_hand)} + {f3(slope)} × 0.5 = {f3(mid)}, measured {pts[1][1]}: "
     f"a miss of {f3(mid - pts[1][1])}")


def line_fit(xs, ys):
    n = len(xs)
    mx, my = sum(xs) / n, sum(ys) / n
    b = sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / sum((x - mx) ** 2 for x in xs)
    e = my - b * mx
    miss = sum((e + b * x - y) ** 2 for x, y in zip(xs, ys))
    return e, b, miss


ys = [y for _, y in pts]
e_ls, b_ls, miss_ls = line_fit(xs, ys)
show("17.2", f"least squares on the same three points: E = {f3(e_ls)}, slope {f3(b_ls)}, "
     f"misses squared and added {miss_ls:.6f}")
# the computer's search over β, on the five largest sizes
best = None
for i in range(1, 2001):
    beta = i / 1000
    d = sorted(NOVEL)
    e, b, miss = line_fit([x ** -beta for x in d], [NOVEL[x] for x in d])
    if best is None or miss < best[3]:
        best = (beta, e, b, miss)
show("17.2", f"every β from 0.001 to 2 on the five largest sizes: β = {best[0]:.3f}, E = {f3(best[1])}, "
     f"B = {best[2]:.1f} (taar: β = {FIT5[2]}, E = {FIT5[0]}, B = {FIT5[1]}, ch17-novel.txt)")
allp = {**NOVEL_SMALL, **NOVEL}
best7 = None
for i in range(1, 2001):
    beta = i / 1000
    d = sorted(allp)
    e, b, miss = line_fit([x ** -beta for x in d], [allp[x] for x in d])
    if best7 is None or miss < best7[3]:
        best7 = (beta, e, b, miss)
show("17.2", f"all seven sizes: β = {best7[0]:.3f}, E = {f3(best7[1])} (taar: {FIT7})")

# §17.3 the published floors
CHIN_N, CHIN_D = 70e9, 1.4e12               # Hoffmann 2022, Table 1: 70 Billion parameters, 1.4 Trillion tokens
NOVEL_READ = 664122                         # ch17-novel.txt: the most chapter 6's model read
NET9 = 168704                               # chapter 9's network, parameters (ch09 §9.4)
show("17.3", f"more text: 1.4 trillion tokens / {NOVEL_READ:,} bytes = {CHIN_D / NOVEL_READ:,.0f}, "
     f"about {CHIN_D / NOVEL_READ / 1e6:.1f} million (and a token holds more than one byte)")
show("17.3", f"a larger model: 70 billion / {NET9:,} parameters = {CHIN_N / NET9:,.0f}, "
     f"about {round(CHIN_N / NET9, -3):,.0f}")
show("17.3", f"Chinchilla's E = {CHIN_E} nats a token: / ln 2 = {CHIN_E} / {LN2:.4f} = {CHIN_E / LN2:.3f} bits a token")
n, d = 70e9, 1.4e12
pn, pd = CHIN_A / n ** CHIN_ALPHA, CHIN_B / d ** CHIN_BETA
show("17.3", f"with a calculator: 70 billion ^ {CHIN_ALPHA} = {n ** CHIN_ALPHA:,.0f}, {CHIN_A} / that = {pn:.3f}; "
     f"1.4 trillion ^ {CHIN_BETA} = {d ** CHIN_BETA:,.0f}, {CHIN_B} / that = {pd:.3f}")
show("17.3", f"Chinchilla itself, N = 70 billion, D = 1.4 trillion tokens: {CHIN_E} + {pn:.3f} + {pd:.3f} = "
     f"{CHIN_E + pn + pd:.3f} nats = {(CHIN_E + pn + pd) / LN2:.3f} bits a token")
show("17.3", f"the floor's share of that loss: {CHIN_E} / {CHIN_E + pn + pd:.3f} = {CHIN_E / (CHIN_E + pn + pd):.3f}")
show("17.3", f"Besiroglu's refit E = {BES_E} nats = {BES_E / LN2:.3f} bits a token; "
     f"{BES_E} − {CHIN_E} = {BES_E - CHIN_E:.3f} nats")
show("17.3", f"Kaplan's L* ≈ {KAPLAN_LSTAR} nats a token = {KAPLAN_LSTAR / LN2:.3f} bits a token")

# §17.4 short programs, long texts
show("17.4", f"π: each digit one of 10, log₂ 10 = {math.log2(10):.4f} bits; {PI_DIGITS:,} digits × "
     f"{math.log2(10):.4f} = {PI_DIGITS * math.log2(10):,.0f} bits = {PI_DIGITS * math.log2(10) / 8:,.0f} bytes; "
     f"taar ctx {PI_CTX:,}, xz {PI_XZ:,} (ch17-programs.txt)")
show("17.4", f"π: ctx {PI_CTX * 8 / PI_DIGITS:.3f} bits a digit, xz {PI_XZ * 8 / PI_DIGITS:.3f}; "
     f"the program {PROGRAMS['pi']} bytes, {PI_DIGITS / PROGRAMS['pi']:.1f} times shorter than the digits")
show("17.4", f"noise: {NOISE:,} bytes; xz {NOISE_XZ:,} (+{NOISE_XZ - NOISE}), taar ctx {NOISE_CTX:,} "
     f"(+{NOISE_CTX - NOISE:,}); the program {PROGRAMS['noise']} bytes and an 8-digit seed")
show("17.4", f"tosses: 680,000 bytes; the program {PROGRAMS['tosses']} bytes and the seed; "
     f"ctx {TOSS_CTX:,} bytes, {TOSS_CTX / PROGRAMS['tosses']:.1f} times the program")

# §17.5 the bill, end to end
bpt = BULLETIN_BYTES[1] / CL100K[1]
oct_tokens = OCTOBER_HI_BYTES / bpt
rate = INVOICE[1] / oct_tokens * 1000
show("17.5", f"cl100k_base on the Hindi bulletin: {BULLETIN_BYTES[1]:,} / {CL100K[1]:,} = {bpt:.3f} bytes a token")
show("17.5", f"October's Hindi file: {OCTOBER_HI_BYTES:,} / {bpt:.3f} = {oct_tokens:,.0f} tokens; "
     f"₹{INVOICE[1]:,} / {oct_tokens:,.0f} × 1,000 = ₹{rate:.2f} for 1,000 tokens")
en_tokens = INVOICE[0] / RATE * 1000
show("17.5", f"the English line at that rate: ₹{INVOICE[0]:,} / ₹{RATE} × 1,000 = {en_tokens:,.0f} tokens = "
     f"{en_tokens / CL100K[0]:.1f} bulletins of {CL100K[0]}; Hindi {OCTOBER_HI_BYTES:,} / {BULLETIN_BYTES[1]:,} = "
     f"{OCTOBER_HI_BYTES / BULLETIN_BYTES[1]:.1f} bulletins")
for name, toks in (("cl100k_base", CL100K), ("o200k_base", O200K), ("taar", TAAR_TOKENS)):
    show("17.5", f"{name}: {toks[0]} tokens = ₹{rupees(toks[0]):.2f}, {toks[1]:,} tokens = ₹{rupees(toks[1]):.2f}; "
         f"Hindi / English {toks[1] / toks[0]:.2f}")
for i, lang in enumerate(("English", "Hindi")):
    show("17.5", f"{lang}: {f3(BITS[i])} bits; cl100k_base {BITS[i] / CL100K[i]:.1f} bits a token, "
         f"₹{rupees(CL100K[i]) / BITS[i] * 1000:.2f} for 1,000 bits of news; "
         f"taar {BITS[i] / TAAR_TOKENS[i]:.3f} bits a token")
per_bit = rupees(CL100K[0]) / BITS[0]
show("17.5", f"the Hindi news at the English rupees a bit: ₹{per_bit * 1000:.4f} / 1,000 × {f3(BITS[1])} = "
     f"₹{per_bit * BITS[1]:.2f}; the rest of ₹{rupees(CL100K[1]):.2f}: ₹{round(rupees(CL100K[1]), 2) - per_bit * BITS[1]:.2f}")
today = round(rupees(CL100K[0]), 2) + round(rupees(CL100K[1]), 2)
o200 = round(rupees(O200K[0]), 2) + round(rupees(O200K[1]), 2)
show("17.5", f"the budget line, both languages, at today's cutting: 237 × (₹{rupees(CL100K[0]):.2f} + "
     f"₹{rupees(CL100K[1]):.2f}) = 237 × ₹{today:.2f} = ₹{237 * today:,.0f} a month "
     f"(October's invoice: ₹{INVOICE[0]:,} + ₹{INVOICE[1]:,} = ₹{sum(INVOICE):,})")
show("17.5", f"cut like o200k_base at the same rate: 237 × (₹{rupees(O200K[0]):.2f} + ₹{rupees(O200K[1]):.2f}) = "
     f"237 × ₹{o200:.2f} = ₹{237 * o200:,.0f} a month")
for i, lang in enumerate(("English", "Hindi")):
    blocks = math.ceil(CODED[i] / 4)
    show("17.5", f"{lang}: {CODED[i]:,} digits coded, {blocks:,} blocks of 4, × 7 = {blocks * 7:,} digits = "
         f"{math.ceil(blocks * 7 / 8):,} bytes; coded alone {math.ceil(CODED[i] / 8)} bytes")

# §17.6 the telegram, received: walking back, one model (chapter 6's in capitals, ch06-telegram.txt)
TG_BITS, TG_BYTES = 208.069, 63
bpt_tg = TG_BITS / TELEGRAM_CL100K
show("17.6", f"perplexity a byte, chapter 8's rule on chapter 6's bits: 2^({TG_BITS} / {TG_BYTES}) = "
     f"{2 ** (TG_BITS / TG_BYTES):.2f} (chapter 8's 10.02 is 2^(209.478 / 63) = {2 ** (209.478 / 63):.2f})")
show("17.6", f"the walk: {TG_BITS} bits / {TELEGRAM_CL100K} cl100k_base tokens = {bpt_tg:.3f} bits a token "
     f"× {LN2:.4f} = {bpt_tg * LN2:.3f} nats a token")
show("17.6", f"back: {bpt_tg * LN2:.3f} / {LN2:.4f} = {bpt_tg:.3f} bits a token; bytes a token {TG_BYTES} / "
     f"{TELEGRAM_CL100K} = {TG_BYTES / TELEGRAM_CL100K:.3f}; {bpt_tg:.3f} / {TG_BYTES / TELEGRAM_CL100K:.3f} = "
     f"{TG_BITS / TG_BYTES:.3f} bits a byte")
show("17.6", f"perplexity a byte 2^{TG_BITS / TG_BYTES:.3f} = {2 ** (TG_BITS / TG_BYTES):.2f}; "
     f"{TG_BITS / TG_BYTES:.3f} × {TG_BYTES} = {TG_BITS / TG_BYTES * TG_BYTES:.3f} bits")
show("17.6", f"Chinchilla's curve: {CHIN_E + CHIN_A / CHIN_N ** CHIN_ALPHA + CHIN_B / CHIN_D ** CHIN_BETA:.3f} nats "
     f"a token = {(CHIN_E + CHIN_A / CHIN_N ** CHIN_ALPHA + CHIN_B / CHIN_D ** CHIN_BETA) / LN2:.3f} bits a token")
show("17.6", f"the telegram by the capitals network: 261.444 bits / 63 bytes = {261.444 / 63:.3f} bits a byte; "
     f"/ 12 words = {261.444 / 12:.2f} bits a word")
show("17.6", f"by chapter 6's counts in capitals: 208.069 bits × {LN2:.4f} = {208.069 * LN2:.2f} nats; "
     f"the 1, the 5 and the space after: 16.000 + 3.664 + 7.687 = {16 + 3.664 + 7.687:.3f} bits")
show("17.6", f"the counter: ₹25 / 19 words = ₹{25 / 19:.3f} a word; ₹25 / 208.069 bits = ₹{25 / 208.069:.3f} a bit")
show("17.6", f"cut by cl100k_base, the 63 bytes of text (no address), {TELEGRAM_CL100K} tokens × ₹{RATE} / 1,000 = ₹{rupees(TELEGRAM_CL100K):.2f}; "
     f"₹25 / ₹{rupees(TELEGRAM_CL100K):.2f} = {25 / rupees(TELEGRAM_CL100K):.0f} times")

if ANSWERS:
    print("-- answers --")
    show("G17.1", f"the tosses: {TOSS_FLOOR[0]} after 1/64 of the text, {TOSS_FLOOR[1]} after all of it: "
         f"it stays (ch17-tosses.txt)")
    show("G17.2", f"the fit on five sizes says E = {FIT5[0]}; on seven, {FIT7}: the points move the floor "
         f"(ch17-novel.txt)")
    show("G17.3", f"the noise: xz {NOISE_XZ:,} bytes and taar ctx {NOISE_CTX:,}, both more than {NOISE:,}: "
         f"it does not shrink (ch17-programs.txt)")
    show("G17.4", f"cl100k_base: Hindi ₹{rupees(CL100K[1]):.2f}, English ₹{rupees(CL100K[0]):.2f}: "
         f"{CL100K[1] / CL100K[0]:.2f} times; the bits {BITS[1] / BITS[0]:.3f} times")
    # Your turn 1: nats to bits, the published floors
    show("17.Y1", f"Kaplan {KAPLAN_LSTAR} nats = {KAPLAN_LSTAR / LN2:.3f} bits; Chinchilla {CHIN_E} = "
         f"{CHIN_E / LN2:.3f}; Besiroglu {BES_E} = {BES_E / LN2:.3f}; the spread "
         f"{BES_E / LN2 - CHIN_E / LN2:.3f} bits a token")
    # Your turn 2: the Hindi novel's floor
    show("17.Y2", f"hindi.txt: E = {HINDI_FIT5} bits a byte on five sizes, below chapter 9's Hindi network "
         f"(0.975) and the counts' best (1.070) (ch17-hindi.txt)")
    # Your turn 3: twice the digits of π
    show("17.Y3", f"20,000 digits × {math.log2(10):.4f} bits / 8 = {20000 * math.log2(10) / 8:,.0f} bytes at least "
         f"for a model that does not know π; the program stays {PROGRAMS['pi']} bytes (ch17-yourturn.txt)")
    # quiz
    show("quiz", f"a toss line of 17 bytes, 1 bit a line: {1 / 17:.4f} bits a byte")
    show("quiz", f"E = 1.69 nats: {CHIN_E / LN2:.2f} bits a token")
    show("quiz", f"a coin that lands HOME 3 times in 4: H = 3/4 × log₂(4/3) + 1/4 × 2 = "
         f"{0.75 * math.log2(4 / 3) + 0.25 * 2:.3f} bits a toss")
    show("quiz", f"1,041 tokens at ₹{RATE} for 1,000: ₹{rupees(1041):.2f}")
    show("quiz", f"Hamming(7,4) on 3,681 digits: {math.ceil(3681 / 4)} blocks × 7 = {math.ceil(3681 / 4) * 7} digits")
