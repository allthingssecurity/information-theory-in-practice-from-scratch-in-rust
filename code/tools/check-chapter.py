#!/usr/bin/env python3
"""Check a chapter against the book's mechanical rules (STYLE.md, WRITERS.md).

  - the ladder: no term that TERMS.md says a LATER chapter teaches (its Check
    regex) in this chapter's prose, outside code blocks and outside the final
    bridge line (the last non-blank line of the file);
  - story, not commands: at most MAX_PROMPTS prompts (lines starting with
    "$ " inside code blocks);
  - no empty emphasis (STYLE.md, No empty emphasis): no sentence that vouches
    for itself ("the referees are real", "nothing is faked", "honestly",
    "genuine", "truly", "crucial", "robust", "let's", "simply", ...),
    case-insensitive; allowed only in code blocks, inline code, text inside
    double quotation marks (a person's words, a quoted source) and quotation
    blockquotes (not the "For the curious", "Go deeper" and "Guess first"
    boxes);
  - banned words, everywhere outside code (the series' slop list: "is real",
    "honest", "genuinely", "byte for byte", "read aloud", "out loud", "the
    real thing" among them), em dashes, CI / GitHub Actions / Windows / WSL /
    Docker claims (a line that says a system was "not tried" makes no claim,
    and passes);
  - times is x: a bare "x" between numbers in prose ("3 x 4") must be
    written with the times sign, "3 × 4" (STYLE.md, Maths without fear);
  - calm, not a thriller (STYLE.md): a bit flip on Kabir's link and a
    watermark are told calmly: no "countdown", "ticking", "nightmare",
    "terrifying", "lurking"... (a quoted, attributed source in a blockquote
    may keep its own words);
  - self-contained (STYLE.md, Self-contained): an earlier book of the series
    ("the LLM book", "the scale book", ember, mela as a book) is named only
    inside the chapter's one "Go deeper (optional)" box, never as something
    the reader must have read; at most one Go deeper box a chapter;
  - Devanagari only in string data and output: not in an inline-code span
    that also holds code (an ASCII letter outside "..."), STYLE.md;
  - the trademarks (STYLE.md, The voice, The names): never "official",
    "certified", "endorsed" or "approved" next to OpenAI, GPT, Llama,
    llama.cpp, tiktoken, gzip, xz, zstd, Gutenberg, Wikisource or taar, and
    never "drop-in" or "compatible" as a label;
  - the scope also covers STYLE.md's list ("write a GPT", "mini-GPT", "our
    language model", ...); attention, transformer, KV cache and
    decoder-only more than once a chapter are reported as a warning to
    reread, not a failure;
  - no sudo: no "$ sudo ..." prompt (the book needs none);
  - commands the reader types use full tool paths: no prompt that sources
    code/lab/env.sh (". lab/env.sh", "source ...env.sh");
  - the scope (the author's rule): the book measures the bits in language
    models, it does not teach how to build one; outside a "For the curious"
    box, no "build an LLM", "train your own LLM", "transformer from
    scratch", "full LLM", and no attention as an architecture term
    ("attention layer", "attention head", "self-attention"). Saying what "a
    language model" or "an LLM" outputs is fine;
  - the tutor (TUTOR.md): MIN_GUESS to MAX_GUESS
    "> **Guess first.**" boxes, and a question bank code/quiz/chNN.txt with
    QUIZ_MIN to QUIZ_MAX questions (code/quiz/README.md);
  - no home paths (/Users/..., /home/...), and not this machine's login name
    or host name (read from the environment when the check runs), anywhere;
  - the header (between the "# N. Title" line and the first "## " section):
    no "Prerequisites:" line, at most 2 backticked paths, a "What you need:"
    paragraph, the repository written as [text]({{REPO}}) (never typed out)
    and `git checkout chNN` with this chapter's number (STYLE.md);
  - a "Tested on:" list that is a real Markdown list: a blank line after
    "Tested on:", then "- " items, the last line of the list being the
    <!-- LINUX-VERIFY --> marker; with --final, no marker left (the Linux
    verifier replaces it with a "- " line, VERIFY.md);
  - the chapter's by-hand numbers have a script: code/chNN-*/byhand.py exists
    (WRITERS.md, "Every number by hand, then by python3");
  - with --final, short equations ("x = 3", "3 × 4") written with ordinary
    spaces around "=" or "×": the end sweep turns those spaces into
    non-breaking ones (U+00A0) so the PDF never splits them at a line end.

The reader check ("could a reader who has read only chapters 1..N-1 follow
every sentence?") is a reread by a person; this script only catches what a
regular expression can.

Usage: python3 code/tools/check-chapter.py [--final] [chNN-*.md ...]   (default: every chapter)
Exit status 1 if any problem is found.
"""
import getpass
import glob
import os
import re
import socket
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
MAX_PROMPTS = 5
MIN_GUESS, MAX_GUESS = 2, 4   # "> **Guess first.**" boxes a chapter (TUTOR.md)
QUIZ_MIN, QUIZ_MAX = 6, 10   # questions in code/quiz/chNN.txt

