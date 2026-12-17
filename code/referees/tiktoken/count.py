#!/usr/bin/env python3
"""Chapter 11's public referee: tiktoken's cl100k_base and o200k_base cut the
same texts as taar's BPE, and this script counts their tokens. Optional: it
needs tiktoken (README.md: a scratch venv outside the checkout, pinned
version) and downloads each encoding file once (cl100k_base 1.7 MB, o200k_base
3.6 MB), which tiktoken checks against its own SHA-256 before use.

    python count.py [--held-out] [--show] TEXT...

--held-out cuts each TEXT's last 10% (code/data/README.md); a one-line TEXT
loses the line end an editor adds, as `taar bpe` does. --show prints each
TEXT's tokens, a byte run that is not whole characters as its numbers.
"""
import hashlib
import os
import sys
import tempfile

import tiktoken

ENCODINGS = ["cl100k_base", "o200k_base"]
URL = "https://openaipublic.blob.core.windows.net/encodings/{}.tiktoken"


def cached_sha256(name):
    """tiktoken keeps each downloaded file under the SHA-1 of its address."""
    d = os.environ.get("TIKTOKEN_CACHE_DIR") or os.environ.get(
        "DATA_GYM_CACHE_DIR") or os.path.join(tempfile.gettempdir(),
                                              "data-gym-cache")
    key = hashlib.sha1(URL.format(name).encode()).hexdigest()
    try:
        with open(os.path.join(d, key), "rb") as f:
            return hashlib.sha256(f.read()).hexdigest()
    except OSError:
        return "not in the cache"


def split_point(t):
    s = len(t) * 9 // 10
    while s < len(t) and t[s] & 0xC0 == 0x80:
        s += 1
    return s


def piece(b):
    try:
        return b.decode("utf-8").replace(" ", "_").replace("\n", "⏎")
    except UnicodeDecodeError:
        return "‹" + " ".join(str(x) for x in b) + "›"


def main(argv):
    held = "--held-out" in argv
    show = "--show" in argv
    texts = [a for a in argv if not a.startswith("--")]
    print(f"tiktoken {tiktoken.__version__}")
    encs = []
    for name in ENCODINGS:
        e = tiktoken.get_encoding(name)
        encs.append(e)
        print(f"{name}: {e.n_vocab} pieces, file sha256 {cached_sha256(name)}")
    for p in texts:
        t = open(p, "rb").read()
        if held:
            t = t[split_point(t):]
        elif t.count(b"\n") <= 1:
            t = t.rstrip(b"\r\n")
        s = t.decode("utf-8")
        n, c, w = len(t), len(s), len(s.split())
        label = os.path.basename(p) + (" (its last 10%)" if held else "")
        words = "word" if w == 1 else "words"
        print(f"{label}: {n} bytes, {c} characters, {w} {words}")
        for e in encs:
            ids = e.encode(s, disallowed_special=())
            k = len(ids)
            print(f"  {e.name}: {k} tokens, {n / k:.3f} bytes a token, "
                  f"{c / k:.3f} characters a token, {k / w:.3f} tokens a word")
            if show:
                print("    " + "|".join(
                    piece(e.decode_single_token_bytes(i)) for i in ids))


if __name__ == "__main__":
    main(sys.argv[1:])
