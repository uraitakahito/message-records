#!/usr/bin/env perl
# 作ったドキュメント（docs/book/）の図の印を、Archify で描いた SVG（docs/figures/<名>.svg）に差し替える。
# ci/docs-build.sh が、ドキュメントを作った後・検索の索引を作る前に、docs/ の中で呼ぶ。
#   原稿の印: <figure data-archify="<名>"></figure>（英語バージョンでは、訳（docs/po/en.po）が <名>-en に替える）
#   埋めた形: <figure class="archify-figure"><svg …>…</svg></figure>（色は docs/theme/site.css がドキュメントの色に結ぶ）
# 落ちる時: 印の SVG が無い・SVG の頭の注の hash が元（<名>.draft と <名>.json）の今の中身と違う（描き直し忘れ）・
# 差し替えられない印が残った。CI は Archify を取りに行かない（commit した SVG を埋めるだけ）。
# 元の書き方と描き直し方は、docs/src/development.md の「ドキュメントを直す」の「図」。
use strict;
use warnings;
use Digest::SHA qw(sha256_hex);

# file を、byte のまま読む（字に直さない。印も SVG の決まった所も ASCII なので、byte のまま差し替えられる）。
sub slurp {
    my ($path) = @_;
    open(my $in, '<:raw', $path) or die "$path を読めない: $!\n";
    local $/;
    my $bytes = <$in>;
    close($in);
    return $bytes;
}

# 名の図の SVG を読み、頭の注の hash が元の file と合うかを見て、ドキュメントに埋める形にして返す。
my %figures;
sub figure {
    my ($name, $lang) = @_;
    return $figures{"$name $lang"} //= do {
        my $path = "figures/$name.svg";
        -f $path or die "図の印 data-archify=\"$name\" の SVG（docs/$path）が無い\n";
        my $svg = slurp($path);
        $svg =~ s/\s+\z//;
        # 頭の注「元: <file の名…> sha256:<hash>」は roster figure svg が書く。hash は、file の名の順に「名・改行・中身・改行」をつないだ物から取る。
        my ($names, $hash) = $svg =~ /<!-- \xE5\x85\x83: ([A-Za-z0-9 ._-]+) sha256:([0-9a-f]{64}) -->/
            or die "docs/$path に、元の file の注（sha256）が無い（roster figure svg で描いた物を置く）\n";
        my $now = sha256_hex(join('', map { "$_\n" . slurp("figures/$_") . "\n" } split(/ /, $names)));
        $now eq $hash or die "docs/$path が、元（$names）より古い。roster figure svg で描き直して、元と一緒に commit する\n";
        # 根の svg だけを直す: 英語バージョンでは lang を en に。字が 9px を割らない幅（描く幅の 0.9 倍）より縮めない（狭い画面では横に送る）。
        $svg =~ s{^(<svg\b[^>]*>)}{
            my $root = $1;
            $root =~ s/ lang="ja"/ lang="$lang"/;
            $root =~ s/max-width:(\d+)px/sprintf('max-width:%dpx;min-width:%dpx', $1, int($1 * 0.9))/e;
            $root;
        }e or die "docs/$path が <svg で始まらない\n";
        "<figure class=\"archify-figure\">$svg</figure>";
    };
}

my $count = 0;
for my $book (['book', 'ja'], ['book/en', 'en']) {
    my ($dir, $lang) = @$book;
    for my $page (glob("$dir/*.html")) {
        my $html = slurp($page);
        my $found = ($html =~ s{<figure\s+data-archify=["']?([a-z0-9-]+)["']?\s*>\s*</figure>}{figure($1, $lang)}ge);
        $html !~ /<figure\b[^>]*\bdata-archify=/ or die "$page に、差し替えられない図の印が残った（印は <figure data-archify=\"<名>\"></figure> の 1 行で書く）\n";
        next unless $found;
        open(my $out, '>:raw', $page) or die "$page に書けない: $!\n";
        print {$out} $html;
        close($out) or die "$page に書けない: $!\n";
        $count += $found;
    }
}
print "図（Archify）を $count か所に埋めた\n";