BANNED = re.compile(
    r"\b(obviously|clearly|trivially|"
    r"of course|it is easy to see|surfaces?|surfaced|leverage|landscape|realm|tapestry|"
    r"unlock|empower|(?<!test )harness|intricate|pivotal|paramount|myriad|plethora|embark|testament|game-changer|"
    r"cutting-edge|state-of-the-art|military-grade|in conclusion|in summary|"
    r"buckle up|under the hood|at its core|key takeaway|bottom line|magic(?! (number|value|bytes|string))|navigate|"
    r"elevate|foster|boasts|nuanced|holistic|ecosystem|quantum-proof|unbreakable|unhackable|bulletproof|"
    r"anonymous(ly)?|anonymity|untraceable|invisible online|"
    # the series' slop list (memory: no slop wording), banned even in quotes
    r"is real|are real|honest(ly)?|genuine(ly)?|byte[- ]for[- ]byte|read aloud|reads? (it |this |them )?aloud|"
    r"out loud|the real thing|"
    # STYLE.md, for this book also
    r"elegant(ly)?|magical|the model (understands|knows|thinks))\b", re.I)
# No empty emphasis (STYLE.md): a sentence that vouches for itself instead of stating the fact. Allowed in code,
# inline code, "double-quoted" words (a person speaking, a quoted source) and quotation blockquotes.
EMPTY = re.compile(
    r"\b((is|are|was|were|it[’']s|that[’']s)( all| both| really| very)? real\b(?![-/])|real deal|not a toy|"
    r"nothing (here |in this \w+ )?(is|was|has been) (faked|fake|made up|staged|invented|simulated)|"
    r"truly|crucial(ly)?|seamless(ly)?|robust(ly|ness)?|powerful|journey|"
    r"dive into|diving into|dive in|deep dive|delve[sd]?|delving|let[’']s|let us|it[’']s worth noting|worth noting|"
    r"important to note|simply|trust me|rest assured|make no mistake|needless to say|it goes without saying|"
    r"really works|actually works|bit[- ]for[- ]bit|word[- ]for[- ]word|letter[- ]for[- ]letter|to the (last )?byte|down to the (last )?(byte|bit)|every single|said aloud)\b", re.I)
QUOTED = re.compile(r'"[^"\n]*"|\u201c[^\u201d\n]*\u201d')
# Calm, not a thriller (STYLE.md): a flipped bit is caught by a check digit doing its job; nobody lurks. A quoted,
# attributed source in a blockquote may keep its own words.
SCARE = re.compile(r"\b(they are watching|someone is watching|being watched|prying eyes|lurk\w*|sinister|"
                   r"spy|spies|spying|snoop\w*|evil hackers?|big brother|surveillance state|countdown|ticking|"
                   r"time bomb|race against time|terrifying|scary|devastating|nightmare|catastroph\w*|"
                   r"apocalypse)\b", re.I)
