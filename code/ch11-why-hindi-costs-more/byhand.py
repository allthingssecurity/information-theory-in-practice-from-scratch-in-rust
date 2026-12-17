#!/usr/bin/env python3
"""Chapter 11, "Why Hindi costs more": every number the chapter works by hand,
worked again by python3's own arithmetic, one line per step, in the order the
chapter shows them. A second calculator, independent of taar's Rust: a bug in
one cannot both make a number and confirm it.

    python3 code/ch11-why-hindi-costs-more/byhand.py            # the worked steps
    python3 code/ch11-why-hindi-costs-more/byhand.py --answers  # and the answers
        to the Guess first boxes, Your turn, the quiz and the Part 4 review

Standard library only; Python 3.9 or newer. A line that starts from a
measurement names its results/raw/ file.
"""
import math
import sys
from collections import Counter

ANSWERS = "--answers" in sys.argv[1:]

# Measurements (results/raw/), copied here so each line can name its file.
# ch11-english-only.txt: 4,000 merges learned from the novel's first 90%
EN_HELD = (73792, 72760, 12893, 17263)     # bytes, characters, words, tokens
HI_HELD_EN_ONLY = (110688, 43402, 8850, 109947)
TRAIN_EN, TRAIN_HI = 664122, 996191        # the first 90% of each novel
# ch11-bigger.txt: 11,440 merges, Hindi held-out tokens
HI_HELD_BIGGER = 109944
VOCAB = 4256
# ch11-both.txt: 4,000 merges learned from both novels' first 90%
EN_HELD_BOTH = 19278
HI_HELD_BOTH = 14221
# ch11-tiktoken.txt (tiktoken 0.14.0): the held-out texts
CL_EN_HELD, CL_HI_HELD = 17302, 43503
O2_EN_HELD, O2_HI_HELD = 17211, 15086
# ch11-bulletins.txt: the bulletin pair (written for the book)
B_EN = (799, 799, 141)                     # bytes, characters, words
B_HI = (2593, 1021, 206)
B_TOKENS = {                               # English, Hindi
    "taar, English only": (351, 2590),
    "taar, both novels": (377, 467),
    "cl100k_base": (220, 1041),
    "o200k_base": (211, 339),
}
# ch11-bulletin-bits.txt: chapter 6's model, 4 bytes known, each novel read,
# then fixed (chapter 8's taar ppl)
B_BITS_EN, B_BITS_HI = 3679.650, 4405.614
# the invoice (chapter 1, the story's numbers)
BILL_EN, BILL_HI = 1840, 8710
# chapter 2: order-0 bits a character (results/raw/ch02-english-chars.txt,
# ch02-hindi-chars.txt)
H0_EN_CHAR, H0_HI_CHAR = 4.475, 4.893
# ch11-gzip.txt: the held-out English tail compressed alone
GZIP_EN_TAIL = 28165
# the telegram (ch11-telegram.txt)
TG_EN_BYTES, TG_HI_BYTES, TG_HI_CHARS = 63, 157, 61
TG_TOKENS = {
    "taar, English only": (62, 156),
    "taar, both novels": (63, 29),
    "cl100k_base": (19, 68),
    "o200k_base": (18, 27),
}
TELEGRAM = "MANY HAPPY RETURNS OF THE DAY STOP 15 TODAY STOP BLESSINGS DADU"
# Published (research/notes-ch11.md)
GPT4O_HI, GPT4O_EN = (90, 31), (27, 24)    # OpenAI, "Hello GPT-4o", May 2024
FLORES_DEV_CL = (25801, 123680)            # ch11-flores.txt, English / Hindi
PETROV_CL100K = 4.79


def b3(x):
    return f"{x:.3f}"


def show(section, text):
    print(f"§{section} {text}")


def word_pieces(t):
    """Chapter 8's words: a word and the spaces after it."""
    out, start, word = [], 0, False
    for i in range(1, len(t)):
        gap = t[i - 1].isspace()
        word = word or not gap
        if word and gap and not t[i].isspace():
            out.append(t[start:i])
            start = i
    if start < len(t):
        out.append(t[start:])
    return out


def pairs_of(words):
    c = Counter()
    for w in words:
        for a, b in zip(w, w[1:]):
            c[(a, b)] += 1
    return c


