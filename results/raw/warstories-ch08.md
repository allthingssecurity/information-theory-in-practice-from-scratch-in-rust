# War stories, chapter 8

## The Mac's `wc -w` finds 64 more Hindi words than python3

What happened. The referee for the word count was meant to be `wc -w` on the
held-out last 10% of each text. On the English text it agreed with taar and
with python3's `str.split()`: 12,893 words. On the Hindi text taar and
python3 counted 8,850 words; the Mac's `wc -w` counted 8,914.

The evidence (the author's Mac, macOS 27.2.1, `/usr/bin/wc` from text_cmds-201,
the shell's locale a UTF-8 one):

```
$ tail -c 110688 data/hindi.txt | wc -w
    8914
$ tail -c 110688 data/hindi.txt | LC_ALL=C wc -w
    8850
$ printf 'बैठकर' | wc -w
       2
$ printf 'बैठकर' | LC_ALL=C wc -w
       1
$ printf 'ठ' | od -An -tu1
 224 164 160
```

The cause. The first line that disagreed held one word that `wc -w` counted
as two, बैठकर (baithkar, "having sat"). Its third letter is ठ (tha), stored in
UTF-8 as the bytes 224 164 160. Byte 160 is the no-break space in the older
one-byte Latin-1 table, and in the UTF-8 locale the Mac's `wc` treats that
byte as a space, so it ends a word inside a Devanagari letter. With
`LC_ALL=C` no byte above 127 is a space and the count is 8,850, the same as
taar's and python3's. The held-out Hindi text has 83 ठ; a ठ at the start or
end of a word splits nothing, which is why the difference is 64 words and not
83.

What the book does. run.sh runs `LC_ALL=C wc -w`, and the README says so.
GNU wc on Linux decodes the characters first and gives 8,850 without it.

On Linux, `LC_ALL=C` works the other way round (the Linux check, Ubuntu
26.04 arm64, 2026-12-17, `results/raw/ch08-linux.txt`):

```
$ tail -c 110688 data/hindi.txt | gnuwc -w                  (GNU coreutils 9.7, C.UTF-8)
8850
$ tail -c 110688 data/hindi.txt | LC_ALL=C gnuwc -w
8914
$ printf 'बैठकर' | LC_ALL=C gnuwc -w
2
$ tail -c 110688 data/hindi.txt | wc -w                     (Ubuntu's default wc, uutils 0.8.0)
8850
$ tail -c 110688 data/hindi.txt | LC_ALL=C wc -w
8850
```

GNU wc 9.7 in the C locale reads byte 160 as a space too, as the Mac's does in
UTF-8. Ubuntu 26.04's `wc` is uutils by default, which counts 8,850 either
way, so run.sh's check passed there; on a Linux whose `wc` is GNU's it would
print 8914. The README now tells a Linux reader to leave `LC_ALL=C` out. The
chapter uses the story once, as evidence that "a word" is a choice a program
makes, and that two programs can cut the same text into different numbers of
pieces.

## Perplexities that disagreed in the fifth digit

What happened. The first `byhand.py` computed the telegram's perplexity a word
from the total printed by taar, 209.478 bits over 12 words, and got 179,858;
taar printed 179,863.

The cause. taar raised 2 to its unrounded bits a word, 17.45650...; the
printed total is rounded to three decimals, and at 17 bits a word a change of
0.0005 bits in the total moves the perplexity by about 5. A perplexity
magnifies every rounding of its bits: each 0.001 bit a piece is 0.07% of the
perplexity.

What the book does. taar's tables raise 2 to the bits a piece as printed, to
three decimals (`ppl::printed`), so that a reader who types 2^17.457 into a
calculator gets the printed 179,920. The chapter says that a perplexity is
reported from its bits, and that a large one is only as exact as the bits it
came from.
