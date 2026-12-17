#!/usr/bin/env python3
"""Chapter 11, "Why Hindi costs more": the referee for taar's BPE. It learns
the merges again in python3, with code that shares nothing with taar's Rust
(a different method: it keeps the pair counts and updates only the words a
merge touches, where taar counts every pair again each round), writes them in
the same form as `taar bpe --save`, and counts the tokens of each text.

    python3 referee.py --merges N --train FILE [--train FILE] [--held-out]
        [--save OUT] TEXT...

Standard library only; Python 3.9 or newer. Same rules as taar: the training
text is the first 90% of each file (code/data/README.md), cut into chapter 8's
word pieces (a word and the spaces after it); a tie goes to the pair with the
smaller numbers; learning stops early if no pair comes twice.
"""
import heapq
import sys
from collections import Counter, defaultdict

SPACE = b" \t\n\r\x0b\x0c"


def split_point(t):
    s = len(t) * 9 // 10
    while s < len(t) and t[s] & 0xC0 == 0x80:
        s += 1
    return s


def word_pieces(t):
    """A word and the whitespace after it; whitespace before the first word
    goes with it."""
    out, start, word = [], 0, False
    for i in range(1, len(t)):
        gap = t[i - 1] in SPACE
        word = word or not gap
        if word and gap and t[i] not in SPACE:
            out.append(t[start:i])
            start = i
    if start < len(t):
        out.append(t[start:])
    return out


def learn(texts, n):
    counts = Counter()
    for t in texts:
        counts.update(word_pieces(t))
    words = [list(w) for w in counts]
    freq = [counts[w] for w in counts]
    pairs = Counter()
    where = defaultdict(set)
    for i, w in enumerate(words):
        for a, b in zip(w, w[1:]):
            pairs[(a, b)] += freq[i]
            where[(a, b)].add(i)
    heap = [(-c, p) for p, c in pairs.items()]
    heapq.heapify(heap)
    merges = []
    while len(merges) < n and heap:
        c, p = heapq.heappop(heap)
        if pairs.get(p, 0) != -c:
            continue  # an old count: the pair changed since it was pushed
        if -c < 2:
            break
        new = 256 + len(merges)
        merges.append(p)
        touched = Counter()
        for i in list(where[p]):
            w = words[i]
            for a, b in zip(w, w[1:]):
                pairs[(a, b)] -= freq[i]
                touched[(a, b)] += 0
            out, j = [], 0
            while j < len(w):
                if j + 1 < len(w) and (w[j], w[j + 1]) == p:
                    out.append(new)
                    j += 2
                else:
                    out.append(w[j])
                    j += 1
            words[i] = out
            for a, b in zip(out, out[1:]):
                pairs[(a, b)] += freq[i]
                where[(a, b)].add(i)
                touched[(a, b)] += 0
        for q in touched:
            if pairs[q] > 0:
                heapq.heappush(heap, (-pairs[q], q))
            else:
                pairs.pop(q, None)
    return merges


def cut(merges, t):
    rank = {p: r for r, p in enumerate(merges)}
    done, total = {}, 0
    for w in word_pieces(t):
        if w not in done:
            s = list(w)
            while True:
                rs = [rank[q] for q in zip(s, s[1:]) if q in rank]
                if not rs:
                    break
                r = min(rs)
                p, out, j = merges[r], [], 0
                while j < len(s):
                    if j + 1 < len(s) and (s[j], s[j + 1]) == p:
                        out.append(256 + r)
                        j += 2
                    else:
                        out.append(s[j])
                        j += 1
                s = out
            done[w] = len(s)
        total += done[w]
    return total


def main(argv):
    n, train, texts, held, save = None, [], [], False, None
    it = iter(argv)
    for a in it:
        if a == "--merges":
            n = int(next(it))
        elif a == "--train":
            train.append(next(it))
        elif a == "--save":
            save = next(it)
        elif a == "--held-out":
            held = True
        else:
            texts.append(a)
    files = [open(p, "rb").read() for p in train]
    merges = learn([f[:split_point(f)] for f in files], n)
    print(f"referee: {len(merges)} merges from {' and '.join(train)}")
    if save:
        with open(save, "w") as f:
            f.writelines(f"{a} {b}\n" for a, b in merges)
    for p in texts:
        t = open(p, "rb").read()
        if held:
            t = t[split_point(t):]
        elif t.count(b"\n") <= 1:
            t = t.rstrip(b"\r\n")
        k = cut(merges, t)
        c = len(t.decode("utf-8"))
        print(f"referee: {p}{' (held-out)' if held else ''}: {k} tokens, "
              f"{len(t) / k:.3f} bytes a token, {c / k:.3f} characters a token")


if __name__ == "__main__":
    main(sys.argv[1:])
