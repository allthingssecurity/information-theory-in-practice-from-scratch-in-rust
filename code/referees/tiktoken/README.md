# The tiktoken referee (chapter 11, optional)

Chapter 11 checks taar's tokenizer against a public one: OpenAI's tiktoken,
whose `cl100k_base` and `o200k_base` cuttings are the ones its library maps to
GPT-4 and GPT-4o. tiktoken is never a dependency of taar; it runs in a Python
environment of its own, outside the book's checkout, and only for this check.
Its counts are **version-dependent**: the chapter quotes tiktoken 0.14.0.

What this folder holds:

- `count.py`: tiktoken's tokens for each text named, with bytes, characters
  and words a token (`--held-out` cuts each text's last 10%; `--show` prints
  the tokens).
- `flores.py`: the Hindi token premium on the FLORES-200 sentences that
  Petrov and colleagues used (an optional second check; FLORES-200 is
  downloaded by you, 25 MB, and never kept in the repository).
- `requirements.txt`: the pinned version, `tiktoken==0.14.0`.

## Step 1: a scratch environment, outside the checkout

From the folder that holds your checkout (not inside it), with python3 3.9 or
newer:

```
python3 -m venv tiktoken-venv
tiktoken-venv/bin/pip install -r infotheory-book/code/referees/tiktoken/requirements.txt
```

(If your checkout has another name, use it in place of `infotheory-book`.)
On Debian and Ubuntu, `python3 -m venv` needs one more package first; without
it, it stops with "ensurepip is not available":

```
sudo apt install python3-venv
```

(`sudo` because it installs a system package; on a Mac nothing more is
needed.)

The first run of `count.py` downloads the two encoding files from
openaipublic.blob.core.windows.net, 1.7 MB and 3.6 MB, and tiktoken checks
each against the SHA-256 it carries:

- `cl100k_base`: `223921b76ee99bde995b7ff738513eef100fb51d18c93597a113bcffe865b2a7`
- `o200k_base`: `446a9538cb6c348e3516120d7c08b09f57c36495e2acfffe59a5bf8b0cfb1a2d`

`count.py` prints the SHA-256 of the files it used. They stay in tiktoken's
cache folder (set `TIKTOKEN_CACHE_DIR` to choose it), never in the checkout.

## Step 2: the counts the chapter quotes

Stand in `code/` of your checkout:

```
../../tiktoken-venv/bin/python referees/tiktoken/count.py --held-out data/english.txt data/hindi.txt
../../tiktoken-venv/bin/python referees/tiktoken/count.py ch11-why-hindi-costs-more/bulletin-en.txt ch11-why-hindi-costs-more/bulletin-hi.txt
../../tiktoken-venv/bin/python referees/tiktoken/count.py --show ch11-why-hindi-costs-more/gpt-4o-hi.txt ch11-why-hindi-costs-more/gpt-4o-en.txt
```

With Python 3.14 (Ubuntu 26.04's), each command first prints two lines,
`RuntimeWarning: Unexpected value in sys.prefix` and the same for
`sys.exec_prefix`, because the path to the environment's python holds `..`.
They change no count.

`sh code/ch11-why-hindi-costs-more/run.sh` runs the same steps when it is
given this environment's python:
`TIKTOKEN_PYTHON=../tiktoken-venv/bin/python sh code/ch11-why-hindi-costs-more/run.sh`
(from the checkout's root). Without it, run.sh skips this step and says so.

## Step 3 (optional): Petrov and colleagues' FLORES-200 sentences

Download `https://dl.fbaipublicfiles.com/nllb/flores200_dataset.tar.gz`
(25,585,843 bytes on 2026-12-17; licence CC BY-SA 4.0) into a scratch folder
outside the checkout, unpack it there (`tar xzf flores200_dataset.tar.gz`), and
from `code/`:

```
../../tiktoken-venv/bin/python referees/tiktoken/flores.py ../../flores200_dataset
```

It also counts with `r50k_base` (one more download, 0.8 MB), the encoding of
GPT-2's tokenizer, which Petrov and colleagues measured too. The chapter's
run is `results/raw/ch11-flores.txt`; `sh code/ch11-why-hindi-costs-more/run.sh`
repeats it when `FLORES` names the unpacked folder.