# Self-contained (STYLE.md): an earlier book only inside a "Go deeper (optional)" box.
EARLIER = re.compile(r"\b(the|my|our|an?) (earlier |previous |last |other )?(TLS|PQ|post-quantum|MPC|ZK|zero-knowledge|"
                     r"messenger|Signal|VPN|WireGuard|crypto(graphy)?|SSH|io_uring|TCP(/IP)?|JVM|LLM|"
                     r"inference(-engine)?|eBPF|OS|git|kernel[- ]modules?|DB|database|emulator|scale|scalable[- ]servers?|"
                     r"million[- ]connections) book\b|\bas (we )?(built|saw|learned|did) in\b|"
                     r"\b(read|see|reuse[sd]?|from) (pouch|veil|bedrock|hush|mum|huddle|conch|platodb|cortado|ember|"
                     r"dunlin|twig|mela)\b", re.I)
BOX = re.compile(r"^>\s*\*\*(Go deeper \(optional\)|For the curious|Guess first)")
CURIOUS = re.compile(r"^>\s*\*\*For the curious")
DEEPER = re.compile(r"^>\s*\*\*Go deeper \(optional\)\.\*\*")
# The trademarks (STYLE.md, The voice, The names): products are named descriptively; taar is never official,
# endorsed or a drop-in for anything. "beats xz on this novel" is a measured fact.
_MARKS = r"(OpenAI|GPT(-\w+)?|Llama|llama\.cpp|tiktoken|gzip|xz|zstd|bzip2|Gutenberg|Wikisource|taar)"
TRADEMARK = re.compile(r"\b(official|certified|endorsed|approved) " + _MARKS + r"\b|"
                       r"\b" + _MARKS + r"[- ](certified|approved|endorsed|compatible)\b|\bdrop-in\b", re.I)
# The scope (the author's rule): no promise to build or train a whole LLM, no transformer internals.
# The coordinator's list and STYLE.md's (Scope) together: these fail; WARN_SCOPE words are only reported when a
# chapter uses them more than once (STYLE.md: at most once a chapter, as the name of what published models are).
SCOPE = re.compile(r"\b(build(ing)?|train(ing)?|writ(e|ing)) (an?|your( own)?|our( own)?) "
                   r"(LLMs?|large language models?|GPT|transformer)\b|\byour own (LLM|GPT|transformer|language model)\b|"
                   r"\b(transformer|GPT|LLM)s? from scratch\b|\b(mini|nano|tiny)[- ]?(GPT|LLM|transformer)\b|"
                   r"\bour (LLM|language model)\b|\bfull LLMs?\b|\b(self-attention|attention (layer|head)s?)\b", re.I)
WARN_SCOPE = re.compile(r"\battention\b|\btransformers?\b|\bKV[- ]cache\b|\bdecoder-only\b", re.I)
# STYLE.md: Devanagari never in a code identifier (string data and output may hold it)
DEVA_IDENT = re.compile(r"`[^`]*[\u0900-\u097f][^`]*`")   # then: an ASCII letter outside "..." in that span
GUESS = re.compile(r"^>\s*\*\*Guess first\.\*\*")

# This machine's login name and host name (STYLE.md: never in text, results or PDFs).
_ME = [n for n in {getpass.getuser(), socket.gethostname().split(".")[0]} if n and len(n) >= 3]
ME = re.compile(r"\b(" + "|".join(map(re.escape, _ME)) + r")\b", re.I) if _ME else None
CLAIMS = re.compile(r"\bCI\b|GitHub Actions|\bworkflows?\b|\bWindows\b|\bWSL2?\b|\bDocker\b")
# "Windows was not tried" is the opposite of a claim.
NOT_TRIED = re.compile(r"\bnot tried\b|\bnot (been )?(run|tested)\b", re.I)
HOME = re.compile(r"/Users/|/home/")
EMDASH = "\u2014"
TIMES_X = re.compile(r"\b\d[\d,.]*\s?x\s?\d")        # "3 x 4": write "3 × 4"
ENV_SH = re.compile(r"(^|\s)(\.|source)\s+\S*env\.sh\b")  # a reader's prompt sources env.sh
# a short equation with ordinary spaces: "x = 3", "3 × 4", "[x] = 7" (--final)
SHORT_EQ = re.compile(r"(?<![\w\u00a0\])])([\w\[\]]{1,5}) ([=×]) ([\w\[\]]{1,5})(?![\w\u00a0\[(])")
MARKER = "<!-- LINUX-VERIFY"
FINAL = False   # --final: the Linux verifier has replaced the marker
# a backticked path in the header: has a slash or ends in a file extension
PATH = re.compile(r"`([^`\s]*/[^`]*|[^`\s]+\.[A-Za-z]{1,5})`")


