#!/usr/bin/env python3
"""Chapter 15, "What one thing tells about another": every number the chapter
works by hand, worked again by python3's own arithmetic, one line per step, in
the order the chapter shows them. A second calculator, independent of taar's
Rust: a bug in one cannot both make a number and confirm it.

    python3 code/ch15-what-one-thing-tells/byhand.py            # the worked steps
    python3 code/ch15-what-one-thing-tells/byhand.py --answers  # and the answers
        to the Guess first boxes, Your turn and the quiz

Standard library only; Python 3.9 or newer. A line that starts from a
measurement names its results/raw/ file.
"""
import math
import sys

ANSWERS = "--answers" in sys.argv[1:]

# Measurements (results/raw/), copied here so each line can name its file.
EN = (4.529, 3.489, 1.040)       # ch15-bytes.txt: H(after), H(after | before), I, english.txt
HI = (3.586, 1.918, 1.669)       # ch15-bytes.txt, hindi.txt
SHUFFLED = 0.005                 # ch15-shuffled.txt
SHOWN_8, SHOWN_256 = 2.994, 7.784    # ch15-match.txt, albums of 8 and of 256
SHOWN_BYTES_256 = 1.050          # ch15-match-bytes.txt
HELDOUT_I = 1.102                # ch15-heldout.txt: I(before; after) on the held-out tenth alone
CAPITALS_I = 0.949               # ch15-telegram.txt: I(before; after), the novel in capitals
TANH_L5 = (8.78, 9.96, 2.42)     # ch15-plane-tanh.txt: layer 5 at epochs 0, 7 and 3000
RELU_L5 = (0.00, 4.20)           # ch15-plane-relu.txt: layer 5 at epochs 0 and 3000
RELU_TOP = 78.69531              # ch15-plane-relu.txt: the largest number any hidden layer gave
BINS_L5 = {30: 2.42, 300: 5.71, 3000: 9.55}   # ch15-plane-tanh.txt, ch15-plane-bins.txt
TELEGRAM = (48.355, 61)          # ch15-telegram.txt: bits told, pairs
T_H = (4.372, 1.769)             # ch15-telegram.txt, pair 23: H after T, alone and with T known
E_T = (3.903, 4.756)             # ch15-telegram.txt, pair 13: T after E
SHOWN_ALBUM2 = 7.634             # ch15-yourturn.txt


def show(section, text):
    print(f"§{section} {text}")


def entropy(shares):
    return sum(p * math.log2(1 / p) for p in shares if p > 0)


def table_info(rows):
    """rows: {row name: {column name: count}} -> H(row), H(col), H(both)."""
    n = sum(sum(r.values()) for r in rows.values())
    hx = entropy([sum(r.values()) / n for r in rows.values()])
    cols = {}
    for r in rows.values():
        for c, k in r.items():
            cols[c] = cols.get(c, 0) + k
    hy = entropy([k / n for k in cols.values()])
    hxy = entropy([k / n for r in rows.values() for k in r.values()])
    return hx, hy, hxy


def f3(x):
    return f"{x:.3f}"


# §15.2 sixteen forms: a town and a message each
FORMS = {"Delhi": {"SEND MONEY": 4, "MANY HAPPY RETURNS": 4},
         "Patna": {"SEND MONEY": 4, "ARRIVED SAFELY": 4}}
show("15.2", "the messages on their own: SEND MONEY 8/16 = 1/2, MANY HAPPY RETURNS 4/16 = 1/4, "
     "ARRIVED SAFELY 4/16 = 1/4")
h_msg = 1 / 2 * 1 + 1 / 4 * 2 + 1 / 4 * 2
show("15.2", f"H(message) = 1/2 × 1 + 1/4 × 2 + 1/4 × 2 = 0.5 + 0.5 + 0.5 = {h_msg} bits a form")
show("15.2", f"Delhi's row: SEND MONEY 4/8 = 1/2, MANY HAPPY RETURNS 4/8 = 1/2: "
     f"1/2 × 1 + 1/2 × 1 = {entropy([0.5, 0.5])} bit")