def merge(words, pair):
    out = []
    for w in words:
        n, i = [], 0
        while i < len(w):
            if i + 1 < len(w) and (w[i], w[i + 1]) == pair:
                n.append(w[i] + w[i + 1])
                i += 2
            else:
                n.append(w[i])
                i += 1
        out.append(n)
    return out


def name(p):
    return "".join(p).replace(" ", "_")


def learn_by_hand(text):
    """BPE as taar learns it, small enough to print every step: each step's
    pair counts (commonest first; a tie goes to the smaller numbers), the
    merge, and the words after it."""
    ids = {}
    num = lambda piece: ids.get(piece, ord(piece) if len(piece) == 1 else None)
    words = [list(w) for w in word_pieces(text)]
    steps = []
    while True:
        c = pairs_of(words)
        ranked = sorted(c.items(), key=lambda kv: (-kv[1], num(kv[0][0]), num(kv[0][1])))
        if not ranked or ranked[0][1] < 2:
            steps.append((ranked, None, words))
            return steps
        best = ranked[0][0]
        ids[best[0] + best[1]] = 256 + len(ids)
        words = merge(words, best)
        steps.append((ranked, best, words))


def s1():
    show("11.1", "Rule 49: a word of up to 15 letters is one word; BLESSINGS has "
         f"{len('BLESSINGS')} letters, one word; 20 letters: 15 + 5, two words")
    show("11.1", f"Rule 52: figures five to a word: 15 is one word, 123456 is 5 + 1, "
         f"{-(-len('123456') // 5)} words")
    g = "जन्मदिन की बहुत-बहुत शुभकामनाएँ"
    show("11.1", f"the telegram: {len(TELEGRAM.split())} words, the longest "
         f"{max(len(w) for w in TELEGRAM.split())} letters")
    show("11.1", f"{g}: {len(g.split())} words by the spaces, "
         f"{len(g.replace('-', ' ').split())} with Rule 53's hyphen; the longest "
         f"{max(len(w) for w in g.replace('-', ' ').split())} characters")


def s2():
    text = "TO TOP STOP STOP"
    show("11.2", f"{text!r}: {len(text)} bytes, the words "
         + ", ".join(repr(name(w)) for w in word_pieces(text)))
    steps = learn_by_hand(text)
    for i, (ranked, best, words) in enumerate(steps, 1):
        listed = ", ".join(f"{name(p)} {n}" for p, n in ranked)
        if best is None:
            show("11.2", f"pairs now: {listed}: none comes twice, stop")
            break
        ties = [name(p) for p, n in ranked[1:] if n == ranked[0][1]]
        tie = f" (a tie with {', '.join(ties)}: the smaller numbers win)" if ties else ""
        show("11.2", f"merge {i}: pairs {listed}; {name(best)} comes "
             f"{ranked[0][1]} times{tie}")
        show("11.2", "  the words: " + "  ".join("|".join(
            x.replace(" ", "_") for x in w) for w in words))
    merges = len(steps) - 1
    toks = sum(len(w) for w in steps[-1][2])
    show("11.2", f"{len(text)} bytes became {toks} tokens, {b3(len(text) / toks)} bytes "
         f"a token; vocabulary 256 + {merges} = {256 + merges}")
    show("11.2", "TO is piece 256, TOP 257, STOP 258; S then TOP is (83, 257), TOP "
         "then a space (257, 32): 83 < 257, so S then TOP wins the tie")
    t = "तार"
    b = list(t.encode())
    show("11.2", f"तार: {len(t)} characters, {len(b)} bytes: {b}")
    c = Counter(zip(b, b[1:]))
    top = c.most_common(1)[0]
    show("11.2", f"its pairs: (224, 164) comes {c[(224, 164)]} times, every other pair "
         f"once: merge 224 164 first; 9 bytes become {len(b) - c[(224, 164)]} tokens")


