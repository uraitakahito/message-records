# 変えたこと

バージョンごとに、API の形（[docs/api-guide/src/guide.md](docs/api-guide/src/guide.md) と、定義から作る OpenAPI）が替わったかを書く。0.8.x までは、API のバージョンの数も書いた。

## 5.1.3

API の版: 無い。API の形は変わらない。`GET /api/backup` が、browser の中のページからの要求を断り、`HEAD` ではバックアップを作らなくなった（t-w33t。artifact-shelf 2.2.3・castlist 6.5.2・local-issues 0.2.1 と同じ形）。DB の移行は無い。

- `GET /api/backup` は、`Sec-Fetch-Site` が無いか `none`（人が URL を打った）の時だけバックアップを作る。`Origin` の付いた要求と、`Sec-Fetch-Site` が `none` でない値（`same-origin`・`same-site`・`cross-site`・知らない値・空・`none` と並んだ値）の要求は、作る前に 403 `Forbidden`（文 `backup-from-page`。日本語は「browser の中のページからのバックアップの頼みは受けない」）で断る。前は断らず、ほかの site のページや 127.0.0.1 の別の口のページが `<img src="http://127.0.0.1:8806/api/backup">` を繰り返し読ませると、そのたびに DB をまるごと `VACUUM INTO` で写していた（中身はそのページから読めないが、CPU と volume の書き込みを使う）。`curl`・roster・CLI はどちらの header も付けないので、今どおり取れる。
- `HEAD /api/backup` は、バックアップを作らずに header（`Content-Type: application/vnd.sqlite3`・`Content-Disposition`）だけを返す（前は GET と同じに作ってから本文を捨てていた）。守りの層が `HEAD` を `GET` に替える時に印を付け、手の道がそれを見る。
- 試験: `tests/backup.rs` に、読む接続をみな握ったまま断る答えが待たずに返る（作ろうとしていない）こと・`HEAD` が header だけを返すこと・`none` は今どおり返ることを足した。`tests/locales.rs` に文の写し。
- docs: API の手引きの手の道と守りの層の表。

## 5.1.2

API の版: 無い。API の形は変わらない。

- docs の CLI・DB の作り・用語集・「動かす」のページから、ページと file を 3.0.0 で artifact-shelf に移したという説明を消した（日本語と英語）。今の message-records を読む人には要らない説明だった。古い DB や写しを扱う時に要る説明（移行 0003 が落とす表など）は残した。動きは変わらない。

## 5.1.1

API の版: 無い。API の形は変わらない。

- docs の概要のページから、ページと file を 3.0.0 で artifact-shelf に移したという段落を消した（日本語と英語）。今の message-records を読む人には要らない説明だった。動きは変わらない。
- docs の「動かす」の「確かめる」に、ほかの container から名 `message-records.box` が引けるまで待つ項を足した（Apple Container の時。起こし直した後、DNS が新しい IP を答えるまで 1 分を超えることがある）。

## 5.1.0

API の版: 無い。答えの欄と、同じ物の新しい名を足しただけなので、呼ぶ側は変えなくてよい（前の名もそのまま受け、そのまま返す）。

利用者の役職名を Product Manager から CEO に替える（t-pdu8 の段 C1。読む側が新旧の両方を読む段）。この版は、新しい名を受けて読み、前の名でも返す。前の名をやめるのは後の版。

- 答えた時刻の欄に、新しい名 `ceoInputAt` を足した（前の名 `pmInputAt` と同じ物）。`PutMessage` の本文はどちらの名でも受ける: 片方ならそれ、両方が同じ時刻ならそれ、違えば 400 `ValidationException`（文 `input-at-conflict`。何も替えない）。記録（`PutMessage` の答え・`ListMessages` の行・新着の知らせ `message-record`）には、値のある時、両方の名に同じ値を載せる（5.0.x までを読む呼び手のため）。
- `relayedAt` の説明に、見出し `ask-ceo`（前の名 `ask-pm`。同じ物）を並べた。見出しの名は前から自由な字で、server は替えていない。
- DB の移行 `0007_ceo_input_at.sql` を足した: `messages` の列 `pm_input_at` の名を `ceo_input_at` に替えるだけ（値は動かさない。SQLite の列の名替えは表を書き直さない）。**当てた後の DB は 5.0.x の image では開かない**（5.0.x の server は、自分の知らない移行 7 を当てた DB を断る）。戻すなら、上げる前に取った写し（[動かす](docs/src/run.md) の「DB の写しを取る」）から戻す。写しの後に置かれた記録は失われる。上げる前に写しで試す手順を、[動かす](docs/src/run.md) の「移行のある版を、写しで試す」に足した。
- 試験: 移行の file の表で、4.2.0 で出した `0006_message_route.sql` を「まだ出していない」から「出した」の側に移した（4.2.0 の時に移し忘れていた）。後の版の DB を断る試験の移行の番号を 8 にした。
- docs・注・誤りの文の「Product Manager」を「CEO」にした（前の版の節は替えない）。
- docs と注の古い語「担当」を、roster の今の語「メンバー」にした（本の訳の「role」「agent」も「member」にそろえた）。誤りの文と CLI の出力の字は替わらない。

## 5.0.0

API の版: 無い。HTTP の path・引数・欄・誤りの型の名（`X-Amzn-Errortype`）は替わらない。替わるのは、生成した層が返す 400 の文の中の型の id（`ai.pagetray#Segment` → `ai.messagerecords#Segment`）だけ。定義の namespace と service の名を替えたので、大きい版を上げた。

名を pagetray から message-records に替えた（AI-110。持つ物が、3.0.0 からメッセージの記録だけになったため）。DB の中身は替わらず、移行の SQL は足していない。上げ方は [動かす](docs/src/run.md) の「5.0.0 に上げる」（前の container と volume には触らず、DB を新しい volume に、新しい file の名で写す）。

- **名**: image `ghcr.io/uraitakahito/message-records`・container の名 `message-records.box`・volume `message-records-data-v1`・DB の file の既定 `/data/message-records.db`・server の binary `message-records-server`・CLI `message-records`・crate `message-records-sdk`・`message-records-client`・定義 `model/model/message-records.smithy`（namespace `ai.messagerecords`、service `MessageRecords`）・OpenAPI `docs/api-reference/message-records.openapi.json`。host の口 `127.0.0.1:8806` は替わらない。
- **環境変数**: `PAGETRAY_*` を `MESSAGE_RECORDS_*` に替えた（server の `MESSAGE_RECORDS_DB`・`MESSAGE_RECORDS_LISTEN`・`MESSAGE_RECORDS_CASTLIST_URL`、CLI の `MESSAGE_RECORDS_URL`・`MESSAGE_RECORDS_LANG`）。前の名は読まない。server は、前の名の `PAGETRAY_DB`・`PAGETRAY_LISTEN`・`PAGETRAY_CASTLIST_URL` のどれかが付いていると、DB を開く前に名を挙げて止まる（前の起こし方のまま上げると、既定の新しい file の名で空の DB を開いて起きてしまうため）。CLI の前の名は、roster がメンバーの shell に付けて渡すので、付いていても止めない。
- **CLI**: `PAGETRAY_NO_DELETE`（`api` の `DELETE` を、送る前に止める）を外した。置き場に消す操作は 3.0.0 から無く、`DELETE` は置き場が 405 で断る。
- 試験の中に残っていた前の環境変数（`PAGETRAY_CASTLIST_LINK_URL`。2.0.0 から読んでいない）を消した。
- docs: 画面のサーバーの名を、今の lightboard に直した（前の名 callboard のままだった。概要の図も）。docs の URL は `https://uraitakahito.github.io/message-records/` に替わり、前の URL は開かなくなる。release を出す章から、1.0.0 の切り替えの節（済んだ手順）を消した。
- `.claude/roles/config.jsonc`: roster の guard に、新しい名（`message-records.box`・`message-records-data*`）の項目を足し、前の名の項目と並べた（環境の名は、前の名の物を片付けるまで `pagetray` のまま）。
- CI の image の試験は、前の版（v1.0.0）が書いた volume を開く時に、前の file の名（`/data/pages.db`）を名指す。

## 4.2.2

API の版: 無い。API の形は変わらない。

- docs の「API」のページから、ページと file を 3.0.0 で artifact-shelf に移したという説明を 3 つ消した（日本語と英語）: 頭の段落・「新着の知らせ（SSE）」の箇条・「画面」の最後の文。今の API を読む人には要らない説明だった。動きは変わらない。

## 4.2.1

API の版: 無い。API の形は変わらない。

- docs の CLI・概要・開発のページと、CLI の誤りの文にあった「この Mac」を、どのマシンか分かる言い方に直した（日本語と英語）。CLI の相手は「コマンドを実行するマシンと同じマシンで動いている置き場」、サーバーは「pagetray を動かしているマシンの中」だけで使う、と書く。動きは変わらない。替わる誤りの文は、`http://` で始まらない URL を渡した時の物（code 2 のまま）。

## 4.2.0

API の版: 無い。答えの欄と任意の引数を足しただけなので、呼ぶ側は変えなくてよい（前の版の呼び手は、書かずに置けて、答えの知らない欄を読み捨てる）。