show("15.2", f"Patna's row: SEND MONEY 1/2, ARRIVED SAFELY 1/2: {entropy([0.5, 0.5])} bit")
h_msg_town = 1 / 2 * 1 + 1 / 2 * 1
show("15.2", f"H(message | town) = 1/2 × 1 + 1/2 × 1 = {h_msg_town} bit a form")
show("15.2", f"I(town; message) = H(message) − H(message | town) = {h_msg} − {h_msg_town} = "
     f"{h_msg - h_msg_town} bit a form")
show("15.2", "the other way: SEND MONEY's column, Delhi 4/8 and Patna 4/8: 1 bit; "
     "MANY HAPPY RETURNS's, Delhi 4/4: 0 bits; ARRIVED SAFELY's, Patna 4/4: 0 bits")
h_town_msg = 1 / 2 * 1 + 1 / 4 * 0 + 1 / 4 * 0
show("15.2", f"H(town | message) = 1/2 × 1 + 1/4 × 0 + 1/4 × 0 = {h_town_msg} bit")
show("15.2", f"H(town) = 1/2 × 1 + 1/2 × 1 = {entropy([0.5, 0.5])} bit; "
     f"H(town) − H(town | message) = 1 − 0.5 = {1 - h_town_msg} bit")
show("15.2", "the extremes: a day with the same shares in both rows (Delhi 2, 1, 1; Patna 2, 1, 1): "
     f"I = {f3(sum(table_info({'D': {'a': 2, 'b': 1, 'c': 1}, 'P': {'a': 2, 'b': 1, 'c': 1}})[:2]) - table_info({'D': {'a': 2, 'b': 1, 'c': 1}, 'P': {'a': 2, 'b': 1, 'c': 1}})[2])} bits; "
     f"Delhi all SEND MONEY, Patna all ARRIVED SAFELY: I = H(town) = "
     f"{f3(sum(table_info({'D': {'a': 8}, 'P': {'b': 8}})[:2]) - table_info({'D': {'a': 8}, 'P': {'b': 8}})[2])} bit")
hx, hy, hxy = table_info(FORMS)
show("15.2", f"H(town, message): four cells of 4/16 = 1/4, 2 bits each: {hxy} bits a form")
show("15.2", f"I = H(town) + H(message) − H(town, message) = {hx} + {hy} − {hxy} = {hx + hy - hxy} bit")
show("15.2", "as if unrelated: Delhi and SEND MONEY 1/2 × 1/2 = 1/4 (2 bits), Delhi and MANY HAPPY "
     "RETURNS 1/2 × 1/4 = 1/8 (3 bits), Patna and SEND MONEY 1/4 (2 bits), Patna and ARRIVED "
     "SAFELY 1/8 (3 bits)")
as_if = (4 * 2 + 4 * 3 + 4 * 2 + 4 * 3) / 16
show("15.2", f"the 16 forms coded as if unrelated: (4 × 2 + 4 × 3 + 4 × 2 + 4 × 3) / 16 = 40 / 16 = "
     f"{as_if} bits a form; by the table's own shares {hxy}; the extra {as_if - hxy} bit")
show("15.2", f"the same by message: SEND MONEY forms (8) 2 bits each, the other 8 forms 3 bits each: "
     f"(8 × 2 + 8 × 3) / 16 = {(8 * 2 + 8 * 3) / 16} bits a form")
show("15.2", "chapter 3's register: H(after) 2.25 bits, with the letter before known 0.75: "
     f"I = 2.25 − 0.75 = {2.25 - 0.75} bits")

# §15.3 the byte before and the byte after
show("15.3", f"english.txt: H(after) − H(after | before) = {EN[0]} − {EN[1]} = "
     f"{f3(EN[0] - EN[1])} bits a byte (ch15-bytes.txt; taar prints {f3(EN[2])})")
show("15.3", f"hindi.txt: {HI[0]} − {HI[1]} = {f3(HI[0] - HI[1])} bits a byte (ch15-bytes.txt; "
     f"taar subtracts before rounding and prints {f3(HI[2])})")
show("15.3", f"the novel shuffled: {SHUFFLED} bits a byte where the answer is 0 (ch15-shuffled.txt)")

