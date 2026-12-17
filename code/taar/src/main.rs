//! taar: one program, one subcommand per idea. A chapter adds its command
//! as one more row of COMMANDS; nothing else here changes.

use std::process::ExitCode;

/// A subcommand: it gets the words after its name and returns a message
/// for the reader if it fails.
type Run = fn(&[String]) -> Result<(), String>;

/// (name, one line of help, the function). Chapters add rows here.
const COMMANDS: &[(&str, &str, Run)] = &[
    (
        "arith",
        "arithmetic coding: a file coded and read back (chapter 5)",
        taar::arith::main,
    ),
    (
        "ctx",
        "a context model that learns as it goes, and the coder (chapter 6)",
        taar::model::main,
    ),
    (
        "entropy",
        "the average surprise of a text, in bits a symbol (chapter 2)",
        taar::entropy::main,
    ),
    (
        "floor",
        "bits a byte as a model reads more, and the floor (chapter 17)",
        taar::floor::main,
    ),
    (
        "guess",
        "the next letter, given the letters before it (chapter 3)",
        taar::context::main,
    ),
    (
        "huff",
        "a Huffman code: its table, a file coded and read back (chapter 4)",
        taar::huffman::main,
    ),
    (
        "match",
        "pairs matched in albums of N: the bits shown, log₂ N - L (chapter 15)",
        taar::matcher::main,
    ),
    (
        "mi",
        "what one thing tells about another: mutual information (chapter 15)",
        taar::mi::main,
    ),
    (
        "plane",
        "a small network's layers read in bins: I(X;T), I(T;Y) (chapter 15)",
        taar::plane::main,
    ),
    (
        "ppl",
        "bits said as a perplexity, per byte, character or word (chapter 8)",
        taar::ppl::main,
    ),
    (
        "train",
        "a small network that guesses the next byte, trained (chapter 9)",
        taar::net::main,
    ),
    (
        "netzip",
        "a file coded by the network's chances, and read back (chapter 10)",
        taar::netzip::main,
    ),
    (
        "bill",
        "one text through every measure, side by side (chapter 17)",
        taar::bill::main,
    ),
    (
        "bpe",
        "a tokenizer learned by merging pairs: BPE (chapter 11)",
        taar::bpe::main,
    ),
    (
        "distil",
        "a small student network trained on a teacher's chances (chapter 13)",
        taar::distil::main,
    ),
    (
        "kl",
        "two networks' chances compared: KL a byte, both ways (chapter 13)",
        taar::kl::main,
    ),
    (
        "quant",
        "a network stored in fewer bits a weight: KL and size (chapter 14)",
        taar::quant::main,
    ),
    (
        "print",
        "short programs that print long texts (chapter 17)",
        taar::printer::main,
    ),
    (
        "quiz",
        "the chapter's questions, offline: taar quiz ch01",
        taar::quiz::main,
    ),
    (
        "sample",
        "text drawn from a model's chances, by a dial (chapter 12)",
        taar::sample::main,
    ),
    (
        "surprise",
        "the surprise of each message or letter, in bits (chapter 1)",
        taar::surprise::main,
    ),
    (
        "tune",
        "a network nudged by a reward, on a KL leash (chapter 13)",
        taar::tune::main,
    ),
    (
        "wire",
        "a wire that flips binary digits, and codes against it (chapter 16)",
        taar::wire::main,
    ),
    (
        "xent",
        "a text coded with another text's chances: cross-entropy, KL (chapter 7)",
        taar::xent::main,
    ),
];

fn usage() {
    println!(
        "taar {}: surprise, codes and models, measured",
        taar::VERSION
    );
    println!();
    println!("usage: taar COMMAND [ARGS...]");
    println!();
    for (name, help, _) in COMMANDS {
        println!("  {name:<10} {help}");
    }
    println!("  {:<10} print the version", "--version");
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("help" | "-h" | "--help") => {
            usage();
            ExitCode::SUCCESS
        }
        Some("--version" | "-V" | "version") => {
            println!("taar {}", taar::VERSION);
            ExitCode::SUCCESS
        }
        Some(name) => match COMMANDS.iter().find(|c| c.0 == name) {
            Some((_, _, run)) => match run(&args[1..]) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("taar {name}: {e}");
                    ExitCode::from(1)
                }
            },
            None => {
                eprintln!("taar: no command {name:?} (try: taar help)");
                ExitCode::from(2)
            }
        },
    }
}