- メッセージの記録に、道の欄を 5 つ足した（どれも任意）: 道の id `routeId`・元の頼みの id `causeId`・道への入り方 `causeBy`（`opened`・`reply`・`named`・`picked`・`outside`）・TPM が Product Manager に伝えた時刻 `relayedAt`（`ask-pm` の行）・answer の前の最後の人の入力の時刻 `pmInputAt`（`answer` の行）。roster の送る命令が書く。`PutMessage` の本文で受け、記録（`PutMessage` の答え・`ListMessages` の行・新着の知らせ `message-record`）の値のある時だけの欄で返す。書き足しでは、欄ごとに、まだ空なら入れ、もう入っていれば替えない。書き足しを合わせた記録が `causeBy` `outside` なのに `routeId`・`causeId` を持てば 400（別々の書き込みで揃っても。何も替えない）。
- `ListMessages` に任意の引数 `routeId` を足した: 同じ道の記録だけを返す（`project` を書かなければ project をまたぐ）。前の記録（道の欄が無い物）は出ない。4.2.0 より前の server は、この引数を読み捨てて絞らずに返すので、呼ぶ側は `/healthz` の版が 4.2.0 以上かを見てから使う。
- DB の移行 `0006_message_route.sql` を足した: `messages` に空を許す列を 5 つと、索引 `messages_route` `(route_id, sent_at, id)` を足すだけ（前の行は空のまま。列の足しは表を書き直さない。索引は今の行の数だけ作る）。**当てた後の DB は 4.1.x の image では開かない**（4.1.x の server は、自分の知らない移行 6 を当てた DB を断る）。戻すなら、上げる前に取った写し（[動かす](docs/src/run.md) の「DB の写しを取る」）から戻す。写しの後に置かれた記録は失われる。

## 4.1.0

API の版: 無い。答えの欄と任意の引数を 1 つずつ足しただけなので、呼ぶ側は変えなくてよい（前の版の呼び手は、書かずに置けて、答えの知らない欄を読み捨てる）。

- メッセージの記録に、宛先の project の名 `toProject` を足した（任意）。ほかの project の受け手へ送った物（roster の `other-tpm`）に、送った側が書く。`PutMessage` の本文で受け、記録（`PutMessage` の答え・`ListMessages` の行・新着の知らせ `message-record`）の値のある時だけの欄で返す。書き足しでは、まだ空なら入れ、もう入っていれば替えない。`.`・`..` は 400。
- DB の移行 `0005_message_to_project.sql` を足した: `messages` に空を許す列 `to_project` を足すだけ（前の行は空のまま。SQLite の列の足しは表を書き直さないので、起きる時の移行はすぐ済む）。**当てた後の DB は 4.0.x の image では開かない**（4.0.x の server は、自分の知らない移行 5 を当てた DB を断る）。戻すなら、上げる前に取った写し（[動かす](docs/src/run.md) の「DB の写しを取る」）から戻す。写しの後に置かれた記録は失われる。

## 4.0.8

API の版: 無い。API の形は変わらない。

- docs の「API の参照」のページの名を「API」にした（日本語と英語。英語の前の名は「API reference」）。目次・ページの題・概要の表・ほかの章からの link の字が替わる。URL（`api-reference/`）は替わらない。
- image を作る時の Rust の image を、Docker Hub でなく ECR Public（Docker の公式の image の写し）から取る。digest は前と同じ。
- release が image を置くのは、同じ tag が ghcr.io に無いと確かに分かった時だけにした。あるか無いかを聞けない時は、何も置かずに止める（`ci/check-image-absent.sh`）。

## 4.0.7

API の版: 無い。API の形は変わらない。

- docs の「API の参照」のページの頭で、呼ぶ側の roster と callboard を、それぞれの GitHub の repo への link にした（日本語と英語）。

## 4.0.6

API の版: 無い。API の形は変わらない。

- docs の「API の仕様」の章（`api.html`）をなくし、中身を「API の参照」のページに集めた（日本語と英語）。ページの上に手で書いた決まり（共通の決まり・操作と手の道（SSE・backup・logs）・送り手・メッセージの記録・新着の知らせ・守りの層・データなど）、その下に定義から作った OpenAPI の操作が並ぶ。英語のページでは、手で書いた決まりも英語。原文は `docs/api-guide/src/guide.md`（訳は `docs/po/en.po`）。
- 前の道 `api.html` は、API の参照のページへ送る（見出しへの link は、ページの頭に着く）。目次の「API の参照」から開け、手で書いた決まりの語も検索に当たる。概要の「API の早見」は消した（同じ中身が API の参照にある）。

## 4.0.5

API の版: 無い。API の形は変わらない。

