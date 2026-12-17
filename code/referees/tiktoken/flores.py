#!/usr/bin/env python3
"""Chapter 11, optional: Petrov and colleagues' token premium for Hindi
(NeurIPS 2023), measured again with tiktoken on the same FLORES-200
sentences. FLORES-200 is not in the book's repository (CC BY-SA 4.0, 25 MB);
README.md says where to download it.

    python flores.py FLORES_DIR      (the folder flores200_dataset)

For each split and encoding: the Hindi sentences' tokens over the English
sentences' tokens, totals over the split, and the characters of each.
"""
import os
import sys

import tiktoken


def main(d):
    print(f"tiktoken {tiktoken.__version__}")
    for split, ext in [("dev", "dev"), ("devtest", "devtest")]:
        en = open(os.path.join(d, split, f"eng_Latn.{ext}"), encoding="utf-8").read().splitlines()
        hi = open(os.path.join(d, split, f"hin_Deva.{ext}"), encoding="utf-8").read().splitlines()
        print(f"{split}: {len(en)} sentences; characters, English "
              f"{sum(map(len, en))}, Hindi {sum(map(len, hi))}")
        for name in ["r50k_base", "cl100k_base", "o200k_base"]:
            e = tiktoken.get_encoding(name)
            te = sum(len(e.encode(s)) for s in en)
            th = sum(len(e.encode(s)) for s in hi)
            print(f"  {name}: English {te} tokens, Hindi {th}: {th / te:.3f} times")


if __name__ == "__main__":
    main(sys.argv[1])
