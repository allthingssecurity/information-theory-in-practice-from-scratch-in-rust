#!/usr/bin/env python3
"""Chapter 8, "What perplexity means": every number the chapter works by hand,
worked again by python3's own arithmetic (math.log2, 2 ** x, math.exp), one
line per step, in the order the chapter shows them. A second calculator,
independent of taar's Rust: a bug in one cannot both make a number and confirm
it.

    python3 code/ch08-what-perplexity-means/byhand.py            # the worked steps
    python3 code/ch08-what-perplexity-means/byhand.py --answers  # and the answers
        to the Guess first boxes, Your turn and the quiz

Standard library only; Python 3.9 or newer. A line that starts from a
measurement names its results/raw/ file.
"""
import math
import sys

ANSWERS = "--answers" in sys.argv[1:]
LN2 = math.log(2)

# Measurements (results/raw/), copied here so each line can name its file.
SPIKE_H, SIXTEEN_H = 1.671, 1.875          # chapter 2: ch02-spike.txt, §2.2
FAMILY_OWN, FAMILY_BY_MARKET = 1.75, 2.25  # chapter 7: ch07-family.txt
EN_LOSS_NATS = 1.274                       # ch08-wall.txt (chapter 7's run)
# ch08-english.txt: chapter 6's model, 4 bytes known, English held-out
EN_BITS, EN_BYTES, EN_CHARS, EN_WORDS = 135579.586, 73792, 72760, 12893
# ch08-hindi.txt: the same for the Hindi novel
HI_BITS, HI_BYTES, HI_CHARS, HI_WORDS = 147695.202, 110688, 43402, 8850
# ch08-orders.txt: bits a byte on the English held-out text, 0 to 8 bytes known
ORDERS = [4.576, 3.505, 2.677, 2.081, 1.837, 1.799, 1.862, 1.961, 2.070]
HI_ORDERS = [3.588, 1.928, 1.718, 1.419, 1.334, 1.307, 1.122, 1.070, 1.078]
# ch08-words.txt: the word model
W_BITS, W_TOKENS = 184554.529, 29340
HW_BITS, HW_TOKENS = 166166.727, 19409
# ch08-telegram.txt: chapter 6's model, 4 letters known, after the novel
TG_BITS, TG_BYTES, TG_WORDS = 209.478, 63, 12
TG_WORD_BITS = [("MANY", 12.943), ("HAPPY", 12.398), ("RETURNS", 16.604),
                ("OF", 2.529), ("THE", 3.309), ("DAY", 8.963), ("STOP", 15.846),
                ("15", 27.350), ("TODAY", 34.448), ("STOP", 15.846),
                ("BLESSINGS", 25.789), ("DADU", 33.452)]
# The story's file and the two replies (fiction, section 8.7)
FILE_BYTES = 616000
A_LOSS, A_TOKENS = 1.917, 280000
B_LOSS, B_TOKENS = 2.965, 110000
# Published (research/ai-links.md §2.8, §2.1)
PILE_TOKENS_A_BYTE = 0.29335      # The Pile, Gao et al. 2020, §3.1
GPT2_SMALL_PILE_BPB = 1.2253      # The Pile, Table 2
HF_PPL_1024, HF_PPL_512 = 19.44, 16.44   # Hugging Face, GPT-2-large, WikiText-2


def b3(x):
    return f"{x:.3f}"


def ppl(x):
    """As taar prints a perplexity: 2 to the power of the bits a piece as
    printed (three decimals); two decimals below 1,000, whole above."""
    p = 2 ** round(x, 3)
    return f"{p:.2f}" if p < 1000 else f"{p:,.0f}"


def show(section, text):
    print(f"§{section} {text}")