# §15.4 the bulletins' figures
show("15.4", f"which of 12 lines: log₂ 12 = {f3(math.log2(12))} bits (8 < 12 < 16)")
fig = 9 / 12 * math.log2(12) + 3 / 12 * math.log2(4)
show("15.4", f"the figures: 9 lines with figures of their own, 1/12 each, and 3 lines with none, 3/12 = 1/4: "
     f"9/12 × {f3(math.log2(12))} + 3/12 × 2 = {f3(9 / 12 * math.log2(12))} + 0.5 = {f3(fig)} bits a line")
show("15.4", f"what the figures leave: {f3(math.log2(12))} − {f3(fig)} = "
     f"{f3(math.log2(12) - fig)} bits a line (3/12 × log₂ 3 = {f3(3 / 12 * math.log2(3))})")
show("15.4", f"log₂ 3 = {math.log2(3):.3f} bits; on a quarter of the lines: 1/4 × {math.log2(3):.3f} = "
     f"{math.log2(3) / 4:.3f} bits a line")

# §15.5 the shaadi album
show("15.5", f"8 photos, 8 names: log₂ 8 = {math.log2(8):.0f} bits (8 → 4 → 2 → 1)")
show("15.5", "a cousin who knows everyone: each right name's share 1, 0 bits: L = 0; shown 3 − 0 = 3 bits")
L_bride = (4 * 0 + 4 * math.log2(4)) / 8
show("15.5", f"a cousin who knows the bride's side only: 4 rows with share 1 (0 bits), 4 with share 1/4 "
     f"(2 bits): L = (4 × 0 + 4 × 2) / 8 = {L_bride} bit; shown 3 − 1 = {3 - L_bride} bits")
show("15.5", f"a cousin who guesses: every share 1/8, 3 bits a row: L = 3; shown 3 − 3 = 0 bits")
e2 = math.e ** 2
share = e2 / (e2 + 3)
show("15.5", f"one row by softmax: scores 2, 0, 0, 0: e² = {f3(e2)}, total {f3(e2)} + 3 = {f3(e2 + 3)}, "
     f"the right name's share {f3(e2)} / {f3(e2 + 3)} = {f3(share)}, its surprise "
     f"log₂(1/{f3(share)}) = {f3(math.log2(1 / share))} bits")

# §15.6 taar's matcher
show("15.6", f"albums of 8: shown {SHOWN_8} of 3 bits; albums of 256: {SHOWN_256} of 8 "
     f"(ch15-match.txt); short of 8 by {f3(8 - SHOWN_256)} bits")
show("15.6", f"the counts as a matcher, albums of 256: {f3(SHOWN_BYTES_256)} bits (ch15-match-bytes.txt), "
     f"against the {f3(EN[2])} §15.3 counted")
show("15.6", f"the held-out tenth counted alone: {f3(HELDOUT_I)} bits a byte (ch15-heldout.txt); "
     f"{f3(SHOWN_BYTES_256)} shown is below it by {f3(HELDOUT_I - SHOWN_BYTES_256)}")

# §15.7 fifteen bits
show("15.7", f"2^15 = {2 ** 15}: log₂ 32,768 = {math.log2(32768):.0f} bits (fifteen halvings)")
show("15.7", f"in nats: ln 32,768 = 15 × ln 2 = 15 × 0.6931 = {math.log(32768):.3f} nats")
show("15.7", f"400 million pairs: log₂ 400,000,000 = {math.log2(400e6):.3f} bits (2^28 = {2 ** 28:,}, "
     f"2^29 = {2 ** 29:,})")
show("15.7", f"an album of 1,024: log₂ 1,024 = {math.log2(1024):.0f} bits, so a claim of 12 is 2 more "
     f"than the loss can show")

# §15.8 the delivery book, on §15.2's sixteen forms: X the town, T the book's entry, Y the message
H_MSG = entropy([8 / 16, 4 / 16, 4 / 16])
show("15.8", f"a book that copies the town: the message with the entry known, 1/2 × 1 + 1/2 × 1 = 1 bit; "
     f"I(T; Y) = {f3(H_MSG)} − 1 = {f3(H_MSG - 1)} bit, the town's own {f3(H_MSG - 1)}")
