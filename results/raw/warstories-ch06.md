# Chapter 6 war stories

## The telegram that started in the middle of the novel (2026-12-17)

**What happened.** The first version of `taar ctx --from TEXT MESSAGE` let the model read the novel and then went on
coding the telegram as if it were the novel's next 63 bytes. Row 1 of the slow-motion table printed the context
`"ON.?"`: the last bytes of the novel's file (the printer's line ends "LONDON." and a newline), with M after them.

**The evidence.** The row's `known` column showed four bytes known for the telegram's first letter, which has nothing
before it. Coded alone, the same telegram started from `""`.

**The cause.** `encode` took the whole history (novel plus message) as its text, so the message's first contexts
were the novel's last bytes. The fix: `encode` and `decode` take a model that has already read TEXT (`Adaptive::read`)
and code MESSAGE from an empty context; the test `both_ends_read_the_same_text_first` in `taar/src/model.rs` checks
that the decoder, given the same reading, gets the message back and that reading the book first makes it cheaper.
After the fix, row 1 is `""` and M costs 5.589 bits (`results/raw/ch06-telegram.txt`). A real sender and receiver
would start a new message the same way: both know where it begins.

## How fine the line should be (2026-12-17)

**What happened.** The first build shared the blended chances out over 2^24 marks and gave 1.984 bits a byte on the
novel at order 4, where the lab probe had 1.978 (research/lab-probe.md).

**The evidence.** Same model, same text, only the number of marks changed: 2^12 gave 2.033 bits a byte, 2^16 − 256
gave 1.978, 2^20 gave 1.981, 2^24 gave 1.984 (scratch runs, not kept). The python3 referee, pricing each byte by
its blended chance with no rounding at all, gives 1.985 (`results/raw/ch06-referee.txt`).

**The cause.** Every byte keeps a floor of 1 mark so that none is impossible. On a coarse line that floor is a large
share and the bytes the model is sure of lose too much; on a fine line the floor is tiny and a byte the row has
never seen is charged nearly the full escape price, which on this text is a little too high. At 2^16 marks the
floor adds just enough to the never-seen bytes. taar keeps 2^16 − 256 (256 marks for the floors, 65,280 shared out),
so the most a byte can cost is 16 bits. The chapter states the rule and the ceiling; it does not tune the escape
further, because a better escape rule is not chapter 6's subject.