def load_terms():
    """{chapter: [(term, regex), ...]} from TERMS.md's tables."""
    terms, ch = {}, None
    path = os.path.join(ROOT, "TERMS.md")
    if not os.path.exists(path):
        print("note: no TERMS.md yet; the ladder (later-chapter terms) is not checked", file=sys.stderr)
        return terms
    for line in open(path):
        m = re.match(r"^## Chapter (\d+)\b", line)
        if m:
            ch = int(m.group(1))
            continue
        if ch is None or not line.startswith("|") or line.startswith("|---"):
            continue
        cells = [c.strip() for c in re.split(r"(?<!\\)\|", line.strip())[1:-1]]
        if len(cells) < 3 or cells[0] == "Term":
            continue
        # | Term | Chapter | Plain definition | Where | Check |: the Check regex is the last cell
        check = cells[-1].strip("`").replace("\\|", "|")
        if check:
            terms.setdefault(ch, []).append((cells[0], re.compile(check, re.I)))
    return terms


def prose_lines(lines):
    """(line number, text, in_code) for every line."""
    code = False
    for i, line in enumerate(lines, 1):
        if line.startswith("```"):
            code = not code
            yield i, line, True
            continue
        yield i, line, code


def strip_inline_code(s):
    return re.sub(r"`[^`]*`", "", s)


def check_tested_on(name, lines):
    """'Tested on:' then a blank line, then '- ' items; the list ends with the
    LINUX-VERIFY marker until the Linux verifier replaces it (STYLE.md)."""
    at = [i for i, l in enumerate(lines) if l.startswith("Tested on")]
    if not at:
        return [f"{name}: no 'Tested on:' list"]
    i = at[0]
    if i + 1 >= len(lines) or lines[i + 1].strip():
        return [f"{name}:{i + 1}: no blank line after 'Tested on:' (the build flattens the list)"]
    items, j = [], i + 2
    while j < len(lines) and (lines[j].startswith(("- ", "  ")) or lines[j].startswith(MARKER)):
        items.append(lines[j])
        j += 1
    if not any(l.startswith("- ") for l in items):
        return [f"{name}:{i + 1}: 'Tested on:' is not followed by a '- ' list"]
    verified = any(l.startswith("- Linux:") for l in items)   # the Linux verifier replaced the marker
    if not FINAL and not verified and not items[-1].startswith(MARKER):
        return [f"{name}:{i + 1}: the 'Tested on' list must end with the line {MARKER} -->"]
    return []


def check_quiz(name, n):
    """The chapter's question bank: code/quiz/chNN.txt with QUIZ_MIN to QUIZ_MAX questions, each with an id, an
    ask, an answer and an accept line (the full parser is taar's own: `taar quiz chNN --list`)."""
    path = os.path.join(ROOT, "code", "quiz", f"ch{n:02d}.txt")
    if not os.path.exists(path):
        return [f"{name}: no question bank code/quiz/ch{n:02d}.txt (code/quiz/README.md)"]
    text = "\n".join(l for l in open(path, encoding="utf-8").read().split("\n") if not l.lstrip().startswith("#"))
    blocks = [b for b in re.split(r"\n\s*\n", text) if b.strip()]
    problems = []
    for b in blocks:
        keys = {m.group(1).lower() for m in re.finditer(r"^(\w+):", b, re.M)}
        missing = {"id", "ask", "answer", "accept"} - keys
        if missing:
            first = b.strip().split("\n")[0][:40]
            problems.append(f"code/quiz/ch{n:02d}.txt: the question starting {first!r} has no " + ", ".join(sorted(missing)))
        m = re.search(r"^id:\s*(\S+)", b, re.M)
        if m and not m.group(1).startswith(f"ch{n:02d}-"):
            problems.append(f"code/quiz/ch{n:02d}.txt: id {m.group(1)} does not start with ch{n:02d}-")
    if not QUIZ_MIN <= len(blocks) <= QUIZ_MAX:
        problems.append(f"code/quiz/ch{n:02d}.txt: {len(blocks)} questions (want {QUIZ_MIN} to {QUIZ_MAX})")
    return problems