show("15.8", f"a book that writes \"a form came\" for all 16: one row, the whole table, {f3(H_MSG)} bits; "
     f"I(T; Y) = {f3(H_MSG)} − {f3(H_MSG)} = 0 bits")

# §15.8 the lamps
yes = sum(1 for x in range(4096)
          if sum(((x >> i) & 1) & ((x >> ((i + 1) % 12)) & 1) for i in range(12)) >= 3)
show("15.8", f"12 lamps: 2^12 = {2 ** 12} patterns, H(X) = 12 bits")
show("15.8", f"the rule says yes for {yes} of 4096: H(Y) = {f3(entropy([yes / 4096, 1 - yes / 4096]))} bits")
show("15.8", f"yes {yes}/4096 = {yes / 4096:.3f} ({100 * yes / 4096:.1f}%), no {1 - yes / 4096:.3f}")
params = 12 * 10 + 10 + 10 * 7 + 7 + 7 * 5 + 5 + 5 * 4 + 4 + 4 * 3 + 3 + 3 * 2 + 2
show("15.8", f"parameters: 12 × 10 + 10 + 10 × 7 + 7 + 7 × 5 + 5 + 5 × 4 + 4 + 4 × 3 + 3 + 3 × 2 + 2 = "
     f"130 + 77 + 40 + 24 + 15 + 8 = {params}")
show("15.8", f"85% of 4096 = {4096 * 85 / 100}: {4096 * 85 // 100} training patterns, {4096 - 4096 * 85 // 100} held out")
show("15.8", f"30 bins between −1 and 1: each {2 / 30:.4f} wide; 3 numbers in 30 bins: at most 30³ = "
     f"{30 ** 3:,} keys, more than 4,096")
show("15.8", f"4,096 patterns in 2 keys of 2,048: I(X;T) = H(key) = {entropy([0.5, 0.5]):.0f} bit; every pattern its own "
     f"key: log₂ 4,096 = {math.log2(4096):.0f} bits")
show("15.8", f"tanh, layer 5: {TANH_L5[0]} at epoch 0, {TANH_L5[1]} at epoch 7, {TANH_L5[2]} at epoch 3000 "
     f"(ch15-plane-tanh.txt): up {f3(TANH_L5[1] - TANH_L5[0])}, then down {f3(TANH_L5[1] - TANH_L5[2])}")
show("15.8", f"the same layer at epoch 3000, read finer: 30 bins {BINS_L5[30]}, 300 bins {BINS_L5[300]}, "
     f"3000 bins {BINS_L5[3000]}, every binary digit 12.00 (ch15-plane-tanh.txt, ch15-plane-bins.txt)")
show("15.8", f"ReLU, layer 5: {RELU_L5[0]:.2f} at epoch 0, {RELU_L5[1]:.2f} at epoch 3000 (ch15-plane-relu.txt)")
show("15.8", f"tanh squashes: tanh(3) = {math.tanh(3):.3f}, tanh(−3) = −{math.tanh(3):.3f}; ReLU keeps a positive "
     f"number and turns a negative one into 0: ReLU(0.7) = {max(0.7, 0):g}, ReLU(−0.3) = {max(-0.3, 0):g}")
show("15.8", f"ReLU's bins: 0 to {RELU_TOP} (the largest number, ch15-plane-relu.txt) in 30: each "
     f"{RELU_TOP / 30:.3f} wide")
show("15.8", f"the data processing inequality: every I(T;Y) in ch15-plane-tanh.txt is at most I(X;Y) = H(Y) = "
     f"{f3(entropy([yes / 4096, 1 - yes / 4096]))} bits (the rule is made from the pattern)")
show("15.8", f"Goldfeld and colleagues' 8.3 nats: ln(2^12) = 12 × ln 2 = {math.log(4096):.3f} nats = "
     f"{math.log(4096) / math.log(2):.0f} bits")

# §15.9 the telegram
show("15.9", f"the novel in capitals, the whole table: I(before; after) = {f3(CAPITALS_I)} bits a byte "
     f"(ch15-telegram.txt)")
