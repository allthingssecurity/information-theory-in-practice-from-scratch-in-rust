# The book's texts

Two novels, one English and one Hindi, both in the public domain. The
repository does not ship them; one script downloads, checks and cleans them:

```
sh code/data/fetch.sh
```

It needs only `sh`, `curl`, `awk`, `tr`, `sed` and `shasum` (or
`sha256sum`). The first run downloads about 3 MB and takes about 6 minutes,
because Wikisource asks programs to fetch one page at a time, slowly. The
downloads stay in `code/data/raw/`, so a second run takes a second.

| File | Bytes | Characters | What it is |
|---|---|---|---|
| `english.txt` | 737,914 | 728,714 | *Pride and Prejudice*, Jane Austen, 1813 |
| `hindi.txt` | 1,106,879 | 433,989 | *सेवासदन* (*Sevasadan*), Premchand, 1919 |

## Where they come from

**english.txt.** Project Gutenberg eBook #1342,
<https://www.gutenberg.org/ebooks/1342>, the plain-text file
<https://www.gutenberg.org/cache/epub/1342/pg1342.txt>. The script keeps the
lines between Gutenberg's `*** START OF ...` and `*** END OF ...` markers,
turns Windows line endings into Unix ones and drops blank lines at either
end. Nothing else is changed.

**hindi.txt.** Hindi Wikisource's proofread transcription of the 1919 book,
<https://hi.wikisource.org/wiki/सेवासदन>. The script fetches the book's
scanned pages 6 to 299 (`पृष्ठ:सेवासदन.djvu/6` and on; pages 1 to 5 are the
title and front matter), each at the fixed revision listed in
`sevasadan-pages.tsv` (page, revision, SHA-256 of its wikitext). A revision
never changes, so every reader gets the same bytes. Two of the pages are
blank in Wikisource (56 and 256: the scan is missing there).

The script then turns the wikitext into plain text: it drops each page's
header and footer (proofreading status, running head), keeps chapter
numbers and verses, keeps the printed word where a proofreader marked a
misprint, keeps paragraphs (a blank line between two), and joins a page that
ends mid-paragraph to the next with a space.

Why scanned pages and not Wikisource's chapter pages: the chapter pages
show whole scanned pages, and from chapter 21 on their page ranges overlap,
so the same paragraphs appear up to four times (the lab probe found that
about 60% of the joined chapter pages were repeats). Fetching each scanned
page once avoids that.

## Licences

- **Pride and Prejudice** was published in 1813; Jane Austen died in 1817.
  Project Gutenberg's page for the book says "Public domain in the USA",
  and the text is in the public domain everywhere. The Project Gutenberg
  licence and trademark apply to copies that keep the Project Gutenberg
  name; the script removes the header and footer that carry them.
- **सेवासदन** was first published in 1919; Premchand died in 1936. The
  Wikisource page carries the `{{PD-India}}` notice: public domain in India
  (60 years after the author's death) and in the United States (published
  before 1931). Wikisource's site licence (CC BY-SA 4.0) covers the
  transcription work; the book credits Hindi Wikisource and its
  proofreaders, and quotes only short passages.

## The checks

`fetch.sh` compares every download and both finished texts with the SHA-256
the book was measured with:

| What | SHA-256 |
|---|---|
| `raw/pg1342.txt` (Gutenberg, 772,386 bytes, downloaded 2026-12-17) | `3f6bb9d6f78e0293b56acd4714dd68cb7d6d1d293402031ce9d5a216bcaf9d75` |
| `english.txt` | `ec5006ab5edb21cf0ee304712665ef03a8a96bc5ef2e8bb70877dca86973d79c` |
| `raw/sevasadan.wiki` (294 pages joined, 1,152,787 bytes) | `37ab9a2baf36ca91b18cb836852a2f692ec8400715b4254e0de047fb86720872` |
| `hindi.txt` | `0c312c7a6aa5f2806e619fd4f4a9c2b2741b886a82c0bf740b86c57b3ca104ea` |

If Project Gutenberg changes its file one day, the script says so and goes on
(`STRICT=1 sh code/data/fetch.sh` stops instead); the numbers you measure
will then differ a little from the book's.

## The held-out split

A model is scored on text it has not learned from. The book's rule, for both
texts:

- the first 90% of the bytes is for learning, the last 10% for testing;
- the split is at byte `n * 9 / 10` (`n` the file's size in bytes, the
  division rounded down), moved forward to the start of the next character
  so that no Devanagari character is cut in two.

| File | Split at byte | Held-out bytes |
|---|---|---|
| `english.txt` | 664,122 | 73,792 |
| `hindi.txt` | 996,191 | 110,688 |

`taar::data::split_point` computes it. A compressor's score on the held-out
part is the size of the whole file compressed minus the size of the first
90% compressed: the bits it spends on the last 10% once it has seen the rest.
