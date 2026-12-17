#!/bin/sh
# Downloads the book's two texts, checks them, and cleans them:
#   code/data/english.txt  Pride and Prejudice (Jane Austen, 1813), from
#                          Project Gutenberg (#1342), its licence header
#                          and footer removed
#   code/data/hindi.txt    सेवासदन (Sevasadan, Premchand, 1919), from Hindi
#                          Wikisource: the 294 proofread scanned pages of
#                          the book, each at a fixed revision
# Sources, licences and the held-out split: code/data/README.md.
#
#   sh code/data/fetch.sh
#
# Needs only sh, curl, awk, tr and sed (and shasum or sha256sum). The
# first run downloads about 3 MB and takes about 6 minutes: Wikisource asks
# programs to fetch slowly, so the script waits a second between pages. A
# second run reuses the downloads in code/data/raw/ and takes a second.
#
# Every download is checked against the SHA-256 the book was measured
# with. If Project Gutenberg has changed its file since, the script says so
# and goes on (STRICT=1 makes it stop): your numbers will then differ a
# little from the book's. The Wikisource pages are fixed revisions, which
# never change.
set -eu

HERE=$(cd "$(dirname "$0")" && pwd)
RAW=$HERE/raw
STRICT=${STRICT:-0}
UA="book-text-fetch/1.0 (one-time download of a public-domain book)"

EN_URL=https://www.gutenberg.org/cache/epub/1342/pg1342.txt
EN_RAW_SHA=3f6bb9d6f78e0293b56acd4714dd68cb7d6d1d293402031ce9d5a216bcaf9d75
EN_SHA=ec5006ab5edb21cf0ee304712665ef03a8a96bc5ef2e8bb70877dca86973d79c
HI_PAGES=$HERE/sevasadan-pages.tsv
HI_URL='https://hi.wikisource.org/w/index.php?action=raw&oldid='
HI_RAW_SHA=37ab9a2baf36ca91b18cb836852a2f692ec8400715b4254e0de047fb86720872
HI_SHA=0c312c7a6aa5f2806e619fd4f4a9c2b2741b886a82c0bf740b86c57b3ca104ea

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d ' ' -f 1
  else
    shasum -a 256 "$1" | cut -d ' ' -f 1
  fi
}

# get URL FILE: download to FILE.part, then rename (an interrupted run
# never leaves half a file under the real name). curl retries on 429.
get() {
  curl -sSfL --retry 6 --retry-delay 10 -A "$UA" -o "$2.part" "$1"
  mv "$2.part" "$2"
}