def s1():
    show("8.1", "8 equally likely greetings: 8 → 4 → 2 → 1, three halvings, "
         f"log₂ 8 = {math.log2(8):.0f} bits")
    show("8.1", "back the other way: 1 → 2 → 4 → 8, three doublings, 2^3 = "
         f"{2 ** 3}")
    show("8.1", f"43 messages on the chart: 32 < 43 < 64, log₂ 43 = "
         f"{b3(math.log2(43))} bits")
    show("8.1", f"half a doubling: 2^0.5 = {2 ** 0.5:.3f}, since 1.414 × 1.414 = "
         f"{1.414 * 1.414:.3f}")
    show("8.1", f"two doublings and half of one more: 2^2.5 = 2 × 2 × 1.414 = "
         f"{2 * 2 * 1.414:.2f} (a calculator: {2 ** 2.5:.3f}), between 2^2 = 4 and 2^3 = 8")
    show("8.1", f"five doublings and 0.426 of one more: 2^5.426 = 32 × 2^0.426 = "
         f"32 × {2 ** 0.426:.3f} = {32 * 2 ** 0.426:.0f}")
    show("8.1", f"the spike of 20, 1.671 bits a form (chapter 2): 2^1 = 2 < 2^1.671 "
         f"< 2^2 = 4; 2^1.671 = {2 ** SPIKE_H:.2f}")
    show("8.1", f"the clean day of 16, 1.875 bits a form: 2^1.875 = "
         f"{2 ** SIXTEEN_H:.2f}")
    show("8.1", f"a certain message, 0 bits: 2^0 = {2 ** 0}; every one of 5 forms "
         f"alike, log₂ 5 = {b3(math.log2(5))} bits: 2^{b3(math.log2(5))} = "
         f"{2 ** math.log2(5):.0f}")


def s2():
    show("8.2", f"the family's day by its own book, 1.750 bits a form: 2^1.75 = "
         f"{2 ** FAMILY_OWN:.2f}; by the merchants' book, 2.250: 2^2.25 = "
         f"{2 ** FAMILY_BY_MARKET:.2f} (results/raw/ch07-family.txt)")
    show("8.2", f"half a bit more multiplies the perplexity by 2^0.5 = {2 ** 0.5:.3f}; "
         f"2^1.75 × 2^0.5 = 2^2.25 = {2 ** FAMILY_OWN * 2 ** 0.5:.2f}")
    show("8.2", f"a model that read nothing: 8 bits a byte, 2^8 = {2 ** 8}; in "
         f"nats, e^5.545 = e^5 × e^0.545 = {math.exp(5):.2f} × {math.exp(0.545):.3f} = "
         f"{math.exp(8 * LN2):.0f}")
    show("8.2", f"chapter 7's held-out loss, 1.274 nats = 1.837 bits a byte: "
         f"2^({EN_BITS} / {EN_BYTES}) = {2 ** (EN_BITS / EN_BYTES):.2f} "
         "(results/raw/ch08-wall.txt, ch08-english.txt)")
    show("8.2", "two pieces at chances 1/2 and 1/8: 1 + 3 = 4 bits, 2 bits a "
         f"piece, 2^2 = {2 ** 2}: as if each had a chance of 1/4")
    show("8.2", f"the plain average of the chances, (1/2 + 1/8) / 2 = "
         f"{(1 / 2 + 1 / 8) / 2:.4f} = 5/16, would say 1 / (5/16) = "
         f"{1 / ((1 / 2 + 1 / 8) / 2):.1f}: not the same")
    show("8.2", f"the two chances multiplied: 1/2 × 1/8 = 1/16 = 1/4 × 1/4")


def s3():
    for k, x in enumerate(ORDERS):
        show("8.3", f"{k} bytes known: 2^{b3(x)} = {ppl(x)} a byte "
             "(results/raw/ch08-orders.txt)")
    show("8.3", f"0 bytes known against the 96 bytes of chapter 2: log₂ 96 = "
         f"{b3(math.log2(96))}, 2^4.576 = {ppl(ORDERS[0])}")
    show("8.3", f"5 bytes known: 1 / {2 ** ORDERS[5]:.2f} = "
         f"{1 / 2 ** ORDERS[5]:.3f}, the typical chance of the byte that came")


