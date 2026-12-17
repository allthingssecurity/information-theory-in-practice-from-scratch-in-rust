//! taar: Hindi for wire, and for a telegram.
//!
//! The library the book "Information Theory in Practice: Compression and
//! the Bits Behind LLMs, from Scratch in Rust" builds, one chapter at a time: a surprise
//! meter, entropy counters, Huffman and arithmetic coders, counting models
//! and a small neural network used as compressors, a tokenizer, a sampler,
//! a quantizer and a noisy wire. The standard library only, no other crate.
//!
//! Chapter 1 adds the first measuring module, the surprise meter
//! (`surprise`), beside the book's texts (`data`) and the offline tutor
//! (`quiz`). Chapter 2 averages the surprises into one number for a whole
//! text, its entropy (`entropy`). Chapter 3 counts each letter after the
//! letters before it and plays Shannon's guessing game (`context`). Chapter 4
//! turns counts into a code and writes a file with it (`huffman`). Chapter 5
//! codes a whole message as one stretch of the number line, so a letter can
//! cost a fraction of a bit (`arith`). Chapter 6 gives that coder a model
//! that learns the counts of what came before as it goes, at both ends
//! (`model`). Chapter 7 codes a text with chances counted from something
//! else and measures what that costs: the cross-entropy and the KL
//! divergence, in bits and in nats (`xent`). Chapter 8 says those bits as a
//! perplexity, a number of equally likely choices, per byte, per character
//! and per word, and converts one into another (`ppl`). Chapter 9 trains a
//! small network to guess the next byte from the 8 bytes before it, by
//! stepping downhill, and prices held-out text with it (`net`). Chapter 10
//! hands that network's chances to chapter 5's coder and writes files with
//! them, the same at both ends to the last binary digit (`netzip`). Chapter
//! 11 learns a tokenizer by merging the commonest pair of pieces, and
//! measures what its cutting costs each language (`bpe`). Chapter 12 turns
//! a model's chances into text, one seeded draw at a time, with a dial on
//! how much each draw gambles and a watermark a counter can find
//! (`sample`). Chapter 13 compares two networks' chances byte by byte in KL
//! (`kl`), trains a small student on a big network's chances (`distil`),
//! and nudges a network toward a reward on a KL leash (`tune`). Chapter 14
//! stores a network in fewer bits a weight, a small whole number a weight
//! and one scale a block, and codes those numbers by how common each is
//! (`quant`). Chapter 15 measures what one thing tells about another from a
//! two-way table, the mutual information (`mi`), shows how many bits a
//! matcher that picks a partner among N can show (`matcher`), and reads a
//! small network's layers in bins as it learns (`plane`). Chapter 16 sends
//! binary digits down a wire that flips some of them, adds digits back on
//! purpose so that the far end can find and mend the flips (`wire`), and
//! trains the network with its slopes sent as signs (`signs`). Chapter 17
//! follows a model's bits a byte as it reads more text and fits the curve's
//! floor (`floor`), prints long texts from short programs (`printer`), and
//! measures one text through every measure of the book, side by side
//! (`bill`). It is learning code: not audited, and not meant for anyone's real data.

#![forbid(unsafe_code)]

pub mod arith;
pub mod bill;
pub mod bpe;
pub mod context;
pub mod data;
pub mod distil;
pub mod entropy;
pub mod floor;
pub mod huffman;
pub mod kl;
pub mod matcher;
pub mod mi;
pub mod model;
pub mod net;
pub mod netzip;
pub mod plane;
pub mod ppl;
pub mod printer;
pub mod quant;
pub mod quiz;
pub mod sample;
pub mod signs;
pub mod surprise;
pub mod tune;
pub mod wire;
pub mod xent;

/// The version `taar --version` prints.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