def check(path, terms):
    name = os.path.basename(path)
    m = re.match(r"ch(\d\d)-", name)
    n = int(m.group(1)) if m else None
    lines = open(path).read().split("\n")
    last = max((i for i, l in enumerate(lines, 1) if l.strip()), default=0)
    problems, prompts = [], 0
    in_deeper = in_box = False
    deeper_boxes = guesses = scope_warn = 0
    in_curious = False
    later = [(c, t, rx) for c, lst in terms.items() if n and c > n for t, rx in lst]
    for i, line, code in prose_lines(lines):
        where = f"{name}:{i}"
        if HOME.search(line):
            problems.append(f"{where}: home path")
        if ME and ME.search(line):
            problems.append(f"{where}: this machine's login or host name")
        if EMDASH in line:
            problems.append(f"{where}: em dash")
        if code:
            if line.startswith("$ "):
                prompts += 1
                cmd = line.split("$ ", 1)[1]
                if re.match(r"sudo\b", cmd):
                    problems.append(f"{where}: 'sudo': the book needs none (STYLE.md, A story, not a lab log)")
                if ENV_SH.search(line[2:]):
                    problems.append(f"{where}: a reader's command sources env.sh; give the tool's full path "
                                    f"(WRITERS.md, Commands in the text)")
            continue
        text = strip_inline_code(line)
        for w in BANNED.finditer(text):
            problems.append(f"{where}: banned word {w.group(0)!r}")
        # quotation blockquotes and double-quoted words may keep their own words; the boxes may not
        if line.startswith(">"):
            in_box = in_box or bool(BOX.match(line))   # a box lasts until the first line without ">"
        else:
            in_box = False
        if not line.startswith(">") or in_box:
            for w in EMPTY.finditer(QUOTED.sub("", text)):
                problems.append(f"{where}: no empty emphasis: {w.group(0)!r} (STYLE.md: state the fact instead)")
        if not line.startswith(">"):   # a quoted, attributed source may use its own words
            for w in SCARE.finditer(text):
                problems.append(f"{where}: calm, not a thriller: {w.group(0)!r} (STYLE.md)")
        if line.startswith(">"):
            in_curious = in_curious or bool(CURIOUS.match(line))
        else:
            in_curious = False
        if not in_curious:
            scope_warn += len(WARN_SCOPE.findall(text))
            for w in (w for w in DEVA_IDENT.finditer(line) if re.search(r"[A-Za-z_]", QUOTED.sub("", w.group(0)))):
                problems.append(f"{where}: Devanagari inside inline code with an identifier {w.group(0)!r} "
                                f"(STYLE.md: Devanagari only in string data and output)")
            for w in SCOPE.finditer(text):
                problems.append(f"{where}: {w.group(0)!r}: out of scope (the book measures the bits in language "
                                f"models, it does not teach building one); only inside a 'For the curious' box")
        if line.startswith(">"):
            if DEEPER.match(line):
                deeper_boxes += 1
            if GUESS.match(line):
                guesses += 1
            in_deeper = in_deeper or bool(DEEPER.match(line))
        else:
            in_deeper = False
        if not in_deeper:
            for w in EARLIER.finditer(text):
                problems.append(f"{where}: {w.group(0)!r}: an earlier book only inside a "
                                f"'> **Go deeper (optional).**' box (STYLE.md, Self-contained)")
        for w in TRADEMARK.finditer(text):
            problems.append(f"{where}: {w.group(0)!r}: trademark rule (STYLE.md, The voice, The names)")
        for w in TIMES_X.finditer(text):
            problems.append(f"{where}: {w.group(0)!r}: times is \u00d7, never x")
        if FINAL:
            for w in SHORT_EQ.finditer(re.sub(r"\]\([^)]*\)", "]", text)):
                problems.append(f"{where}: short equation {w.group(0)!r} with ordinary spaces "
                                f"(use U+00A0 so the PDF keeps it on one line)")
        for w in CLAIMS.finditer(text if not NOT_TRIED.search(text) else ""):
            problems.append(f"{where}: CI/Windows claim {w.group(0)!r}")
        if i == last:
            continue  # the one-line bridge may name the next idea
        # terms are checked in inline code too ("`satp`"), but not inside link targets
        text = re.sub(r"\]\([^)]*\)", "]", line)
        for c, t, rx in later:
            hit = rx.search(text)
            if hit:
                problems.append(f"{where}: {hit.group(0)!r} is taught in chapter {c} ({t}); "
                                f"only the final bridge line may name it")
    # the header: after the title, before the first section
    top = next((i for i, l in enumerate(lines) if l.startswith("## ")), len(lines))
    header = lines[1:top]
    for i, line in enumerate(header, 2):
        if re.match(r"\s*(\*\*)?Prerequisites:", line):
            problems.append(f"{name}:{i}: 'Prerequisites:' header line (use **What you need:** and "
                            f"**Where the code is.**, STYLE.md)")
        if re.search(r"https?://github\.com|\]\(https?://", line):
            problems.append(f"{name}:{i}: repository address typed out; write [text]({{{{REPO}}}})")
    htext = "\n".join(header)
    if n and not re.search(r"\*\*What you need:\*\*", htext):
        problems.append(f"{name}: no '**What you need:**' paragraph in the header")
    if n and "]({{REPO}})" not in htext:
        problems.append(f"{name}: the header has no [the book's repository]({{{{REPO}}}}) link")
    if n and f"git checkout ch{n:02d}" not in htext:
        problems.append(f"{name}: the header does not say `git checkout ch{n:02d}`")
    paths = [p for l in header for p in PATH.findall(l)]
    if len(paths) > 2:
        problems.append(f"{name}: {len(paths)} backticked paths in the header (at most 2): " + ", ".join(paths[:5]))
    if scope_warn > 1:
        print(f"warning: {name}: attention / transformer / KV cache / decoder-only {scope_warn} times outside the "
              f"For the curious boxes (STYLE.md: at most once a chapter); reread", file=sys.stderr)
    if deeper_boxes > 1:
        problems.append(f"{name}: {deeper_boxes} 'Go deeper (optional)' boxes (at most one a chapter)")
    if n:
        problems += check_tested_on(name, lines)
        if not glob.glob(os.path.join(ROOT, "code", f"ch{n:02d}-*", "byhand.py")):
            problems.append(f"{name}: no code/ch{n:02d}-*/byhand.py recomputing the by-hand numbers")
        if not MIN_GUESS <= guesses <= MAX_GUESS:
            problems.append(f"{name}: {guesses} '> **Guess first.**' box(es) (want {MIN_GUESS} to {MAX_GUESS})")
        problems += check_quiz(name, n)
    if FINAL and any(MARKER in l for l in lines):
        problems.append(f"{name}: {MARKER} --> marker still there (VERIFY.md: replace it with the Linux line)")
    if prompts > MAX_PROMPTS:
        problems.append(f"{name}: {prompts} host '$ ' prompts (at most {MAX_PROMPTS})")
    if n and not re.search(r"^## \d+\.\d+ What we learned", "\n".join(lines), re.M):
        problems.append(f"{name}: no '## N.k What we learned' section")
    return problems, prompts


def main():
    global FINAL
    args = sys.argv[1:]
    if "--final" in args:
        FINAL = True
        args.remove("--final")
    files = args or sorted(glob.glob(os.path.join(ROOT, "ch[0-9][0-9]-*.md")))
    terms = load_terms()
    total = 0
    for f in files:
        problems, prompts = check(f, terms)
        for p in problems:
            print(p)
        print(f"{os.path.basename(f)}: {prompts} prompt(s), {len(problems)} problem(s)")
        total += len(problems)
    print(f"{len(files)} chapter(s), {total} problem(s)")
    sys.exit(1 if total else 0)


if __name__ == "__main__":
    main()