def s4():
    for what, bits, pieces in [("bytes", EN_BITS, EN_BYTES), ("characters", EN_BITS, EN_CHARS),
                               ("words", EN_BITS, EN_WORDS)]:
        x = bits / pieces
        show("8.4", f"English held-out by {what}: {bits} / {pieces} = {b3(x)} bits a "
             f"piece, 2^{b3(x)} = {ppl(x)} ({EN_BYTES} / {pieces} = "
             f"{b3(EN_BYTES / pieces)} bytes a piece; results/raw/ch08-english.txt)")
    for what, pieces in [("bytes", HI_BYTES), ("characters", HI_CHARS), ("words", HI_WORDS)]:
        x = HI_BITS / pieces
        show("8.4", f"Hindi held-out by {what}: {HI_BITS} / {pieces} = {b3(x)} bits a "
             f"piece, 2^{b3(x)} = {ppl(x)} ({HI_BYTES} / {pieces} = "
             f"{b3(HI_BYTES / pieces)} bytes a piece; results/raw/ch08-hindi.txt)")
    x = HI_BITS / HI_BYTES
    bw = HI_BYTES / HI_WORDS
    show("8.4", f"bits a word = bits a byte × bytes a word: ({HI_BITS} / {HI_BYTES}) × "
         f"({HI_BYTES} / {HI_WORDS}) = {HI_BITS} / {HI_WORDS} = {b3(x * bw)}: the bytes "
         "cancel")
    show("8.4", f"a Hindi word: {b3(bw)} bytes / {b3(HI_BYTES / HI_CHARS)} bytes a character "
         f"= {bw / (HI_BYTES / HI_CHARS):.1f} characters, its space included; 2.55 × 4.9 = "
         f"{2.55 * 4.9:.1f} bytes")
    show("8.4", f"perplexity a word over perplexity a byte: {ppl(HI_BITS / HI_WORDS)} / "
         f"{ppl(x)} = {2 ** round(HI_BITS / HI_WORDS, 3) / 2 ** round(x, 3):,.0f}")
    show("8.4", f"Rohan's product, {2 ** x:.2f} × {bw:.2f} = {2 ** x * bw:.1f}: not a "
         "perplexity of anything")
    show("8.4", f"a tiny case: 2 bits a byte is 2^2 = 4 a byte; 5 bytes a word is 10 "
         f"bits a word, 2^10 = {2 ** 10}, and 4^5 = {4 ** 5}")


def s5():
    show("8.5", "THE DAY THE: tokens THE, space, DAY, space, THE: 5 tokens of 3 kinds; "
         "each kind's count over 5 + 3 = 8 parts")
    show("8.5", f"THE 2/8 = 1/4: {math.log2(4):.0f} bits; space 2/8: {math.log2(4):.0f} bits; "
         f"DAY 1/8: {math.log2(8):.0f} bits")
    show("8.5", f"a new token: the escape, 3/8: log₂(8/3) = {b3(math.log2(8 / 3))} bits, "
         "then its spelling, byte by byte")
    xt = W_BITS / W_TOKENS
    xb = W_BITS / EN_BYTES
    show("8.5", f"the word model, English: {W_BITS} / {W_TOKENS} tokens = {b3(xt)} bits "
         f"a token, 2^{b3(xt)} = {ppl(xt)}; / {EN_BYTES} bytes = {b3(xb)} bits a byte, "
         f"2^{b3(xb)} = {ppl(xb)} (results/raw/ch08-words.txt)")
    show("8.5", f"its tokens: {EN_BYTES} / {W_TOKENS} = {b3(EN_BYTES / W_TOKENS)} bytes "
         "a token")
    show("8.5", f"the byte counts, nothing known: {b3(ORDERS[0])} bits a byte, "
         f"perplexity {ppl(ORDERS[0])} a byte")
    show("8.5", f"in bits a byte: {b3(ORDERS[0])} − {b3(xb)} = {b3(ORDERS[0] - xb)} "
         f"fewer for the word model, {100 * (1 - xb / ORDERS[0]):.0f}% fewer")
    tb = ORDERS[0] * EN_BYTES / W_TOKENS
    show("8.5", f"the byte counts per word-model token: {b3(ORDERS[0])} × "
         f"{b3(EN_BYTES / W_TOKENS)} = {b3(tb)} bits, 2^{b3(tb)} = {ppl(tb)}, against "
         f"the word model's {ppl(xt)}")
    show("8.5", f"against 4 bytes known: {b3(xb)} − {b3(ORDERS[4])} = "
         f"{b3(xb - ORDERS[4])} bits a byte; the perplexities {ppl(xt)} a token and "
         f"{ppl(ORDERS[4])} a byte")
    hx = HW_BITS / HI_BYTES
    show("8.5", f"the word model, Hindi: {HW_BITS} / {HI_BYTES} = {b3(hx)} bits a byte "
         f"against {b3(HI_ORDERS[0])} for the byte counts; perplexity "
         f"{ppl(HW_BITS / HW_TOKENS)} a token against {ppl(HI_ORDERS[0])} a byte")