show("15.9", f"pair 23, H after T: {T_H[0]} − {T_H[1]} = {f3(T_H[0] - T_H[1])} bits told (ch15-telegram.txt)")
show("15.9", f"pair 13, T after E: {E_T[0]} − {E_T[1]} = {f3(E_T[0] - E_T[1]).replace('-', '−')} bits: the E made the T less expected")
show("15.9", f"pair 36, 5 after 1: 14.970 − 3.375 = {14.970 - 3.375:.3f} bits (taar subtracts before rounding "
     f"and prints +11.594); pair 34, space after P: 2.584 − 5.255 = −{5.255 - 2.584:.3f} (taar −2.672) "
     f"(ch15-telegram.txt)")
show("15.9", f"the telegram: {TELEGRAM[0]} bits over {TELEGRAM[1]} pairs = "
     f"{f3(TELEGRAM[0] / TELEGRAM[1])} bits a pair (ch15-telegram.txt)")

# §15.10 for practitioners: an InfoNCE loss printed in nats
show("15.10", f"batches of 4,096, a loss of 2.0 nats: ln 4,096 = {math.log(4096):.3f} nats; "
     f"{math.log(4096):.3f} − 2.0 = {math.log(4096) - 2:.3f} nats; × 1.4427 = {(math.log(4096) - 2) / math.log(2):.3f} bits; "
     f"the ceiling log₂ 4,096 = {math.log2(4096):.0f} bits")

if ANSWERS:
    print("-- answers --")
    show("G15.1", f"hindi.txt {f3(HI[2])} bits a byte, more than english.txt's {f3(EN[2])} (ch15-bytes.txt)")
    show("G15.2", f"albums of 256: {SHOWN_256} bits, near 8, not 3 (ch15-match.txt)")
    show("G15.3", f"ReLU, layer 5: {RELU_L5[0]:.2f} → {RELU_L5[1]:.2f}: it rises; no fall (ch15-plane-relu.txt)")
    # Your turn 1: IPL matches at a ground
    ipl = {"day": {"bat": 4, "bowl": 4}, "night": {"bowl": 8}}
    hx, hy, hxy = table_info(ipl)
    show("15.Y1", f"choice on its own: bat 4/16 = 1/4 (2 bits), bowl 12/16 = 3/4 (log₂(4/3) = "
         f"{f3(math.log2(4 / 3))} bits): H = 1/4 × 2 + 3/4 × {f3(math.log2(4 / 3))} = {f3(hy)} bits")
    show("15.Y1", "with the time known: day 1/2 × 1 bit + night 1/2 × 0 bits = 0.5 bits")
    show("15.Y1", f"I(time; choice) = {f3(hy)} − 0.5 = {f3(hy - 0.5)} bits; "
         f"check: {hx} + {f3(hy)} − {hxy} = {f3(hx + hy - hxy)}")
    L16 = (8 * 0 + 8 * math.log2(8)) / 16
    show("15.Y2", f"16 photos: ceiling log₂ 16 = 4 bits; L = (8 × 0 + 8 × 3) / 16 = {L16} bits; "
         f"shown 4 − {L16} = {4 - L16} bits")
    show("15.Y3", f"trained on albums of 2, shown on albums of 256: {SHOWN_ALBUM2} bits, more than 1 "
         f"(ch15-yourturn.txt)")
    # quiz
    show("quiz", f"8 photos: log₂ 8 = 3 bits; 64 photos: log₂ 64 = {math.log2(64):.0f} bits")
    show("quiz", f"a cousin with L = 0.5 bits on albums of 8: shown 3 − 0.5 = 2.5 bits")
    two = {"a": {"x": 4}, "b": {"y": 4}}
    hx, hy, hxy = table_info(two)
    show("quiz", f"8 forms, Delhi all SEND MONEY (4), Patna all ARRIVED SAFELY (4): I = {hx} + {hy} − {hxy} = "
         f"{hx + hy - hxy} bit")
    show("quiz", f"a batch of 32,768 in nats: ln 32,768 = {math.log(32768):.3f}")