def s4():
    n, c, w, k = EN_HELD
    show("11.4", f"English held-out, English-only tokenizer: {c} / {k} = {b3(c / k)} "
         f"characters a token, {n} / {k} = {b3(n / k)} bytes a token, {k} / {w} = "
         f"{b3(k / w)} tokens a word (results/raw/ch11-english-only.txt)")
    hn, hc, hw, hk = HI_HELD_EN_ONLY
    show("11.4", f"Hindi held-out, the same tokenizer: {hc} / {hk} = {b3(hc / hk)} "
         f"characters a token, {hn} / {hk} = {b3(hn / hk)} bytes a token, {hk} / {hw} = "
         f"{b3(hk / hw)} tokens a word")
    bits = math.log2(VOCAB)
    show("11.4", f"a token's number among {VOCAB:,}: 2^12 = {2 ** 12:,} < {VOCAB:,} < "
         f"{2 ** 13:,} = 2^13; log₂ {VOCAB:,} = {b3(bits)} bits")
    show("11.4", f"as a code, English held-out: {k:,} × {b3(bits)} = {k * bits:,.0f} bits, "
         f"/ {n:,} bytes = {b3(k * bits / n)} bits a byte")
    show("11.4", f"as a code, Hindi held-out: {hk:,} × {b3(bits)} / {hn:,} = "
         f"{b3(hk * bits / hn)} bits a byte, more than 8")
    show("11.4", f"16,000 merges asked, 11,440 learned: Hindi {hk:,} − {HI_HELD_BIGGER:,} = "
         f"{hk - HI_HELD_BIGGER} tokens fewer (results/raw/ch11-bigger.txt)")


def s5():
    n, c, w, k = EN_HELD
    hn, hc, hw, hk = HI_HELD_EN_ONLY
    show("11.5", f"the training text: Hindi {TRAIN_HI:,} / ({TRAIN_EN:,} + {TRAIN_HI:,}) = "
         f"{100 * TRAIN_HI / (TRAIN_EN + TRAIN_HI):.0f}% of the bytes")
    show("11.5", f"both novels: English {c} / {EN_HELD_BOTH} = {b3(c / EN_HELD_BOTH)} "
         f"characters a token, Hindi {hc} / {HI_HELD_BOTH} = {b3(hc / HI_HELD_BOTH)} "
         "(results/raw/ch11-both.txt)")
    bits = math.log2(VOCAB)
    show("11.5", f"gzip -9 on the English held-out text alone: {GZIP_EN_TAIL:,} × 8 / {n:,} = "
         f"{b3(GZIP_EN_TAIL * 8 / n)} bits a byte (results/raw/ch11-gzip.txt)")
    show("11.5", f"the merge list: 4,000 merges × 2 numbers = 8,000 numbers; each below "
         f"8,192 = 2^13, so 13 binary digits: {4000 * 2 * 13:,} binary digits = "
         f"{4000 * 2 * 13 // 8:,} bytes")
    show("11.5", f"the English-only tokens: {k * bits:,.0f} bits = {k * bits / 8:,.0f} bytes; "
         f"with the list {(k * bits + 104000) / 8:,.0f} bytes, against gzip's {GZIP_EN_TAIL:,}")


def s6():
    n, c, w, _ = EN_HELD
    hn, hc, hw, _ = HI_HELD_EN_ONLY
    show("11.6", f"cl100k_base, held-out: English {c} / {CL_EN_HELD} = "
         f"{b3(c / CL_EN_HELD)} characters a token, Hindi {hc} / {CL_HI_HELD} = "
         f"{b3(hc / CL_HI_HELD)}; Hindi fertility {CL_HI_HELD} / {hw} = "
         f"{b3(CL_HI_HELD / hw)}, English {CL_EN_HELD} / {w} = {b3(CL_EN_HELD / w)} "
         "(results/raw/ch11-tiktoken.txt)")
    show("11.6", f"o200k_base, held-out: English {c} / {O2_EN_HELD} = {b3(c / O2_EN_HELD)}, "
         f"Hindi {hc} / {O2_HI_HELD} = {b3(hc / O2_HI_HELD)} characters a token")
    show("11.6", f"GPT-4o's page: Hindi {GPT4O_HI[0]} / {GPT4O_HI[1]} = "
         f"{GPT4O_HI[0] / GPT4O_HI[1]:.1f} times fewer; English {GPT4O_EN[0]} / "
         f"{GPT4O_EN[1]} = {GPT4O_EN[0] / GPT4O_EN[1]:.1f}")
    show("11.6", f"FLORES-200 dev, cl100k_base: {FLORES_DEV_CL[1]:,} / {FLORES_DEV_CL[0]:,} = "
         f"{b3(FLORES_DEV_CL[1] / FLORES_DEV_CL[0])} (Petrov et al.: {PETROV_CL100K}; "
         "results/raw/ch11-flores.txt)")
    ta = "ता"
    show("11.6", f"the grapheme ता: {len(ta)} characters, {len(ta.encode())} bytes")