def s6():
    for w, x in TG_WORD_BITS:
        show("8.6", f"{w}: {b3(x)} bits, 2^{b3(x)} = {ppl(x)} (results/raw/ch08-telegram.txt)")
    s = sum(x for _, x in TG_WORD_BITS)
    show("8.6", f"the 12 words added: {b3(s)} bits (taar adds the unrounded bytes: "
         f"{TG_BITS})")
    show("8.6", f"a word: {TG_BITS} / {TG_WORDS} = {b3(TG_BITS / TG_WORDS)} bits, "
         f"2^{b3(TG_BITS / TG_WORDS)} = {ppl(TG_BITS / TG_WORDS)}")
    show("8.6", f"a byte: {TG_BITS} / {TG_BYTES} = {b3(TG_BITS / TG_BYTES)} bits, "
         f"2^{b3(TG_BITS / TG_BYTES)} = {ppl(TG_BITS / TG_BYTES)}")


def s7():
    for name, loss, tokens in [("A", A_LOSS, A_TOKENS), ("B", B_LOSS, B_TOKENS)]:
        x = loss / LN2
        show("8.7", f"{name}: loss {loss} nats a token / 0.6931 = {b3(x)} bits a token; "
             f"perplexity 2^{b3(x)} = {ppl(x)}")
        total = x * tokens
        show("8.7", f"{name}: {b3(x)} × {tokens:,} tokens = {total:,.0f} bits; / "
             f"{FILE_BYTES:,} bytes = {b3(total / FILE_BYTES)} bits a byte; "
             f"{FILE_BYTES:,} / {tokens:,} = {b3(FILE_BYTES / tokens)} bytes a token")
        show("8.7", f"{name}: the same, {b3(x)} / {b3(FILE_BYTES / tokens)} = "
             f"{b3(x / (FILE_BYTES / tokens))} bits a byte, perplexity "
             f"{ppl(x / (FILE_BYTES / tokens))} a byte")
    a = A_LOSS / LN2 / (FILE_BYTES / A_TOKENS)
    b = B_LOSS / LN2 / (FILE_BYTES / B_TOKENS)
    show("8.7", f"A − B = {b3(a - b)} bits a byte; over the file "
         f"{(a - b) * FILE_BYTES:,.0f} bits")
    show("8.7", f"tokens for the same October file: {A_TOKENS:,} against {B_TOKENS:,}, "
         f"{A_TOKENS / B_TOKENS:.2f} times as many; at the same rate a token the second "
         f"bill is {B_TOKENS:,} / {A_TOKENS:,} = {B_TOKENS / A_TOKENS:.2f} of the first")