- docs に「API の参照（OpenAPI）」のページを足した（日本語と英語の本の両方）。Smithy の定義から smithy-openapi で OpenAPI（3.1）を作り（`docs/api-reference/pagetray.openapi.json`）、[Redoc](https://github.com/Redocly/redoc) 2.5.4 で描く。Redoc は repo に置き（`ci/docs-redoc.sh` が版・integrity・sha256 を確かめる）、ページの `Content-Security-Policy` が、この site のほかへの読み込みと送り出しを止める。説明の文は定義の日本語のまま（英語のページでも）。定義に無い道（SSE・backup・logs）と、道の前の守りの段は、「API の仕様」の章に残す。
- `ci/gen.sh` が OpenAPI も作り、`--check` で commit した物が定義と合うかを見る。

## 4.0.4

API の版: 無い。API の形は変わらない。

- 4.0.3 は出していない（release の `check-cli` が GitHub の macOS の runner を 2 度待って止まり、image・CLI・docs のどれも出なかった。tag v4.0.3 は残す）。4.0.3 の変わり（docs の「本」を「ドキュメント」に）は、この版で出す。
- GitHub の macOS の runner を使うのをやめた: release の `check-cli` と、毎日の CI の `cli-macos`・`cli-macos-report`（label `ci-macos` の issue）を落とした。release に付ける CLI（macOS・arm64）は、Linux（arm64）の runner で zig と cargo-zigbuild を使って作る（版と sha256 は `ci/cli-cross-tools.txt`）。binary の形・動く macOS の下限（11.0）・署名・つながる library は `ci/macho-info.pl` で読む。`--version` と試験は、同じ source から作った Linux の binary で打つ。本物の Mac で動かして見る段は無い。つながる library に `/usr/lib/libcharset.1.dylib`（OS の物）が増えた。

## 4.0.3

API の版: 無い。API の形は変わらない。

- docs で文書を指す「本」を「ドキュメント」にそろえた（概要の見出し「この本の章」は「ドキュメントの構成」、開発の章の見出し「この本を直す」は「ドキュメントを直す」、「本の試験」は「ドキュメントの試験」）。英語版の book も documentation にそろえた。見出しを指す ci・workflow・e2e の注も合わせた。

## 4.0.2

API の版: 無い。API の形は変わらない。

- **CLI の `pagetray backup -o <file>` は、DB の写しを作る時から mode 600 にする**（t-9z75）: 前は umask のままの mode（644 になりうる）で作っていた。前からある同じ名の file に書き直す時も 600 にする。docs（動かす・CLI）の写しの取り方は、置き場を `~/pagetray-backups/`（無ければ 700 で作る）にそろえた。
- castlist を呼ぶ crate（`crates/castlist-client`）を、castlist 5.1.1 の定義（`model/castlist/`）で作り直した（t-3xtr）。castlist 5.1.0 が足した `GetUsageFrame` の操作と型が足される。呼ぶ操作（`ResolveSessions`）とその形は変わらない。
- docs とコードの注で、コンピューターを指す「機械」を「環境」「host」「OS・CPU」などに替えた（t-3xtr。英語の本の訳も）。
- docs の概要の図を [Archify](https://github.com/tt-a1i/archify) で描き直し、NATS を足した（roster（送り手の側）→ NATS（JetStream）→ roster（受け手の側）。pagetray は NATS につながらず、roster が置く写しを受ける）。図の元と SVG は `docs/figures/` にあり、`ci/docs-build.sh` が本に埋める。
- README を、短い説明と docs の site への link だけにした（動かし方・CLI の入れ方は docs の site にある）。
- `ci/` の script（`gen.sh` など 8 つ）は、macOS の bash 3.2 で `set -u` の誤りで止まった時に、0 で終わらない（t-4qug）。`ci/gen.sh` の `common_shape` は、trait の行と形の行の間の空の行を飛ばす。

## 4.0.1

API の版: 無い。API の形は変わらない（t-2gjz。artifact-shelf 2.0.1 と同じ）。

- castlist を呼ぶ crate（`crates/castlist-client`）を、castlist 5.0.0 の定義（`model/castlist/`。前の名「アクター」の操作と型を落とした物）で作り直した。呼ぶ操作（`ResolveSessions`）とその形は変わらない。
- `ci/gen.sh --diff` は、`CASTLIST_TAG` を上げた時（比べる tag と違う時）、tag の側の `model/castlist/` を今の物に置き換えて比べ、castlist の定義の差は比べない（castlist 5.0.0 が消した操作や型は ERROR で、suppressions で外せないため）。置き換えで見えなくなる差のうち、自分の定義が `use` する `ai.common` の形と、それが参照する形（1 段）は、2 つの tag の `common.smithy` の定義の字を比べ、違えば落とす。`ci/test-gen-diff.sh` に、その例を足した。
- 移行 `0004_rename_session.sql` を、出した物（`tests/migrations.rs` の `RELEASED`）に移した（v4.0.0 で出した）。

## 4.0.0

API の版: 無い。**壊す変わり**: 送り手の古い名（「アクター」）を落とした（t-2gjz。artifact-shelf 2.0.0 と同じ決まり。[API](docs/src/api.md) の「送り手の古い名」）。新しい名（`sessionIssuer`・`sessionRef`・`sender.session`）だけを使う呼び手は、そのまま動く。

- **`PutMessage` の古い名 `actorIssuer`・`actorRef` を断る**: 1 つでもあれば（新しい名と同じ値でも）、何も置かず castlist にも聞かずに 400 `ValidationException`。`message` は「古い名 actorIssuer・actorRef は、4.0.0 から受けない。sessionIssuer と sessionRef を使う」（英語の訳もある）、`fieldList` の path は `/actorRef`（無ければ `/actorIssuer`）。定義には、断るために形だけ `@deprecated` のまま残した。
- **答えの `sender.actor` を落とした**: 送り手は `sender.session`（`ai.common#SessionSummary`）だけ。一覧（`ListMessages`）の行と、新着の知らせ（SSE）の送り手も同じ。`sender.ref` の型は `ai.common#SessionRef`（形は同じ）。
- 断った古い名の要求は、今までどおり `logs/server.log` に `legacy-sender-query` の warn の行を書き、`/healthz` の `legacySenderQueries` を 1 足す（3.x では受けた数、4.0.0 からは断った数）。
- 片方だけの組の 400 の文（`session-pair`）から、古い名の話を外した。castlist に登録の無い送り手の 400 の `fieldList` は、いつも `/sessionRef`。
- **DB の移行 `0004_rename_session.sql` を足した**: `senders` の列 `actor_issuer`・`actor_ref`・`actor_id`・`actor_name`・`actor_kind` を `session_*` に替え、索引 `senders_actor` を `senders_session` に作り直す。行の中身は替えない。書き換えと消しを断る trigger は列を名指さないので、そのまま残る。**当てた後は 3.x の image で開けない**（3.x は自分の知らない移行 4 を当てた DB を断る）。戻すなら、上げる前に `GET /api/backup` で写しを取っておく。
- docs（API・DB・用語集・CLI）を 4.0.0 の形にした。

## 3.1.0

API の版: 無い（3.0.0 に、引数と答えの欄を足し、古い名に `@deprecated` を付けた。前からある引数・欄は替えず、今までの呼び手はそのまま動く。定義の release の tag との `smithy diff`（`ci/gen.sh --diff`）は、壊す変わり無しで通る）。

- **送り手の名を「アクター」から「セッション」に替える（新旧を並べる）**: castlist 4.1.0 の名に合わせた（t-2gjz。artifact-shelf 1.1.0 と同じ決まり）。古い名は 4.0.0 で断る（[API](docs/src/api.md) の「送り手の古い名」）。
  - `PutMessage` の引数 `sessionIssuer`・`sessionRef` を足した。古い名 `actorIssuer`・`actorRef` も受ける。両方書いて値が違う・組が名をまたぐ（`sessionIssuer` と `actorRef` など）は 400 `ValidationException`。castlist に登録の無い送り手の 400 の `fieldList` は、要求が使った名（`/sessionRef` か `/actorRef`）。
  - 答えの `sender.session` を足した。古い名 `sender.actor` にも同じ物を載せる。一覧（`ListMessages`）の行と、新着の知らせ（SSE）の送り手も同じ。
  - 古い名で来た要求は、`logs/server.log` に `legacy-sender-query` の warn の行（`operation=PutMessage issuer=…`。ref の値は書かない）を書き、`/healthz` の新しい欄 `legacySenderQueries`（起きてからの数）を 1 足す。
  - DB の列の名（`actor_*`）は替えない（4.0.0 で替える）。
- docs・用語集・英語の訳の「アクター」を「セッション」にした。
- **castlist への送り手の問い合わせを `ResolveSessions`（`POST /api/sessions/resolve`）に替える**: castlist の定義を v4.1.0 に上げ、`crates/castlist-client/` を作り直した（古い `ResolveActors` は castlist 4.1.0 で `@deprecated`）。答えの `session`（`id`・`name`・`kind`）は前と同じ検査で読み、生成した client が空で埋めた欄（空の id・kind の無い物）も、読めない答えとして 503 にする。

## 3.0.0

API の版: 無い。**壊す変わり**: ページと file の 11 の操作を定義（`model/model/pagetray.smithy`）から外した（`ci/gen.sh --diff` の smithy diff は、service から操作を外すことを壊す変わりとして数えず、v2.1.1 と比べて「壊す形に変わっていない」で通る。壊す変わりなのは、呼ぶ側から見て道が無くなるから）。メッセージの記録の 3 つの操作（`PutMessage`・`ListMessages`・`GetMessageFacets`）と `GetHealth` の道・型・欄は、2.1.1 と同じ。

ページ（HTML）と file の置き場を [artifact-shelf](https://github.com/uraitakahito/artifact-shelf)（別の repo・別の container）に移し、pagetray を AI 同士のメッセージの記録の置き場だけにした版（AI-59）。pagetray の名は変えない。メッセージを送る・配るのは roster（NATS）で、pagetray は記録の写しを持つだけ（callboard の `/messages` が見せる）。

- **外した操作**（どれも、生成した層の 404 `UnknownOperationException` になる）: `CreatePage`・`ListPages`・`SetReplyState`・`AddReviewMarks`・`DeletePages`・`CreateFile`・`ListFiles`・`DeleteFiles`・`GetPageFacets`・`ListReviews`・`GetFileRules`。それらだけが使う型（`Page`・`File`・`ReviewOf`・`FileType`・`UnsupportedMediaType` など）も外した。手の道のページの本文（`/{project}/{key}/{kind}-{n}.html`）と file の中身（`/{project}/{key}/files/…`）も無くなり、404 `UnknownOperationException`。
- **新着の知らせ**（`GET /api/events`）は、`event: message-record` だけ。ページ・file・返事・印の知らせ（名の無い event・`file`・`reply`・`review`）は無くなった。
- 残る物: `PutMessage`（`PUT /api/projects/{project}/messages/{id}`）・`ListMessages`・`GetMessageFacets`・`GetHealth`（`/healthz`）・`GET /api/backup`・`GET /api/logs`・守りの層・castlist への送り手の問い合わせ・表 `senders`。メッセージの API の道は替えていない。
- **DB の移行 `0003_drop_artifacts.sql` を足した**: 指す側から先に `page_targets`・`pages_fts` → `pages` → `files` → `files_removed`・`removed` を落とす（索引は表と一緒に消える）。`messages` と `senders`（2.x でページと file を置いた時の行も）は残る。移行の取引の中では `VACUUM` を流せないので、DB の file は小さくならない（`GET /api/backup` の写しは `VACUUM INTO` で作るので小さい）。**当てた後は 2.x の image で開けない**（2.x は自分の知らない移行 3 を当てた DB を断る）。
- **port と volume を替える**: `127.0.0.1:8806` → 中の 8080 だけ（`8801`・`8800` は artifact-shelf が使う）。volume は `pagetray-data-v2`。上げる時は、2.x を止めてから `pagetray-data-v1` を読むだけで付けて `pagetray-data-v2` に写して起こし、`pagetray-data-v1` は戻す時のために残す（[動かす](https://uraitakahito.github.io/pagetray/run.html) の「3.0.0 に上げる」）。image の中の port（8080）・`PAGETRAY_DB`（`/data/pages.db`）・`PAGETRAY_LISTEN` は替えていない。
- **CLI（`pagetray`）**: `page`（`list`・`view`・`put`・`delete`・`reply`・`watch`）と `file`（`list`・`view`・`put`・`delete`）の命令を外した（打つと code 2）。残るのは `status`・`backup`・`api`・`completion`。既定の URL（`--url`・`PAGETRAY_URL`）を `http://127.0.0.1:8801` から `http://127.0.0.1:8806` にした。`PAGETRAY_PROJECT`・`PAGETRAY_ROLE`・`BROWSER` は読まなくなった。`PAGETRAY_NO_DELETE` は `api` の `DELETE` を止める物として残す。
- **外に出す文**: ページと file の誤りの文（サーバーの `page-not-found`・`file-extension`・`reply-on` など 23 の文の鍵）と、CLI の `page`・`file` の help と出力の文を消した。残る日本語の文は 2.1.1 と 1 字も違わない（CLI の `api` の path の例だけ `/api/pages` から `/api/messages` に、help の説明の数か所をメッセージの記録の物に替えた）。
- **上げる順**: 本の「動かす」の「3.0.0 に上げる」の手順で（2.x を止めて、その volume から artifact-shelf と `pagetray-data-v2` に写し、artifact-shelf を `8801`・`8800` で、この版を `8806` で起こす）。roster と callboard は、前もってメッセージの記録とページ・file の口を別に持てる版にしておき、起こした後に、メッセージの記録の口を `8806` に替える。

## 2.1.1

API の版: 無い（API の操作・型・欄は 2.1.0 と同じ。定義（`model/`）は変えていない）。image と CLI の tar に、配る時に添える許しの文を置き、起きた行と止める合図を直した版。

- **image に `/licenses` を足す**（t-p9jg）: binary に入る第三者の crate の一覧と許しの文（`pagetray-server.third-party.txt`。image の build の段で cargo-about が `Cargo.lock` から作る）・Rust の std とその依存（`rust-std-COPYRIGHT.html`）・static に入る musl libc（`musl-COPYRIGHT`）・LICENSE の file も authors も持たない crate の著作権の行（`third-party-holders.txt`）・pagetray 自身の MIT（`pagetray-LICENSE`）。前は、MIT・BSD-3-Clause・BlueOak-1.0.0（minicbor）などの crate が求める許しの文を、image に添えていなかった。image の layer は 2 枚から 3 枚になる。
- **release の CLI の tar にも許しの文を足す**（t-p9jg）: `pagetray.third-party.txt`・`rust-std-COPYRIGHT.html`・`third-party-holders.txt`（macOS の binary は musl を入れないので、musl の COPYRIGHT は無い）。tar の中身は `pagetray`・`LICENSE` と、この 3 つになる。`tar -xzf … pagetray` で binary だけを出す使い方は、そのまま使える。
- **起きた行の `listen=` に、待ち受けた所を出す**（前は、設定 `PAGETRAY_LISTEN` の字）。port を 0 にして起こすと、OS が取った port が出る。
- **止める合図の受け口を、DB を開く前に作る**（前は、起きた行を出した後）。起きた行を見てすぐ送った合図で、記録を書かずに殺されることが無くなった（t-x36a の Linux の測りで 1800 回中 25 回）。DB を開く間・待ち受ける間に来た合図は、待ち受けた後に受けて、すぐ閉じる（t-q4kd）。
- 生成した client（`crates/castlist-client/`・`crates/pagetray-client/`）の使わない TLS の features を消し、古い rustls 0.21 を `Cargo.lock` から外した（t-x5y5。binary に入っていなかった物で、振る舞いは変わらない）。
- DB の移行の SQL は足していない（2.1.0 の volume でそのまま起き、2.1.0 の image へそのまま戻せる）。

## 2.1.0

API の版: 無い（API の操作・型・欄は 2.0.0 と同じ。定義（`model/`）と、定義から作った crate（`crates/pagetray-sdk/`・`crates/pagetray-client/`・`crates/castlist-client/`）は、v2.0.0 から変えていない）。変わるのは、誤りの `message` の字の言語と、CLI の出す字の言語だけ。誤りの種類（`X-Amzn-Errortype`）と状態の数は、言語で変わらない。

サーバーの誤りの文と、CLI の help と出力を、日本語か英語で出す版（AI-48）。**言語を付けない頼みの誤りの文と、言語の環境の無い所で打つ CLI の字が、日本語から英語に変わる**。日本語で受けるには、API には `Accept-Language: ja` を付け、CLI には `PAGETRAY_LANG=ja` か `--lang ja` を付ける。DB の移行の SQL・image の中身・環境変数・port は 2.0.0 と同じ。

- **サーバーの言語の決め方**: 頼みの `Accept-Language` の並びを前から見て、初めに当たった `ja`・`en`（`ja-JP` は `ja`。重み `;q=` と `q=0` は見ない。header の行が 2 つあれば、初めの行だけを見る）。header が無い・`*`・どちらでもない言語は、英語。守りの層（Host・Origin・時間切れ・本文の上限）と手の道（ページの本文・file の中身・backup・logs）が断る文も同じ。生成した層が自分で返す文（定義の形の検査の 400・生成した層が読めない本文・知らない道）は、今までどおり英語（同じ 400 `SerializationException` でも、守りの層が本文を読み切れない時の文は、頼みの言語）。
- **日本語の文は、2.0.0 の字と 1 字も違わない**（試験 `crates/server/tests/locales.rs` が、2.0.0 の字の写しと突き合わせる）。roster は「castlist に登録の無い送り手（…）」の文を字の頭で見分けているが、roster はいつも `Accept-Language: ja` を付けるので、見分けは変わらない。
- **CLI（`pagetray`）の言語の決め方**: 引数 `--lang <ja|en>`（どの命令にも付く）→ 環境変数 `PAGETRAY_LANG` → `LC_ALL` → `LC_MESSAGES` → `LANG` の順に見て、初めの空でない値で決める（`ja_JP.UTF-8` は `ja`。`C`・`POSIX`・`C.UTF-8` は英語）。どれも無い・`ja`・`en` のどちらでもなければ、英語。GNU の `LANGUAGE` は見ない。`PAGETRAY_LANG` に書くのは言語 1 つ（`ja,en` のような並びは書けない）。
  - help も、stdout・stderr に出す字も、決めた言語で出す。日本語の字は 2.0.0 と同じ（help に `--lang` の行が増えただけ）。
  - 決めた言語を、サーバーへのどの頼みにも `Accept-Language` で付ける（CLI に出るサーバーの誤りの文が、CLI の言語と揃う）。
  - clap が自分で出す字（`Usage:`・`Options:`・`Print help`・引数の誤りの文）は、英語のまま。`completion` の script は、決めた言語の help の字で出る。
  - **`--lang` は、命令の前に書く**（`pagetray --lang en page view …`）。`-` で始まる値を取れる位置の値（`page view`・`file view`・`page reply` の値）のすぐ後ろに書いた `--lang` は、help と出力の言語に効かないことがある（違うのは字の言語だけで、置く・消す物は変わらない）。
- **受ける字が変わる呼び手**:

  | 呼び手 | 前 | 今 | 日本語で受けるには |
  |---|---|---|---|
  | 言語を付けずに API を呼ぶ物（`curl`・自前の client） | 日本語 | 英語 | `Accept-Language: ja` を付ける |
  | 言語の環境の無い所で CLI を打つ人・script | 日本語 | 英語 | `PAGETRAY_LANG=ja` か `--lang ja` を付ける |
  | 2.0.0 までの CLI を、この版のサーバーに向けた時 | 日本語 | CLI の字は日本語のまま、サーバーの誤りの文だけ**英語** | CLI もこの版に上げる |
  | roster（PR #305 から） | 日本語 | 日本語（いつも `Accept-Language: ja` を付け、担当の席に `PAGETRAY_LANG=ja` を渡す） | — |
  | callboard（1.7.0 から） | 日本語 | 画面の言語（`ja` か `en` を付ける） | — |
  | callboard 1.6.0 まで・roster の #305 より前 | 日本語 | **英語**（言語を付けない） | 先に callboard と roster を上げる |

- **上げる順**: roster（#305）と callboard（1.7.0）を先に入れてから、この版にする。先にこの版にすると、担当の読む誤りの文と、日本語の画面の誤りの訳が、英語になる。
- **文の置き場**: 外に出す文は、コードの中でなく、サーバーは `crates/server/locales/{en,ja}/main.ftl`、CLI は `crates/cli/locales/{en,ja}/main.ftl`（Fluent）に在る（`fluent-templates` で binary に埋める。image の中身は binary 1 つのまま、CLI の tar の中身も前と同じ）。足し方は、本の「開発」の「外に出す文」。
- **サーバーの使い方の 1 行**（引数を付けて起こした時の stderr）は、環境の言語（`LC_ALL` → `LC_MESSAGES` → `LANG` の初めの空でない値。`C`・`POSIX` は英語）で出す。無ければ英語。
- **記録（log）**: 日本語だった記録の字（中の失敗・本文を読めない・新着の知らせ・castlist に聞けない）を英語にした。記録の行は、頼みの言語で変わらない。castlist に聞けない時の記録は `castlist: cannot connect ref=…` の形（答えの文とは別の、決まった英語の字）。起こす時の誤り（DB を開けない・移行に落ちた・`PAGETRAY_CASTLIST_URL` の誤り）の字は、日本語のまま。
- DB の移行の SQL は足していない（2.0.0 の volume でそのまま起き、2.0.0 の image へそのまま戻せる）。

## 2.0.0

API の版: 無い（API の操作・型・欄は 1.3.0 と同じ。定義（`model/model/pagetray.smithy`）は、注だけを直した。形・欄・trait は替えていない（`ci/gen.sh --diff` は v1.3.0 から壊す変わり無し）が、file の digest は替わる）。**壊す変わり**は、画面（API の外の手の道）を外したことと、browser の画面からの書き込みの例外を無くしたこと。

画面を外した版（AI-32）。pagetray の画面（ページの一覧とメッセージの一覧）は、callboard（castlist と pagetray の画面を出すサーバー。0.4.0 から）が、pagetray の API を通して出す。DB の移行の SQL・port・置いたページと file の URL は 1.3.0 と同じで、1.x の volume でそのまま起きる（1.3.0 の image に戻しても起きる）。

- **画面を外した**: 前の画面の道（`/`・`/{project}/`・`/{project}/{key}/`・`/messages`）は 404（画面（HTML）を返さない。callboard へ送る redirect も無い。Product Manager の決め「古い URL は閉じる」）。同じ画面は callboard の `http://127.0.0.1:8803/pages/`・`/messages` にある。template 2 つ・画面の code・askama の依存・画面の試験（Rust の試験と browser の試験）・CI の job `ui` を消した。
- **browser の画面からの書き込みの例外を無くした**: `Origin` の付いた書く要求は、どれも 403（前は、一覧の UI の form が file を上げる 1 つの形だけを通し、役割を `product-manager` に決めていた）。CreateFile の `role` は、いつも要る。callboard は、画面の form から受けた file を、`Origin` を付けずに `role=product-manager` で置く。
- **設定 `PAGETRAY_CASTLIST_LINK_URL` を無くした**（画面の送り手の名の link の頭）。書いてあっても読まない（形の違う値でも、起きる）。起きた時の記録の行の ` castlist_link=…` も無くした。
- **CLI の `pagetray browse` を無くした**（一覧の UI を開く命令）。`pagetray page view --web`（ページの本文を開く）は、前のまま。
- 変わらない物: ページの本文（`/{project}/{key}/{kind}-{n}.html`）・file の中身・API の操作（1.3.0 で足した GetPageFacets・ListReviews・GetFileRules も）・新着の知らせ（`GET /api/events`）・`GET /api/backup`・`GET /api/logs`・`/healthz`・port 8800。
- **上げる前に**（どれも、pagetray 2.0.0 を起こす前に済ませる）:
  - callboard を 0.4.0 から（ページの一覧とメッセージの一覧がある版）にする。
  - roster の docs と skill の「一覧の UI（8801）」を、callboard の物に直す。roster の運用の確かめから、この版で無くなった読むだけの画面の試験（`PAGETRAY_E2E_URL`）を外す。起こす行から `-e PAGETRAY_CASTLIST_LINK_URL=…` を外す（残しても起きる）。
  - callboard の、pagetray の画面と比べる browser の試験を外す（比べる相手が無くなる）。
  - 8801 の一覧を開いていた browser の tab と bookmark を、callboard の `http://127.0.0.1:8803/pages/`・`/messages` に替える。
- 一覧の UI の template の、file を上げる script が `json.error` を受けていた所（roster の t-4gt4 の残り）は、template ごと無くなった。

## 1.3.0

API の版: 無い（1.2.0 に、操作を 3 つと、任意の欄を 1 つ足した。前からある操作・型・欄は替えていない。定義の release の tag との `smithy diff`（`ci/gen.sh --diff`）は、壊す変わり無しで通る）

ページの一覧の画面を callboard（castlist と pagetray の画面を出す server）に移すために、画面が DB と server の中から直に読んでいた物を、API で読めるようにした版（AI-32）。DB の移行の SQL・image の中身・環境変数・port は 1.2.0 と同じで、1.1.x・1.2.0 の volume でそのまま起きる（前の image に戻しても起きる）。pagetray の画面（`/`・`/messages`）は、替えていない。

- **API に操作を 3 つ足した**（形は [API の仕様](https://uraitakahito.github.io/pagetray/api.html)）:
  - `GetPageFacets`（`GET /api/pages/facets`）: ページの、絞り込みの候補と件数（送り手・役割・workspace・種類・Key・project・判定）と、待ちの数（返事待ち・答えた・レビュー待ち・上げた）。置き場の全部を数える。
  - `ListReviews`（`GET /api/reviews?target=…`）: 名指したページ（1 つから 200 まで）を見たレビューのページと、その判定。
  - `GetFileRules`（`GET /api/files/rules`）: 受ける file の種類（拡張子と `Content-Type`）と、1 つの大きさの上限。
- **型 `FacetCount` に任意の欄 `note` を足した**（値に添える字: 送り手の名・workspace の Key）。`GetMessageFacets` の答えには付かない（前と同じ）。
- どれも、画面（`/`）と同じ SQL・同じ表を読む。
- CLI（`pagetray`）: 命令は足していない（版の字だけが 1.3.0 になる）。

## 1.2.0

API の版: 無い（1.1.x に、操作を 1 つ足した。前からある操作・型・欄は替えていない。定義の release の tag との `smithy diff`（`ci/gen.sh --diff`）は、壊す変わり無しで通る）

メッセージの一覧の画面を callboard（castlist と pagetray の画面を出す server）に移すために、画面が DB から直に読んでいた数を、API で読めるようにした版（AI-32）。DB の移行の SQL・image の中身・環境変数・port は 1.1.1 と同じで、1.1.x の volume でそのまま起きる（1.1.1 の image に戻しても起きる）。pagetray の画面（`/`・`/messages`）は、替えていない。

- **API に操作を 1 つ足した**: `GetMessageFacets`（`GET /api/messages/facets`。形は [API の仕様](https://uraitakahito.github.io/pagetray/api.html) の「絞り込みの候補と件数」）。メッセージの記録の、状態・受け手・送り手・Key・project ごとの数（置き場の全部。絞らない）。引数 `to`・`from`・`key` に書いた値は、候補の 100 件の外でも並びに入る。画面（`/messages`）の絞り込みの列と同じ SQL を読む。
- **docs の container の名を `pagetray.box` にした**（[動かす](https://uraitakahito.github.io/pagetray/run.html)）: 同じ network の container（callboard）が、名で pagetray に届くようにする（Apple Container の DNS は、domain `box` の付いた名だけを答える）。server は名を見ないので、前の名 `pagetray` のままでも動く。名を付け直す時は、版を上げる時に、前の名で止めて消してから、新しい名で起こす（volume はそのまま付く。host からの URL は変わらない）。`.claude/roles/config.jsonc` の環境の宣言に、新しい名の命令を足した（前の名の命令も残す）。
- docs: 一覧の UI の送り手の名の link の頭（`PAGETRAY_CASTLIST_LINK_URL`）の本番の値を、callboard の `http://127.0.0.1:8803` にした（castlist は 2.0.0 から画面を持たないので、既定の `http://127.0.0.1:8802` の先は 404 になる）。「起こす」の行に足す `-e` を 2 つ書いた。既定の値そのものは替えていない。
- CLI（`pagetray`）: 命令は足していない（版の字だけが 1.2.0 になる）。

## 1.1.1

API の版: 無い（1.1.0 と同じ。操作・型・欄は替えていない）

メッセージの一覧の画面の字を直した版（t-h83j）。API・DB の移行の SQL・image の中身・環境変数・port は 1.1.0 と同じで、1.1.0 の volume でそのまま起きる（1.1.0 の image に戻しても起きる）。

- 画面（`/messages`）: 「渡した時」を、呼ぶ側が書いた名（`via`）のままでなく、画面の字で出す（#73）。`gate` は「検査が止めた後」、`wake` は「起こした」、`prompt` は「人の入力の時」、`max-deliveries` は「渡し直しの上限を超えた」、`ttl` は「期限で消えた」、`closed` は「席を閉じた」。ほかの名は、書かれた字のまま出す。`ListMessages` の答えと DB の `via` は、書かれた名のまま（替えていない）。
- CLI（`pagetray`）: 命令は替えていない（版の字だけが 1.1.1 になる）。

## 1.1.0

API の版: 無い（1.0.0 に、操作を 2 つ足した。前からある操作・型・欄は替えていない。定義の release の tag との `smithy diff`（`ci/gen.sh --diff`）は、壊す変わり無しで通る）

メッセージの記録を足した版（t-h83j）。ほかの道具（roster。AI の担当どうしのメッセージを配る）が、「誰が誰に何を送り、いつ届いたか」の記録を置き場に写し、Product Manager が、ページと同じ置き場でメッセージも見られる。置き場は見せるだけで、メッセージを配らず、状態を自分で決めず、期限を持たない。

- **API に操作を 2 つ足した**（形は [API の仕様](https://uraitakahito.github.io/pagetray/api.html) の「メッセージの記録」）:
  - `PutMessage`（`PUT /api/projects/{project}/messages/{id}`）: 置く・書き足す。初めての id は 201、もうある id は 200。書き足しは、届く順に依らない（「渡した」の記録が「送った」の記録より先に届いてもよい）: `state` は前へだけ進み（`waiting`＝`carried` ＜ `expired`＝`undeliverable` ＜ `delivered`）、`deliveries` は大きい方を保ち、`via` は `state` を替えた時か空の時だけ入り、`deliveredAt` は初めの時刻を保つ。`key`・`heading`・`from`・`to`・`text`・`sentAt`・`replyTo` は、初めに置いた値を保つ。送り手（`actorIssuer`・`actorRef`）は、「送った側」の書き込み（`waiting`・`carried`）の時だけ castlist に聞いて残す。
  - `ListMessages`（`GET /api/messages`）: `project`・`key`・`to`・`from`・`state`・`heading`・`q` で絞り、送った時刻の新しい順（`sort`）に、`maxResults`・`nextToken` で頁を送る。
- **新着の知らせに event を 1 つ足した**: メッセージの記録を置く・書き足すたびに、`event: message-record` で、`ListMessages` の行と同じ記録を流す。前からの event（名の無い event・`file`・`reply`・`review`）は替えていない。名を `message` にしないのは、`EventSource` の既定の event の型と同じ名で、名の無い event（ページを置いた知らせ）と同じ受け手に届くため（CLI の `pagetray page watch` も、`message` の名を名の無い event と同じに扱う）。
- **DB に移行を 1 つ足した**（`0002_messages.sql`。表 `messages`）: 1.0.x の volume（`pagetray-data-v1`）でそのまま起き、起きる時に表を足す。**足した後の volume は、1.0.x の image では起きない**（1.0.x の server は、知らない移行を当ててある DB を「この server より新しい版の DB」と断る）。上げる前に写しを取り、戻す時は、その写しから戻す（[動かす](https://uraitakahito.github.io/pagetray/run.html)）。v1.1.0 を出した後の PR で、`crates/server/tests/migrations.rs` の `0002_messages.sql` を `UNRELEASED` から `RELEASED` に移し、SHA-256 を書く。
- **画面にメッセージの一覧を足した**（`/messages`）: ページの一覧の操作の帯に link「メッセージ」が 1 つ増え、押すとメッセージの一覧が開く。1 行に、送った時刻・Key・見出し・「送り手 → 受け手」・状態（まだ届いていない・届いた・渡せない・期限切れ・ほかの道具で運んだ）・届いた時刻・渡した時・渡し直しの数・本文（長い時は頭だけで、開くと全部）。絞り込みは状態・受け手・送り手・Key・project。「まだ届いていない n 件」を操作の帯と tab の題に出す。本文は HTML として出さない。
- 一覧の UI の script の直し: 狭い幅（900px 以下）で、新着の印や待ちの数の釦が出て操作の帯が 2 段になる時に、下へ送って見ていた行が動いていたのを直した（操作の帯の替わりも、一覧の列の差し替えと一緒に入れて、見ている行を同じ所に置く。新着の印を押した後も、一覧の列の頭へ送り直す）。link「メッセージ」を足して操作の帯が広くなり、幅 800px の e2e の試験で出た。
- CLI（`pagetray`）: 命令は足していない（版の字だけが 1.1.0 になる）。image の中身・環境変数・port は 1.0.2 と同じ。
- 定義（`model/model/pagetray.smithy`）の頭の注が、無い file（`docs/src/next.md`）を指していたのを、`docs/src/api.md` に直した。

## 1.0.2

API の版: 無い（1.0.0 と同じ）

切り替えの前の volume（`pagetray-data`）を消したので、0.8.x のためだけにあった守りと戻し方を消した版（AI-36）。API・DB の移行の SQL・image の中身・環境変数・port は 1.0.1 と同じで、1.0.0・1.0.1 の volume（`pagetray-data-v1`）でそのまま起きる。

- server: 0.8.x の DB を断る所と、引数 `migrate` に v1.0.0 の image を指す訳を消した（`migrate` も、ほかの引数と同じく使い方を出して 2 で終わる）。
- 後の版（移行を足した版）が書いた DB は、移行を当てずに断る（訳は前と同じ「この server より新しい版の DB」）。断る時も、記録（`logs/`）と WAL の file（`-wal`・`-shm`）は書く。
- CLI（`pagetray`）: header `Pagetray-Api` で 0.8.x の置き場を見分ける所を消した。定義より古い置き場（生成した層の 404 `UnknownOperationException`）の code 4 は残す。
- docs: [release を出す](https://uraitakahito.github.io/pagetray/release.html)・[動かす](https://uraitakahito.github.io/pagetray/run.html)・[CLI](https://uraitakahito.github.io/pagetray/cli.html) から、0.8.x へ戻す道と、戻した後にまた切り替える道を消した。

## 1.0.1

API の版: 無い（1.0.0 と同じ。定義 `model/` の pagetray の形は替えていない）

1.0.0 の後の片付け（AI-36 の段 9）と、公開の docs を 1.0.0 の形にするための版。API・DB の移行の SQL・image の中身・環境変数・port は 1.0.0 と同じで、1.0.0 の volume（`pagetray-data-v1`）でそのまま起きる。動いている 1.0.0 の置き場は、上げなくてよい。

- **`migrate` を消した**: 0.8.x の DB を移す命令は、この版の image に無い。また切り替える時は、v1.0.0 の image を digest で指して移す（[release を出す](https://uraitakahito.github.io/pagetray/release.html) の「切り替え（済み）」）。0.8.x の server の code と `Containerfile.next` も消した。
- 1.0.0 から後の server は、0.8.x の DB を何も書かずに断る所を残す（古い volume を消すまで）。断る時に、`-wal` と `-shm` の両方が在る時だけ WAL を読み、ほかは隣に file を作らずに読む。後の版が書いた DB は、0.8.x の DB と分けた訳で断る。
- CLI（`pagetray`）: `page put`・`file put` の出す URL を、一覧と同じく頼んだ先（`--url`）で組む（`--url` が `127.0.0.1` でない名の時に、一覧と違う字だった）。0.8.x の置き場に向けると code 4 で止まる所は残す。
- crate の名を替えた: CLI は package `pagetray`（1.0.0 では `pagetray-cli-next`）、server は package も binary も `pagetray-server`（1.0.0 では `pagetray-next`）。release に付く tar と image の中の名は同じ。source から入れる時（[CLI](https://uraitakahito.github.io/pagetray/cli.html) の `cargo install --git … --tag v<version> --locked pagetray`）、1.0.0 を入れるなら package は `pagetray-cli-next`（v1.0.0 の tag の `pagetray` は 0.8.x の server）。
- castlist の定義を v1.0.0 に上げた（替わったのは定義の例の引数の字だけで、送り手を引く `ResolveActors` の形は替わらない）。
- docs: 新しい API の形のページ（`next.html`）を [API の仕様](https://uraitakahito.github.io/pagetray/api.html) に入れ、[動かす](https://uraitakahito.github.io/pagetray/run.html)・[CLI](https://uraitakahito.github.io/pagetray/cli.html)・[release を出す](https://uraitakahito.github.io/pagetray/release.html) を 1.0.0 の形にした。

## 1.0.0

API の版: 無い（1.0.0-rc.1 と同じ。0.8.x の API の版 1 との互換は無い。形の替わりは定義の release の tag との `smithy diff`（`ci/gen.sh --diff`）が守る）

AI-36 の作り直しの新しい server（`crates/server`）を、ふつうの release にした版。この版から、image（`Containerfile`）に入るのは新しい server で、release に付ける CLI（`pagetray`）も新しい API に向けた物になる。今の server（0.8.x）の image と、今の API に向けた CLI は出さない。API と DB の移行の SQL は 1.0.0-rc.1 と同じ（0.8.x からは、どちらも替わる。1.0.0-rc.1 の節）。

- **切り替え（0.8.x から上げる時）: volume は新しい物（`pagetray-data-v1`）にし、先に migrate で移す。** 今の volume（`pagetray-data`）では起こさない（新しい server は今の server の DB を開かずに止める）。今の server の `GET /api/backup` で写しを取り、この版の image に `migrate --from <写し> --to /data/pages.db` を付けて新しい volume に移し、移し終えてから新しい volume で起こす。今の volume は、戻す時のために残す。手順は [release を出す](https://uraitakahito.github.io/pagetray/release.html) の「切り替え」、起こす行は [動かす](https://uraitakahito.github.io/pagetray/run.html)。roster の `.pagetray-version` は、切り替えの時に、新しい volume と一緒に上げる。
- **CLI（`pagetray`）が新しい物になった**: 1.0.0-rc.1 まで `pagetray-cli-next` の名で並べていた CLI（`crates/cli-next`）の binary を `pagetray` にし、今の CLI（`crates/cli`。今の API に向けた物）を消した。命令の形・旗・環境変数は今の CLI と同じで、替わるのは `--json` の欄の名（camelCase）・一覧の続き（`--before`・`--after` でなく `--next-token`）・`status` の出す物・終わりの code 4 の訳など（[CLI](https://uraitakahito.github.io/pagetray/cli.html) の「0.8.x の CLI と替わった所」）。0.8.x の置き場に向けると、答えを使わずに code 4 で止まる。0.8.x の置き場には、0.8.x の release の CLI を使う。
- image と release: `Containerfile` が新しい server を作る（binary は今と同じ `/pagetray-server`。環境変数・port も同じ）。CI の job `image` と release の確かめは、新しい API の形の smoke（`ci/smoke-image.sh <image> next`）を流す。release の workflow の rc の分け（`-rc.` の tag だけ `Containerfile.next`）は無くした（`-rc.` の tag を pre-release にする所は残す）。CI の job `cli` と release の `check-cli` は、新しい CLI を作り、同じ commit の新しい server に向けて打つ。`Containerfile.next` と今の server の code は段 9 で消す。
- smoke の予行（1.0.0-rc.1 の後に足した）: image の smoke の終わりに、今の版（v0.8.0。digest で固める）に今の API でページ・file を置き、ページと file を 1 つずつ足して消し、返事の状態とレビューの印を付けて写しを取る。この image の migrate で新しい volume に移し、照らしの行がみな ok で、新しい API で同じ物が読め、消した URL が 410 で、次に置くページが消した番号を使わないかを見る。予行の途中の container は消さずに止め、落ちた時に log を出す。
- docs: [動かす](https://uraitakahito.github.io/pagetray/run.html) の起こす行と確かめを、切り替えの後の形（volume `pagetray-data-v1`・`/healthz` の JSON の版）にした。[release を出す](https://uraitakahito.github.io/pagetray/release.html) の rc の節を切り替えの手順にし、今の server（0.8.x）を直して出す道を消した（1.0.0 の後は出さない。戻す時は v0.8.0 の image と今の volume で起こす）。[CLI](https://uraitakahito.github.io/pagetray/cli.html) の章を新しい CLI の形にした（新しい API の形のページ（1.0.1 で [API の仕様](https://uraitakahito.github.io/pagetray/api.html) に入れた）の「CLI」の節の中身を移した）。

## 1.0.0-rc.1

API の版: 無くなった（今の API の版 1 との互換は無い。新しい API に版の数は無く、形の替わりは定義の release の tag との `smithy diff`（`ci/gen.sh --diff`）が守る）

AI-36 の作り直しの初めの候補（pre-release）。この版の image は、新しい server（`crates/server`。Smithy の定義 `model/` から作った骨の上に処理を入れた物）を `Containerfile.next` で作った物で、今の server（0.8.0）とは別の物。動いている置き場（`pagetray`）は替えない。roster の `.pagetray-version` は上げない（上げると、今の API を話す roster の試験が落ち、運用の image を作り直すと新しい server が今の volume で起きずに止まる。上げるのは切り替えの時、新しい volume と一緒に）。切り替え（AI-36 の段 8）までは、試しと予行にだけ使う。release に付ける CLI は今の CLI（`pagetray`。今の API に向けた物）で、新しい API に向けた CLI（`crates/cli-next`）は付けない。

- **API がみな替わった**（今の server との互換は無い。Product Manager の決め: AI-36）: protocol は restJson1、欄の名は camelCase、ページの番号 `n` は字、誤りは定義に書いた型（`X-Amzn-Errortype` と `{"message":…}`）、ページ送りは `nextToken`・`maxResults`、時刻は UTC だけ（24 字で残す）。header `Pagetray-Api` と `GET /api/version` は無く、版は `GET /healthz` の `version`。知らない送り手は 422 でなく、`fieldList` に `/actorRef` のある 400。送り手は castlist の新しい API（`v1.0.0-rc.1` の定義）で引く。形は [API の仕様](https://uraitakahito.github.io/pagetray/api.html)（1.0.1 で API の仕様に入れた）。
- **ページと file の URL は今のまま**（本文 `/{project}/{key}/{kind}-{n}.html`・file `/{project}/{key}/files/{語}-{n}.{拡張子}`）。消したページと file は 410 のまま。
- **DB の移行の SQL が替わった**: 新しい server は、新しい migrations（`crates/server/migrations/`）で新しい DB を作る。**今の volume（`pagetray-data`）では起こさない**（新しい server は今の server の DB を開かずに止める）。今のデータは、今の server の `GET /api/backup` の写しから `migrate --from … --to …` で新しい volume に移す（id・番号・消した番号・送り手・印・本文を守り、時刻を 24 字に揃え、行の数と digest・本文の SHA-256・時点・外のキーを照らす）。手順は [release を出す](https://uraitakahito.github.io/pagetray/release.html) の「rc を動かす時と切り替え」。
- **呼ぶ側に効く振る舞いの替わり**（くわしくは [API の仕様](https://uraitakahito.github.io/pagetray/api.html)。1.0.1 で API の仕様に入れた）:
  - 守りの層の時間切れ: 答えの頭まで 5 秒を過ぎれば 503 `Unavailable`（今の server には無かった）。backup も、写しを作るのに 5 秒を過ぎれば 503（「守りの層」「操作」）。
  - 一覧の引数は定義の形で見て 400（今の `limit` の丸めは無く、`maxResults` が 1〜1000 の外は 400。「探す」「直す今の振る舞い」）。
  - 一覧の頁は `createdAt` と id の組で続け、同じ時刻の行が頁の境で抜けず重ならない。画面の「続きを出す」も同じ（直した不具合。「直す今の振る舞い」）。
  - castlist の設定の形が違う時は、記録の置き場を作らずに 1 で終わる。castlist に聞けない時の記録の訳は、答えと同じ粗い字（「起こし方」「送り手」）。
  - 引数を付けない起こし方のほかは、`migrate --from <写し> --to <新しい DB>` だけを受け、違う引数は使い方を出して 2 で終わる（「データ」）。
- 画面（一覧の UI）と新着の知らせ（SSE）は今と同じ働き。画面に CSP を付けた。知らせの記録は camelCase。
- 止める合図では、走っている問い合わせを 3 秒まで待ってから閉じる（今の server は待たずに閉じていた）。
- image の中身・環境変数・port は今と同じ（binary は `/pagetray-server`）。起こし方は、volume のほかは今と同じ（volume は新しい物にする）。

## 0.8.0

API の版: 1（変わらない。引数・エンドポイント・答えの欄・code を足しただけなので、呼ぶ側は変えなくてよい）

**移行の SQL を足した（`0006_review.sql`）。この版が起きた後の DB では、0.7.0 までの版は起きない。** 上げる前に、DB の写しを取る（[動かす](https://uraitakahito.github.io/pagetray/run.html) の「版を上げる」）。戻す時は、その写しから戻す。

- レビューのやりとり（roster の `tpm ask review`・`tpm report review`・`tpm ask tpm --review`）を、一覧で追えるようにした。
  - DB: `pages` に `waits_on`（誰の返事を待つか。`review`・`tpm`。空は Product Manager）と `verdict`（レビューの判定）を、表 `page_targets`（ページが見た物。1 枚にいくつでも。ページを消すと一緒に消える）を足した。前からあるページは、どちらも空で、見た物も無い。
  - API: `POST /api/pages/reply` に `on=pm|review|tpm`（待ちの相手。無ければ `pm`）。待ちの相手が違えば何も替えずに `409`（答えたにする時も、今ほかの相手を待っているページを返事待ちにする時も。`review`・`tpm` は、返事待ちにしたページだけを答えたにできる）。`on` を `reply` 無しで書くと `400`。見た物はページ 1 枚に 100 個まで。`GET /api/pages` に `on`（`reply` と組で）と `verdict` の絞り。**`on` の無い `reply` は、Product Manager の分だけを返す**（レビュー待ち・上げた件は入らない。前からの呼ぶ側の数は変わらない）。新しく `POST /api/pages/review`（判定と見た物を JSON で書く）。ページの記録に `waits_on`・`verdict`・`targets`、知らせ（SSE）に `event: review` を足した。
  - 一覧の UI: レビューのページの行に判定の印（よい・気になる所あり・直すべき・見られなかった）と「見た物:」の link、依頼書の行に「見る物:」の link、見られたページの行に「レビュー: review-N 判定」。待ちの印は相手ごとに「レビュー待ち」「レビュー済み」・「上げた」「決まった」。操作の帯に「レビュー待ち N 件」「上げた N 件」（押すとそれだけに絞る。0 件なら出ない）。絞り込みの列の「返事」に「レビュー待ち」「上げた」を、新しく「判定」を足した。tab の題と「返事待ち N 件」は、今までどおり Product Manager の分だけ。
  - CLI: `pagetray page reply --on review|tpm`、`pagetray page list --on … --verdict …`。`page list` の表の返事の状態の欄は、Product Manager のほかを待つ物に `waiting:review` のように相手を添える。`--json` の欄に `waits_on`・`verdict`・`targets` を足した。
- **0.8.0 より前の置き場は、知らない `on` を黙って捨てる**（Product Manager の返事待ちにしてしまう）。`on` を書く呼ぶ側は、先に `GET /api/version` で版を見る。

## 0.7.0

API の版: 1（変わらない。エンドポイントを 1 つ足しただけなので、呼ぶ側は変えなくてよい）

移行の SQL は足していない（0.6.0 と同じ volume で起き、0.6.0 へもそのまま戻せる）。起こし方・環境変数・image の中身も変わらない。

- 不正終了の原因を、後から調べられるようにした。自分の終わり方と、時刻つきの記録を、volume の `/data/logs/` に残す（[動かす](https://uraitakahito.github.io/pagetray/run.html) の「落ちた後に調べる」）。`container logs` は container を起こし直すと消えるが、こちらは残る。
  - 起きるたびに、前回の終わり方を 1 行で出す（`previous: …`）: きれいに止まった・止める合図は受けたが終わり切らなかった・panic（場所と文）・誤りで終わった（訳）・停止の印なし（最後に生きていた時刻）。
  - 記録の file（`server.log`）には、今までの行に加えて、問い合わせごとの 1 行（method・path・status・かかった時間）を書く。
  - **ディスクの上限**: 記録は 1 MiB × 4 file で回し、終わり方の印は 64 KiB まで。合わせて 4 MiB と 64 KiB を超えない。書けない時も pagetray は動く（行を捨てる）。
  - `GET /api/logs` が、印と記録を古い順の字で返す（止めずに読める）。
- **log の行の形が変わった**: `container logs` に出るどの行も、頭に時刻（UTC）と重さ（`INFO` など）が付く（`2026-01-02T03:04:05.000000Z  INFO pagetray_server: pagetray 0.7.0 listen=… db=…`）。行の中の文（`pagetray <版> listen=… db=…`・`put …`・`remove …` など）は変わらない。初めの行は、前回の終わり方になった。問い合わせごとの行は `container logs` には出ない（量を増やさないため）。誤りの行（`error: …`・`castlist: …`）は、stderr でなく stdout に出る。
- 止める合図で終わる時、止まる前に `signal SIGTERM`（か `SIGINT`）の行を出す。起きられずに終わる時の code は、前と同じ 1。
- CLI は変えていない。

## 0.6.0

API の版: 1（変わらない。引数と答えの欄と code を足しただけなので、呼ぶ側は変えなくてよい）

**移行の SQL を足した（`0005_senders.sql`）。この版が起きた後の DB では、0.5.0 までの版は起きない。** 上げる前に、DB の写しを取る（[動かす](https://uraitakahito.github.io/pagetray/run.html) の「版を上げる」）。戻す時は、その写しから戻す。

- ページと file の送り手を記録する。置く時に付随する id（`actor_issuer`・`actor_ref`）を書くと、受けたその時に castlist に送り手を聞き、答え（アクターの id・名・種類と、答えた時刻）を残す。
  - 設定: 環境変数 `PAGETRAY_CASTLIST_URL`（聞く先。`http://<host>:<port>`）。無ければ castlist に聞かず、付随する id だけを残す（未確認）。本番は `http://castlist.box:8080`（container の中から、castlist の container に名でつなぐ）。
  - 設定: 環境変数 `PAGETRAY_CASTLIST_LINK_URL`（一覧の UI の、castlist のアクターの画面への link の頭。`http://<host>:<port>`。既定 `http://127.0.0.1:8802`）。Product Manager が host の browser で開く所なので、聞く先と別に決める。形が違えば起きない。起きた時の log の頭の行に ` castlist=<聞く先> castlist_link=<link の頭>`。
  - API: `POST /api/pages`・`POST /api/files` に `actor_issuer`・`actor_ref`（両方書くか、両方書かない。片方だけは `400`）。castlist に聞けない（つながらない・1 秒で答えない・`200` でない）時は `503`、castlist に登録の無い送り手は `422` で、どちらも何も置かない。ページと file の記録に `sender` の欄を、`GET /api/pages`・`GET /api/files` に `actor=<アクターの id>` の絞りを足した。一覧の UI から上げた file は、付随する id を読まない。
  - castlist を待つ間は書く取引を始めないので、ほかの置く要求と一覧は待たされない。
  - DB: 表 `senders`（足すだけ。書き換えと消しは trigger が断る）と、`pages.sender_id`・`files.sender_id`（`senders.id` への外部キー）を足した。前からある行は空（送り手なし）。読む接続と書く接続の両方で `foreign_keys` と `recursive_triggers` を付け、起きる時に `PRAGMA foreign_key_check` で合わない行があれば起きない。
  - 一覧の UI: 送り手を記録したページと file の行に、castlist の名（castlist の URL があれば、`PAGETRAY_CASTLIST_LINK_URL` を頭にした、castlist のアクターの画面への link）と、その下に小さく付随する id。castlist に聞かなかった送り手は「未確認」。絞り込みの列に「送り手」。
- CLI は変えていない（付随する id を書く道は、まだ無い）。

## 0.5.0

API の版: 1（変わらない。足しただけなので、呼ぶ側は変えなくてよい）

**移行の SQL を足した（`0004_reply.sql`）。この版が起きた後の DB では、0.4.2 までの版は起きない。** 上げる前に、DB の写しを取る（[動かす](https://uraitakahito.github.io/pagetray/run.html) の「版を上げる」）。戻す時は、その写しから戻す。

- Product Manager の返事が要るページを、見分けられるようにした。ページに、返事の状態（返事待ち・答えた）を持たせる。
  - DB: `pages` に `asked_at`（返事待ちにした時刻）・`answered_at`（答えた時刻）を足した。前からあるページは、どちらも空（返事を求めていない）で、印は付かない。
  - API: `POST /api/pages/reply?project=…&key=…&kind=…&n=…&state=waiting|answered` で、ページ 1 枚の状態を書く。`GET /api/pages` に `reply=waiting|answered` の絞りを、ページの記録に `asked_at`・`answered_at` を、知らせ（SSE）に `event: reply` を足した。
  - 一覧の UI: 返事待ちのページの行に「返事待ち」、答えた行に「答えた」の印。操作の帯に「返事待ち N 件」（押すと返事待ちだけに絞る。0 件なら出ない）、tab の題にも件数。絞り込みの列に「返事」。状態が書かれると、押さずに替わる（本文の枠は読み込み直さない）。
  - CLI: `pagetray page reply <page> --waiting|--answered` と、`pagetray page list --reply waiting|answered`。`page list` の表に、返事の状態の欄（役割の後ろ）を足した。**tab 区切りの出力を欄の位置で読んでいる script は、URL と題が 1 つ後ろへずれる**（`--json` は変わらない）。
- 状態を書くのは呼ぶ側（roster の `tpm ask pm`・`tpm answer`）。置き場は、だれが書いてよいかを見ない。browser の中のページからは書けない。

## 0.4.2

API の版: 1（変わらない。呼ぶ側は変えなくてよい）

- 一覧の UI: ページが置かれると、一覧の列と絞り込みの列が、押さずに新しくなる。本文の枠（読んでいるページ）は読み込み直さない。
  - 新着の数（tab の題の「(N)」と新着の印）は、今の絞り込みで一覧の列に入ったページだけを数える（前は、ほかの project のページも数えていた）。
  - 一覧の列を下へ送っている時は、見ていた行の位置を保ち、新着の印「● 新着 N 件（上へ）」を出す（押すと一覧の列の頭へ送る）。古い方の続きを見ている時は、前と同じく「（読み直す）」。
  - 置き場を起こし直して知らせがつなぎ直った時にも、一覧の列を新しくする。
  - 変えたのは一覧の UI の template の script だけ。前の版で開いていた tab は、1 度読み直すと新しい動きになる。
- 文書の本: DB の作りの章などから「表の形は API の仕様に入らない」を消した。呼ぶ側の repo の名を roster に替えた。
- `ci/docs-build.sh`: pagefind が無い時に、正しい誤りの文を出す。
- サーバーの API の動きは 0.4.1 と同じ。移行の SQL は足していない（0.4.1 に戻しても、同じ DB で起きる）。

## 0.4.1

API の版: 1（変わらない。呼ぶ側は変えなくてよい）

- 文書の本に「DB の作り」の章を足した（表ごとの列・型・空を許すか・主キーと一意と索引と、表どうしの結びの図）。表の形は、前と同じく API の仕様に入らない。
  - 章と本物の DB（移行を当てた後の作り）を突き合わせる試験（`tests/schema_doc.rs`）を足した。表や列を変えて章を直さないと、CI の `test` が落ちる。
- 用語集に、file（`files`）・消した番号（`removed`・`files_removed`）・全文の索引（`pages_fts`）・移行の行を足した。本の概要の章の表に、CLI と用語集の章を足した。
- サーバーの API の動きは 0.4.0 と同じ。移行の SQL は足していない（0.4.0 に戻しても、同じ DB で起きる）。

## 0.4.0

API の版: 1（変わらない。エンドポイントを足しただけ。呼ぶ側は変えなくてよい）

- file（画像・PDF・字の file）を置く・探す・消すエンドポイントを足した（足しただけ。前からある呼ぶ側は変えなくてよい）。
  - `POST /api/files`・`GET /api/files`・`DELETE /api/files` と、中身を返す `GET /<project>/<key>/files/<語>-<n>.<拡張子>`。受ける種類は png・jpg・jpeg・gif・webp・pdf・txt・log・md・csv・json で、1 つ 16 MiB まで。形は docs の「API の仕様」。
  - `GET /api/events` は、file が置かれると `event: file` で file の記録を送る。ページの知らせ（名の無い event）は前のまま。
- 移行 `0003` を足した（表 `files`・`files_removed`）。当てた後は、写しから戻さないと前の版に戻せない（前の版は、0003 を当てた DB では起きない）。
  - DB の写し（`/api/backup`）にも file が入り、その分大きくなる。
- CLI に `file list`・`file view`・`file put`・`file delete` を足した。形は docs の「CLI」。
  - `file put` は、画像と PDF を `--reviewed` が無いと置かない。字の file は秘密の形（token・鍵の頭）を探し、当たれば置かずに行の番号を出す（`--allow-secret` で置ける）。JPEG に EXIF があれば知らせる。どれも置き場に送る前に止まる。
  - `file delete` は、`page delete` と同じく `--yes` を付けた時だけ消し、`PAGETRAY_NO_DELETE` で止まる。
  - `file put` は、0.4.0 より前の置き場（`/api/files` が無い）には置けない（置き場が断り、code 1 で止まる）。
- 一覧の UI の Key の画面（`/<project>/<key>/` など）に、file の枠（`#files`。その Key の file の図の見本・名・大きさ・上げた人・時刻・参照の path）と、上げる枠（`#upload`）を足した。
  - 上げる枠は、file を選ぶか落とすと見本（図・字の頭の 20 行・PDF は名と大きさ）を出し、「秘密が写っていないか見た」に印を付けるまで送れない。拡張子と 16 MiB は送る前に見る。
  - 守りを 1 か所だけ緩めた: `POST /api/files` は、`Origin` が `http://<要求の Host>` と同じで `Sec-Fetch-Site` が無いか `same-origin` なら通す。その時は、引数に関わらず役割 `product-manager`・workspace 空で記録し、`n`・`created_at` は読まない。`Origin: null`・ほかの port や名・ほかの道（`POST /api/pages`・`DELETE`）は前のまま `403`。
  - `POST /api/files` の `role` が無い時の答えが、axum の字から JSON の `400`（`{"error":…}`）に替わった（code は前と同じ `400`）。
- 文書の本を、本物の browser で見る試験（`e2e/docs-tests/`）を足した。検索・言葉の切り替え・図が動くかを、CI の job `docs` が見る。

## 0.3.2

API の版: 1（変わらない。呼ぶ側は変えなくてよい）

- 一覧の UI の 4 つの区画に、名を決めた: 操作の帯（`#toolbar`）・絞り込みの列（`#filters`）・一覧の列（`#list`）・本文の枠（`#viewer`）。
  - HTML に id と読み上げ用の名（`aria-label`）を付けた。見た目は変わらない。`<nav>` の `aria-label` は「絞り込み」から「絞り込みの列」に、`<body>` の `data-open` は `data-viewer` に替わった。
  - URL の引数（`open=` など）は変えていない。
- 文書の本に「用語集」の章を足した（置き場の物・API・一覧の UI の語。語・code の名・意味・使わない言い方）。
- 一覧の UI に icon を付けた。browser が `/favicon.ico` を取りに行かなくなり、console に 404 が出なくなる。
- 一覧の UI を、本物の browser で見る試験（`e2e/`。Playwright）を足した。image にも CLI にも入らない。
  - 動いている置き場に向けて流せる、読むだけの試験も足した。版を上げた後の「確かめる」で、browser で一覧を見る代わりに使う（[動かす](https://uraitakahito.github.io/pagetray/run.html)）。
- サーバーの API の動きは 0.3.1 と同じ。移行の SQL は足していない（0.3.1 に戻しても、同じ DB で起きる）。

## 0.3.1

API の版: 1（変わらない。呼ぶ側は変えなくてよい）

- 文書と出力の語を替えた（動きは変わらない）: 「口の約束」を「API の仕様」に、「口の版」を「API の版」に、1 つ 1 つの「口」を「エンドポイント」に。
  - CLI の出力も替わる: `pagetray status` の「口の版: 1」が「API の版: 1」に、版が合わない時の文が「置き場（…）の API の版は …」に。出力の字を読んでいる script があれば直す（終わりの code と `--json` の欄は変わらない）。
  - HTTP の形（path・header `Pagetray-Api`・JSON の欄）は変えていない。
- 文書の本の冒頭から、もとの repo から分けた経緯の 1 文を消した。
- サーバーの動きは 0.3.0 と同じ。移行の SQL は足していない（0.3.0 に戻しても、同じ DB で起きる）。

## 0.3.0

API の版: 1（変わらない。呼ぶ側は変えなくてよい）

- CLI（`pagetray`）を足した。置き場を端末から操作する。命令は `status`・`page list`・`page view`・`page put`・`page delete`・`page watch`・`browse`・`backup`・`api`・`completion`。
  - `page delete` は、まず消す物を一覧で出し、`--yes` を付けた時だけ消す。環境変数 `PAGETRAY_NO_DELETE` が付いていれば、消す命令（`api` の `DELETE` も）は何もせずに止まる。
  - release に、macOS（arm64）用の binary（`pagetray-v0.3.0-aarch64-apple-darwin.tar.gz`）と checksum が付く。image と同じ走査を通った物だけが付く。使い方は docs の「CLI」。
- サーバーの binary の名を `pagetray` から `pagetray-server` に替えた（`pagetray` の名は、人が打つ CLI が使う）。
  - image の中の file は `/pagetray-server` と空の `/data`。`ENTRYPOINT` も替えたので、`container run` の 1 行は変わらない。
  - API・環境変数（`PAGETRAY_DB`・`PAGETRAY_LISTEN`）・起きた時の 1 行（`pagetray <版> listen=… db=…`）は変わらない。
- 移行の SQL は足していない。

## 0.2.0

API の版: 1（前の 0.1.0 と同じ形。呼ぶ側は変えなくてよい）

- 名前を pagestore から pagetray に替えた。
  - binary は `pagetray`、起きた時の 1 行は `pagetray <版> listen=… db=…`。
  - 環境変数は `PAGETRAY_DB`・`PAGETRAY_LISTEN`（前の `PAGESTORE_DB`・`PAGESTORE_LISTEN` は読まない。既定の値は同じ）。
  - 一覧の UI が browser に覚える未読の印は、前の名で覚えた物も読む。
- `GET /api/version` を足した。どの答えにも header `Pagetray-Api` が付く。
- 移行の SQL は足していない（0.1.0 の DB が、そのまま使える。0.1.0 に戻しても、同じ DB で起きる）。
- 当てた移行の SQL が変わっていないかを見る試験を足した。

## 0.1.0

skills の repo の `pagestore/` として作った物（API・一覧の UI・新着の push・消すエンドポイント・DB の写し）。この repo には、その履歴ごと移した。