def s7():
    (en_n, en_c, en_w), (hi_n, hi_c, hi_w) = B_EN, B_HI
    e, h = B_TOKENS["cl100k_base"]
    show("11.7", f"the 7 a.m. bulletin, cl100k_base: {h:,} / {e} = {b3(h / e)} "
         "(results/raw/ch11-tiktoken.txt)")
    show("11.7", f"at ₹2 for 1,000 tokens: English {e} × 2 / 1,000 = ₹{e * 2 / 1000:.2f}, "
         f"Hindi {h:,} × 2 / 1,000 = ₹{h * 2 / 1000:.2f}; ₹{h * 2 / 1000:.2f} / "
         f"₹{e * 2 / 1000:.2f} = {round(h * 2 / 1000, 2) / round(e * 2 / 1000, 2):.2f}")
    show("11.7", f"two messages: A, 8 characters, one token every 4: {8 // 4} tokens; B, 10 "
         f"characters, one token each: 10 tokens; 10 / 2 = {10 // 2}; 10 / 8 = {10 / 8} times "
         f"as long, 4 times as finely: {10 / 8} × 4 = {10 / 8 * 4:g}")
    show("11.7", f"characters a token, English {en_c} / {e} = {b3(en_c / e)}; upside down, "
         f"{e} / {en_c} = {b3(e / en_c)} tokens a character")
    show("11.7", f"characters: Hindi {hi_c:,} / English {en_c} = {b3(hi_c / en_c)}")
    te, th = e / en_c, h / hi_c
    show("11.7", f"tokens a character: English {e} / {en_c} = {b3(te)}, Hindi "
         f"{h:,} / {hi_c:,} = {b3(th)}; Hindi over English {b3(th / te)}")
    show("11.7", f"characters × tokens a character: {b3(hi_c / en_c)} × {b3(th / te)} = "
         f"{b3((hi_c / en_c) * (th / te))}")
    for k, (te_, th_) in B_TOKENS.items():
        show("11.7", f"{k}: Hindi {th_:,} / English {te_} = {th_ / te_:.2f} times "
             "(results/raw/ch11-tiktoken.txt, ch11-bulletins.txt)")
    show("11.7", f"the invoice: ₹{BILL_HI:,} / ₹{BILL_EN:,} = {b3(BILL_HI / BILL_EN)}")


def s8():
    for k, (e, h) in TG_TOKENS.items():
        show("11.8", f"the telegram, {k}: English {e} tokens for {TG_EN_BYTES} bytes, "
             f"Hindi {h} tokens for {TG_HI_CHARS} characters ({TG_HI_BYTES} bytes) "
             "(results/raw/ch11-telegram.txt, ch11-tiktoken.txt)")
    e, h = TG_TOKENS["cl100k_base"]
    show("11.8", f"cl100k_base, Hindi over English: {h} / {e} = {h / e:.2f}")


def s9():
    (en_n, en_c, _), (hi_n, hi_c, _) = B_EN, B_HI
    show("11.9", f"the bulletin's bits, Hindi over English: {B_BITS_HI} / {B_BITS_EN} = "
         f"{b3(B_BITS_HI / B_BITS_EN)}; the characters {b3(hi_c / en_c)} "
         "(results/raw/ch11-bulletin-bits.txt)")
    show("11.9", f"bits a character: English {B_BITS_EN} / {en_c} = {b3(B_BITS_EN / en_c)}, "
         f"Hindi {B_BITS_HI} / {hi_c:,} = {b3(B_BITS_HI / hi_c)}")
    e, h = B_TOKENS["cl100k_base"]
    be, bh = B_BITS_EN / e, B_BITS_HI / h
    show("11.9", f"bits a token, cl100k_base: English {B_BITS_EN} / {e} = {be:.2f}, "
         f"Hindi {B_BITS_HI} / {h:,} = {bh:.2f}; {be:.2f} / {bh:.2f} = {be / bh:.2f} times")
    show("11.9", f"{b3(B_BITS_HI / B_BITS_EN)} times the bits × {be / bh:.2f} = "
         f"{B_BITS_HI / B_BITS_EN * be / bh:.2f} times the tokens")


