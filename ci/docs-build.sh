#!/usr/bin/env bash
# このドキュメント（docs/）を作る: 日本語を docs/book/ に、英語を docs/book/en/ に、検索の索引を docs/book/pagefind/ に。
# 「API」のページ（OpenAPI と、手で書いた決まり）を docs/book/api-reference/ と docs/book/en/api-reference/ に。
# 要る道具（PATH に）: mdbook・mdbook-mermaid・mdbook-gettext・perl・pagefind_extended か pagefind。
# --no-index: 検索の索引（pagefind）だけを作らず、その検査も飛ばす（pagefind の無い手元で、roster push が push の前に流すため。CI は付けない）。
# バージョンは .github/workflows/docs.yml の env。手元での入れ方は docs/src/development.md の「ドキュメントを直す」。
set -euo pipefail
# mdbook build は、みな ci/mdbook-build.sh で流す（作る間に ERROR・WARN の行が出たら落とす。下で cd するので、先に道を取る）。
ci=$(cd "$(dirname "$0")" && pwd)
# macOS の bash 3.2 は、set -u の誤り（未定義の変数）で止まると、EXIT の trap を持つ script を 0 で終わらせる
# （trap の $? も 0）。落ちたのに通ったと見えないよう、finish で終えた時のほかは 0 を 1 に替える（ci/gen.sh と同じ形。t-4qug）。
finished=false
finish() {
  finished=true
  exit 0
}
index=1
if [ "${1:-}" = "--no-index" ]; then index=0; fi
cd "$(dirname "$0")/../docs"

rm -rf book
# 原文（日本語）は site の root に出る。
"$ci/mdbook-build.sh"
# 訳は /<言葉>/ に出る。po/<言葉>.po に訳の無い所は、原文のまま出る。
MDBOOK_BOOK__LANGUAGE=en MDBOOK_OUTPUT__HTML__SITE_URL=/message-records/en/ "$ci/mdbook-build.sh" -d book/en
# 図の印（<figure data-archify="<名>"></figure>）を、Archify で描いた SVG（docs/figures/<名>.svg）に差し替える。
# SVG が無い・元（下書きと JSON）より古いと、ここで落ちる。
perl ../ci/docs-figures.pl

if [ "$index" = 1 ]; then
  # 日本語を語に切れるのは extended の方（Homebrew と npm の pagefind は extended）。
  # 印刷用のページ（全部の章が 1 枚）・目次だけのページ・404 は、索引に入れない。作る間だけ脇へ除ける。
  pagefind=$(command -v pagefind_extended || command -v pagefind) || {
    echo "pagefind（pagefind_extended か pagefind）が PATH に無い。入れ方は docs/src/development.md の「ドキュメントを直す」（brew install pagefind）。" >&2
    exit 1
  }
  aside=$(mktemp -d)
  trap 'status=$?; rm -rf "$aside"; if [ "$status" = 0 ] && ! $finished; then echo "NG: 途中で止まった（上の誤りを見る）" >&2; exit 1; fi' EXIT
  for dir in . en; do
    mkdir -p "$aside/$dir"
    mv book/"$dir"/{print,toc,404}.html "$aside/$dir/"
  done
  "$pagefind"
  for dir in . en; do
    mv "$aside/$dir"/*.html book/"$dir"/
  done
fi

# 「API」のページ（docs/api-reference/。Redoc が描く）を、日本語は book/api-reference/、英語は book/en/api-reference/ に置く。
# Redoc と OpenAPI は日本語の側に 1 つだけ置き、英語のページはそれを読む。mdBook の外のページで、検索の索引の後に置く
# （中身は browser の中で Redoc が描くので、索引に入れても題しか引けない）。同じ道には、目次の「API」の章
# （docs/src/api-reference/index.md。手で書いた決まりを include した物）を mdBook が描いてあり、索引はそれから作ってある。
# それを、ここで Redoc のページで置き換える（検索で当たった人は、Redoc のページへ来る）。
# Redoc は ci/docs-redoc.sh が置いた物のままか（手で直していないか）を、先に見る。OpenAPI が定義と合うかは ci/gen.sh --check が見る。
../ci/docs-redoc.sh --check
mkdir -p book/api-reference book/en/api-reference
cp -R api-reference/index.html api-reference/init.js api-reference/style.css api-reference/message-records.openapi.json api-reference/redoc book/api-reference/
cp api-reference/en/index.html book/en/api-reference/index.html
# 手で書いた決まり（docs/api-guide/src/guide.md）を、日本語と英語（po/en.po の訳）の Markdown にして、ページの隣に置く。
# init.js が OpenAPI の頭の説明（info.description）に入れ、Redoc が描く。章の link（../cli.html など）は、ページから見た道で書いてある。
(
  cd api-guide
  rm -rf book
  "$ci/mdbook-build.sh"
  MDBOOK_BOOK__LANGUAGE=en "$ci/mdbook-build.sh" -d book/en
)
cp api-guide/book/guide.md book/api-reference/guide.md
cp api-guide/book/en/guide.md book/en/api-reference/guide.md

# 出した物に、要る物があるか。
# api.html は、前の「API の仕様」の章の道を「API」のページへ送るだけの物（book.toml の output.html.redirect）。
for f in index.html run.html cli.html api.html glossary.html db.html en/index.html en/run.html en/cli.html en/glossary.html en/db.html en/api.html \
  api-reference/index.html api-reference/guide.md api-reference/message-records.openapi.json api-reference/redoc/redoc.standalone.js \
  en/api-reference/index.html en/api-reference/guide.md; do
  [ -s "book/$f" ] || { echo "docs/book/$f が無い" >&2; exit 1; }
done
if [ "$index" = 1 ]; then
  for f in pagefind/pagefind.js pagefind/pagefind-ui.js; do
    [ -s "book/$f" ] || { echo "docs/book/$f が無い" >&2; exit 1; }
  done
  for lang in ja en; do
    ls book/pagefind/pagefind."$lang"_*.pf_meta >/dev/null 2>&1 || { echo "検索の索引に $lang が無い" >&2; exit 1; }
  done
fi
# 英語バージョンの本文に、日本語が残っていないか（訳の項に出ない所: コードの塊の中の字など）。
if perl -CSD -0777 -ne '
    next unless m{<main>(.*?)</main>}s;
    (my $text = $1) =~ s/<[^>]+>//g;
    for (split /\n/, $text) { if (/[\p{Hiragana}\p{Katakana}\p{Han}]/) { print "$ARGV: $_\n"; $n = 1 } }
    END { exit !$n }' book/en/*.html; then
  echo "英語バージョンに、日本語が残っている（上の行）。訳すか、原文を英字で書く。" >&2
  exit 1
fi
# 「API」のページの英語の決まり（Markdown）も同じ。
if perl -CSD -ne 'if (/[\p{Hiragana}\p{Katakana}\p{Han}]/) { print "$ARGV: $_"; $n = 1 } END { exit !$n }' book/en/api-reference/guide.md; then
  echo "英語バージョンの「API」のページの決まりに、日本語が残っている（上の行）。docs/po/en.po で訳す。" >&2
  exit 1
fi
echo "docs/book に作った"
finish