# check FILE SHA WHAT: say whether FILE is the copy the book measured.
check() {
  got=$(sha256 "$1")
  if [ "$got" = "$2" ]; then
    echo "  ok: $3 (sha256 ${got%"${got#????????????}"}...)"
  else
    echo "  NOTE: $3 differs from the copy the book measured" >&2
    echo "        expected sha256 $2" >&2
    echo "        got      sha256 $got" >&2
    echo "        your numbers will differ a little from the book's" >&2
    [ "$STRICT" = 1 ] && exit 1
  fi
  return 0
}

mkdir -p "$RAW/sevasadan"

# --- English: Project Gutenberg #1342 ---
echo "english: Pride and Prejudice, Project Gutenberg #1342"
[ -s "$RAW/pg1342.txt" ] || get "$EN_URL" "$RAW/pg1342.txt"
check "$RAW/pg1342.txt" "$EN_RAW_SHA" "the Gutenberg download"
# Keep the lines between "*** START OF ..." and "*** END OF ..." (the
# Gutenberg licence lets anyone use the text without its name and licence
# once they are removed), Unix line endings, no blank lines at either end.
tr -d '\r' <"$RAW/pg1342.txt" |
  awk '/^\*\*\* END OF/ { exit } on { print } /^\*\*\* START OF/ { on = 1 }' |
  awk 'NF { s = 1 } s { l[++n] = $0 }
       END { while (n > 0 && l[n] ~ /^[ \t]*$/) n--
             for (i = 1; i <= n; i++) print l[i] }' |
  sed '1s/^[[:space:]]*//' >"$HERE/english.txt.part"
mv "$HERE/english.txt.part" "$HERE/english.txt"
check "$HERE/english.txt" "$EN_SHA" "english.txt"

# --- Hindi: सेवासदन, Hindi Wikisource, one scanned page at a time ---
echo "hindi: सेवासदन, Hindi Wikisource ($(grep -c . "$HI_PAGES") pages)"
n=0
while read -r page rev sum; do
  f=$RAW/sevasadan/$(printf '%03d' "$page").wiki
  if [ ! -f "$f" ] || [ "$(sha256 "$f")" != "$sum" ]; then
    get "$HI_URL$rev" "$f"
    n=$((n + 1))
    [ $((n % 25)) = 0 ] && echo "  $n pages downloaded"
    sleep 1
    if [ "$(sha256 "$f")" != "$sum" ]; then
      echo "  page $page (revision $rev) is not the revision the book used" >&2
      [ "$STRICT" = 1 ] && exit 1
    fi
  fi
done <"$HI_PAGES"
# One file of every page's wikitext, in order, so one hash covers them all.
cut -f 1 "$HI_PAGES" | while read -r page; do
  cat "$RAW/sevasadan/$(printf '%03d' "$page").wiki"
  printf '\n\f\n'           # a form feed marks the end of a scanned page
done >"$RAW/sevasadan.wiki"
check "$RAW/sevasadan.wiki" "$HI_RAW_SHA" "the Wikisource pages"

# Wikitext to plain text. Each page is: a header and a footer between
# <noinclude> tags (the page's proofreading status and its running head),
# then the text, with a few templates: {{c|...}} and {{center|...}} centre
# a chapter number or a verse, {{gap}} indents, {{SIC|as printed|correction}}
# keeps the printed word, {{rh|...}} is a running head. The text keeps its
# paragraphs (a blank line between two); a page that ends mid-paragraph
# runs on into the next with a space.
LC_ALL=C awk '
function untemplate(s,    out, i, j, k, body, name, arg) {
  # innermost templates first: find a "}}", then the last "{{" before it
  while ((j = index(s, "}}")) > 0) {
    i = 0
    for (k = index(s, "{{"); k > 0 && k < j; ) {
      i = k
      k = index(substr(s, i + 2), "{{")
      if (k > 0) k += i + 1
    }
    if (i == 0) { s = substr(s, 1, j - 1) substr(s, j + 2); continue }
    body = substr(s, i + 2, j - i - 2)
    name = body; arg = ""
    if ((k = index(body, "|")) > 0) { name = substr(body, 1, k - 1); arg = substr(body, k + 1) }
    gsub(/^[ \t]+|[ \t]+$/, "", name); name = tolower(name)
    out = ""               # gap, rh, page break and anything else: no text
    if (name == "c" || name == "center" || name == "left" || name == "right" || name == "sic") {
      out = arg            # the first argument only: {{c|४४||}} is "४४"
      if ((k = index(arg, "|")) > 0) out = substr(arg, 1, k - 1)
    }
    s = substr(s, 1, i - 1) out substr(s, j + 2)
  }
  return s
}
function clean(s,    i, j) {
  while ((i = index(s, "<noinclude>")) > 0) {
    j = index(substr(s, i), "</noinclude>")
    if (j == 0) { s = substr(s, 1, i - 1); break }
    s = substr(s, 1, i - 1) substr(s, i + j - 1 + 12)
  }
  gsub(/\{\{ *gap *\}\}?/, "", s)               # an indent (once typed with one brace)
  s = untemplate(s)
  gsub(/\[\[[^]]*\]\]/, "", s)                  # categories and links
  gsub(/<section[^>]*>/, "", s)
  gsub(/<br *\/?>/, "\n", s)
  gsub(/<\/?(poem|center|small|big)[^>]*>/, "", s)
  gsub(/&nbsp;/, " ", s)
  gsub(/'\'''\'''\''|'\'''\''/, "", s)          # bold and italic marks
  gsub(/[ \t]+\n/, "\n", s)                     # spaces at line ends
  gsub(/^[ \t\n]+|[ \t\n]+$/, "", s)            # blank lines at either end
  return s
}
BEGIN { RS = "\f" }
{
  sub(/^\n/, ""); page = clean($0)
  if (page == "") next
  # a page that opens with a chapter number or a verse starts a paragraph
  if (text != "" && (prev ~ /\n$/ || $0 ~ /^(<noinclude>.*<\/noinclude>)?[ \t]*\{\{ *([cC]|center|gap)[|}]/))
    text = text "\n\n" page
  else if (text != "")
    text = text " " page
  else
    text = page
  prev = $0
}
END {
  gsub(/\n\n\n+/, "\n\n", text)
  print text
}' "$RAW/sevasadan.wiki" >"$HERE/hindi.txt.part"
mv "$HERE/hindi.txt.part" "$HERE/hindi.txt"
check "$HERE/hindi.txt" "$HI_SHA" "hindi.txt"

for t in english hindi; do
  printf '  %s.txt: %s bytes\n' "$t" "$(wc -c <"$HERE/$t.txt" | tr -d ' ')"
done
echo "done: code/data/english.txt and code/data/hindi.txt"
