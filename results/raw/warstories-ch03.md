# Chapter 3 war stories

## The F3 that was not too good (2026-12-17)

**What happened.** The plan (OUTLINE.md, chapter 3, and research/lab-probe.md §2) expected the novel's count with
two letters known (Shannon's F3) to come out "too good" against Shannon's 3.1 bits a letter, because a novel is
too little text, and the chapter was to show overfitting with that number. taar counts 2.573 bits a letter
(`results/raw/ch03-shannon.txt`), 0.53 below Shannon.

**The evidence.** Counted on the first 90% of the novel (623,069 letters in Shannon's 27) and scored on the
held-out last 10% (69,419 letters), the count with two letters known holds: only 26 held-out letters were never
seen after their two letters, and the others cost 2.563 bits a letter against 2.575 on the training text
(`results/raw/ch03-heldout.txt`; python3's referee gives the same numbers, `results/raw/ch03-referee.txt`). An
overfitted count does worse on new text; this one does slightly better.

**The cause.** 2.573 is a fair number for this novel. The gap to 3.1 is about the two sources, not about too little
text: Shannon's F3 came from Pratt's 1942 trigram tables of general English, which left out triples that bridge
two words and were patched "by the following rough formula", and Shannon calls the value "less reliable than the
previous numbers" (research/notes-ch03.md). The novel's triples are counted directly, word-bridging ones included,
in one author's book.

**Where too good does show.** From three letters known on, the held-out test finds letters the counts never saw:
287 of 69,419 with three known, 4,601 with five, 34,529 (about half) with nine. With nine known and counted on the
whole novel, taar gives 0.529 bits a letter (`results/raw/ch03-order9.txt`), below Shannon's lower bound of 0.6
for a person who knew 99 letters. The chapter uses nine letters as its "too good" example and tells the F3 story
as it was measured.

## The telegram's TODAY (2026-12-17)

Guessed with up to three letters known (`results/raw/ch03-telegram-3.txt`), the D, A and Y of TODAY were never
seen after their letters, though TODAY is an everyday word. The cause: Austen writes "to-day" (9 times in the
novel) and never "today", so a space, T, O is followed by a hyphen in the novel and never by D. The counts know
only their own text's habits.

## A test that assumed the wrong row (2026-12-17)

The test `knowing_the_letter_before` first used the text AABB repeated five times and expected 1 bit a letter with
one letter known. It failed. The last window of the text ends on B, so the row after B held one fewer pair than the
row after A, and the weighted average came out just under 1. Ending the test text with one more A makes the two
rows equal; the count was right and the test's arithmetic was wrong.