def s8():
    bpt = 1 / PILE_TOKENS_A_BYTE
    show("8.8", f"GPT-2's tokens on the Pile: 1 / {PILE_TOKENS_A_BYTE} = {b3(bpt)} "
         "bytes a token (Gao et al. 2020, §3.1)")
    x = math.log2(6.8)
    show("8.8", f"ppl 6.8: log₂ 6.8 = {b3(x)} bits a token; × 0.6931 = "
         f"{b3(x * LN2)} nats (ln 6.8 = {b3(math.log(6.8))}); / {b3(bpt)} = "
         f"{b3(x / bpt)} bits a byte; 2^{b3(x / bpt)} = {ppl(x / bpt)} a byte")
    show("8.8", f"the same ppl 6.8 at 2 bytes a token: {b3(x)} / 2 = {b3(x / 2)} bits a byte")
    t = GPT2_SMALL_PILE_BPB * bpt
    show("8.8", f"GPT-2 small on the Pile, {GPT2_SMALL_PILE_BPB} bits a byte (Table 2) × "
         f"{b3(bpt)} = {b3(t)} bits a token, perplexity 2^{b3(t)} = {ppl(t)}")
    show("8.8", f"Hugging Face's GPT-2-large on WikiText-2: log₂ {HF_PPL_1024} = "
         f"{b3(math.log2(HF_PPL_1024))}, log₂ {HF_PPL_512} = {b3(math.log2(HF_PPL_512))} "
         f"bits a token: {b3(math.log2(HF_PPL_1024) - math.log2(HF_PPL_512))} apart")


def answers():
    print("-- answers --")
    show("G8.1", f"near 24: 2^{b3(ORDERS[0])} = {ppl(ORDERS[0])} a byte, not 96 "
         "(results/raw/ch08-orders.txt)")
    x = HI_BITS / HI_WORDS
    show("G8.2", f"over 50,000: 2^{b3(x)} = {ppl(x)} a word (results/raw/ch08-hindi.txt)")
    show("G8.3", f"the word model: {b3(W_BITS / EN_BYTES)} bits a byte against "
         f"{b3(ORDERS[0])} (results/raw/ch08-words.txt, ch08-orders.txt)")
    show("G8.4", "TODAY: 34.448 bits; then DADU 33.452 and 15 27.350 "
         "(results/raw/ch08-telegram.txt)")
    # Your turn
    show("8.Y1", "chances 1/2, 1/8, 1/8, 1/32: 1 + 3 + 3 + 5 = 12 bits; 12 / 4 = 3 bits "
         f"a piece; 2^3 = {2 ** 3}; the typical chance 1/8")
    show("8.Y1", "the chances multiplied: 1/2 × 1/8 × 1/8 × 1/32 = 1/4,096; (1/8)^4 = "
         f"1/{8 ** 4:,}")
    x = 2.31 / LN2
    show("8.Y2", f"loss 2.31 nats / 0.6931 = {b3(x)} bits a token; 2^{b3(x)} = "
         f"{ppl(x)}; / 4 bytes a token = {b3(x / 4)} bits a byte; 2^{b3(x / 4)} = "
         f"{ppl(x / 4)} a byte (results/raw/ch08-yourturn.txt)")
    best = min(range(len(HI_ORDERS)), key=lambda k: HI_ORDERS[k])
    show("8.Y3", f"the Hindi held-out text: lowest at {best} bytes known, "
         f"{b3(HI_ORDERS[best])} bits a byte, 2^{b3(HI_ORDERS[best])} = "
         f"{ppl(HI_ORDERS[best])} a byte (results/raw/ch08-hindi-orders.txt)")
    # quiz
    show("quiz", f"ch08-1: 4 bits a byte: 2^4 = {2 ** 4}")
    show("quiz", f"ch08-2: perplexity 8 a token: log₂ 8 = {math.log2(8):.0f} bits")
    show("quiz", f"ch08-3: 2 bits a byte, 5 bytes a word: 10 bits a word, 2^10 = {2 ** 10}")
    show("quiz", f"ch08-4: the spike, 2^1.671 = {2 ** SPIKE_H:.2f}")


def main():
    s1()
    s2()
    s3()
    s4()
    s5()
    s6()
    s7()
    s8()
    if ANSWERS:
        answers()


if __name__ == "__main__":
    main()
