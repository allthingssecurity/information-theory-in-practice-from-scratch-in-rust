# War stories, chapter 16

## A Huffman file that seemed to lose half the novel to one flip

What happened. The first plan for section 16.1 was a table of one flipped
digit in four files: the plain novel, chapter 4's Huffman file, chapter 6's
`.ctx` file and gzip's. Chapter 4 had flipped a digit of its Huffman file
and found 2 wrong bytes. Flipping binary digit 800,000 (byte 100,000 of
the file) instead, and comparing the decoded text with the novel place by
place, `taar wire --compare` reported:

```
flipped: binary digit 800000 of 3370888, in byte 100000: 00000111 became 00000110
bytes that differ: 549597 of 737914; the first is byte 173822
from the first to the end: 564093 bytes, 549597 of them differ
english.txt  e? How could his|will be disregarded? Why did not you seek l
hf.txt       e? How could his|will be disresseoded? Why did not you seek
```

The evidence. The snippet shows "disregarded" read as "disresseoded":
one more letter than the original, and the text after it is the novel's
own. Comparing the decoded text at place k with the novel at place k − 1,
over 2,000 bytes after the damage, every one of the 2,000 matches; at the
same place (shift 0) only 45 do.

The cause. The flip moved the codeword boundaries for a few codewords, so
the decoder wrote one byte more before it found the boundaries again. A Huffman code finds its feet again, as chapter
4 said, but the text after the damage is shifted by one byte, and a
place-by-place comparison counts every shifted byte as wrong. The decoder
stops after the novel's length, so the last byte is lost.

What we did. Section 16.1 does not use a Huffman file; it quotes chapter
4's 2-byte result, where the flip did not change the count of bytes, and
says a Huffman code finds its feet again at the next codeword boundary.
`wire --compare` is place by place and says so in its output ("bytes that
differ"); for a `.ctx` file the comparison is fair, because the decoder
writes exactly the novel's length and nothing realigns.

## The wreck reads like Austen

What happened. Decoding the coded telegram with one flipped digit did not
give noise. It gave "MANY HAPPY RETURNS OF THE DAY STOP 15 TODAY THAT YOUNG
LAD, REJ" and, sent through the wire, "MANY HAPPY EVEN ELIZABETH RAPTURE".

The cause. After the flip the decoder still turns each stretch of the
number line into the byte the model's chances give it, and the model had
read the novel in capitals: the most likely continuations are the novel's
words. A corrupted context-coded file decodes into fluent text from the
model's own training, which is why the damage is hard to see by eye. The
chapter uses it in section 16.1.

## Signs without a memory got worse as they trained

What happened. In the prototype, with the block's average size as an
`f32`, chapter 10's small network trained with its slopes sent as signs
and no memory ended at 3.661 bits a byte with blocks of 32, 3.436 with
blocks of 256, and 3.083 with blocks of 4,096: bigger blocks, a coarser
size, did better. With the fp16 size the book uses, blocks of 256 end at
3.450 and blocks of 32 at 3.613 (`ch16-signs-forget.txt`,
`ch16-yourturn.txt`). Every no-memory run reached its best held-out bits
early (3.020 at step 6,000 for blocks of 256) and then rose.

The cause, as far as the runs show. Without the memory the rounding error
of a slope that changes slowly is nearly the same every step, so it adds
up instead of cancelling. A closer size does not help, because the sign
still throws away the same thing. The chapter reports the numbers and
this reading; it does not claim a general law about block sizes.