def answers():
    print("-- answers --")
    n, c, w, k = HI_HELD_EN_ONLY
    show("G11.1", f"far fewer than one: {b3(c / k)} characters a token, "
         f"{b3(n / k)} bytes a token (results/raw/ch11-english-only.txt)")
    show("G11.2", "unchanged: 0.395 characters a token at 250, 4,000 and 11,440 "
         "merges (results/raw/ch11-english-only.txt)")
    e, h = B_TOKENS["cl100k_base"]
    show("G11.3", f"{h:,} / {e} = {b3(h / e)}, the invoice's 4.73; the bytes alone "
         f"would give {b3(B_HI[0] / B_EN[0])} (results/raw/ch11-tiktoken.txt)")
    # Your turn
    text = "SEND MONEY SEND MONEY SEND"
    steps = learn_by_hand(text)
    for i, (ranked, best, words) in enumerate(steps, 1):
        if best is None:
            break
        show("11.Y1", f"merge {i}: {name(best)}, {ranked[0][1]} times; the words "
             + "  ".join("|".join(x.replace(" ", "_") for x in w) for w in words))
    toks = sum(len(w) for w in steps[-1][2])
    show("11.Y1", f"{len(steps) - 1} merges; {len(text)} bytes became {toks} tokens")
    oe, oh = B_TOKENS["o200k_base"]
    e, h = B_TOKENS["cl100k_base"]
    en_line, hi_line = BILL_EN * oe / e, BILL_HI * oh / h
    show("11.Y2", f"English ₹{BILL_EN:,} × {oe} / {e} = ₹{en_line:,.0f}; Hindi ₹{BILL_HI:,} × "
         f"{oh} / {h:,} = ₹{hi_line:,.0f}; ₹{hi_line:,.0f} / ₹{en_line:,.0f} = "
         f"{hi_line / en_line:.2f} times (= {oh} / {oe})")
    show("11.Y2", f"tokens a character, o200k_base: English {oe} / {B_EN[1]} = "
         f"{b3(oe / B_EN[1])}, Hindi {oh} / {B_HI[1]:,} = {b3(oh / B_HI[1])}; "
         f"{b3(oh / B_HI[1])} / {b3(oe / B_EN[1])} = "
         f"{(oh / B_HI[1]) / (oe / B_EN[1]):.2f}, × {b3(B_HI[1] / B_EN[1])} = "
         f"{(oh / B_HI[1]) / (oe / B_EN[1]) * B_HI[1] / B_EN[1]:.2f}")
    show("11.Y3", f"learned from Hindi only: English {72760} / {71015} = "
         f"{b3(72760 / 71015)} characters a token, Hindi {43402} / {12029} = "
         f"{b3(43402 / 12029)}; plain bytes: English {72760} / {73792} = "
         f"{b3(72760 / 73792)} (results/raw/ch11-yourturn.txt)")
    # quiz
    show("quiz", f"ch11-2: 9 bytes, (224, 164) three times: 9 − 3 = {9 - 3} tokens")
    show("quiz", f"ch11-3: 1,041 / 220 = {b3(1041 / 220)}")
    show("quiz", f"ch11-4: 2^12 = {2 ** 12} < 4,256 < {2 ** 13} = 2^13: log₂ 4,256 = "
         f"{b3(math.log2(4256))} bits")
    # Part 4 review (part4-opener.md)
    show("P4.R2", f"2.079 nats a byte × 1.4427 = {2.079 * 1.4427:.3f} bits a byte; "
         f"ln 8 = {math.log(8):.4f}")
    show("P4.R3", f"2 bits a byte × 100,000 bytes = {2 * 100000:,} bits; / 8 = "
         f"{2 * 100000 // 8:,} bytes")

def main():
    s1()
    s2()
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
