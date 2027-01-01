message-records を呼ぶ側（[roster](https://github.com/uraitakahito/roster)・[lightboard](https://github.com/uraitakahito/lightboard)・[CLI](../cli.html) の `message-records` など）が頼ってよい形を書く。API は Smithy の定義（`model/model/message-records.smithy`。名前空間 `ai.messagerecords`）から作る。protocol は `aws.protocols#restJson1`。

守るのは、データ（メッセージの記録と、その送り手）と、そこから決まる振る舞い（書き足しは届く順に依らない・状態は前へだけ進む など）。

このページの上の章（「共通の決まり」から「定義の取り方」まで）は、手で書いた決まり。その下の操作ごとの道・引数・本文の欄・答え・誤りの形は、定義から作った OpenAPI（3.1）を [Redoc](https://github.com/Redocly/redoc) で描いた物で、定義のとおりに見られる。

- 操作ごとの説明の文は、定義に書いた doc の字のまま（日本語）。英語バージョンのドキュメントから開いても説明は日本語で、Redoc の画面の字（`Responses` などの見出し）は英語。手で書いた章は、英語バージョンでは英語。
- OpenAPI に載るのは定義の 4 つの操作（下の「操作」）と、その誤り。手の道（SSE・backup・logs）・守りの層・書き足しの決まりは、手で書いた章にだけある。
- 手で書いた章の原文は `docs/api-guide/src/guide.md`（英語は `docs/po/en.po` の訳）。`ci/docs-build.sh` が日本語と英語の Markdown にして、このページの OpenAPI の頭の説明に入れる。
- OpenAPI の JSON は `docs/api-reference/message-records.openapi.json`。`ci/gen.sh` が定義から作り、CI の `ci/gen.sh --check` が定義と合うかを見る（[開発](../development.html) の「定義と生成」）。

# 共通の決まり

castlist の API の「[共通の決まり](https://uraitakahito.github.io/castlist/api.html)」と同じ決まりに従う。共通の形（誤り・時刻・ページ送り）は、castlist の定義の `ai.common` を、castlist の release の tag で固めて取る（下の「定義の取り方」）。

| 決まり | 形 |
|---|---|
| 道の頭 | API は `/api/` の下。`/healthz` だけは外 |
| protocol | `aws.protocols#restJson1`。誤りの種類は header `X-Amzn-Errortype` と本文の `message` |
| 欄と引数の名 | camelCase（`sessionIssuer`・`sessionRef`・`sentAt`・`deliveredAt`・`replyTo`・`createdAt`・`updatedAt`・`maxResults`・`nextToken`） |
| 時刻 | RFC 3339 の UTC（末尾 `Z`。`ai.common#DateTime`）。時差の付いた時刻（`+09:00`）は生成した層が 400 で断る。残す字は UTC・ミリ秒まで・24 字（`2026-11-24T00:00:00.000Z`）にそろえ、字の順が時刻の順になる |
| 誤り | 定義に書いた型だけ: 400 `ValidationException`・500 `InternalError`（server の中の失敗。訳は記録に書き、答えは決まった字。`@retryable` は付けない）・503 `Unavailable`（混んでいる・時間切れ・呼ぶ先の castlist が答えない。`@retryable`）。守りの層が断る 403 `Forbidden`・413 `PayloadTooLarge`・503 `Unavailable` は、service の `errors` に置き、どの操作の誤りにも入る。生成した層の外の道（SSE・backup・logs）の誤りも、同じ形で返す（logs の 404 `NotFound` も）。生成した層が自分で返す物は、知らない道の 404 `UnknownOperationException`（本文は `{}`）・知っている道の違う method の 405・読めない引数の 400 `SerializationException`・違う `Content-Type` の 415 `UnsupportedMediaTypeException` |
| 誤りの文の言語 | 誤りの `message` は、頼みの `Accept-Language` の言語で返す（2.1.0 から）。言語は日本語（`ja`）と英語（`en`）。並びを前から見て、初めに当たった物を選ぶ（`ja-JP` は `ja`。重み `;q=` と `q=0` は見ない。header の行が 2 つあれば、初めの行だけを見る）。**header が無い・`*`・どちらでもない言語（`fr` など）は、英語**。日本語で受けるには `Accept-Language: ja` を付ける（[CLI](../cli.html) と roster と lightboard は、いつも言語を付ける）。誤りの種類（`X-Amzn-Errortype`）と状態の数は、言語で変わらない。守りの層と手の道（backup・logs）が断る文も、同じ決まりで返す。生成した層が自分で返す文（定義の形の検査の 400・生成した層が読めない本文・知らない道）は、いつも英語（同じ 400 `SerializationException` でも、守りの層が本文を読み切れない時の文は、頼みの言語）。文は `crates/server/locales/{en,ja}/main.ftl` に在る（足し方は [開発](../development.html) の「外に出す文」） |
| ページ送り | `@paginated`。`maxResults`（1〜1000。既定 100）と、前の答えの `nextToken` をそのまま渡す |
| 状態の数 | 決まっている物は `@http` の `code`。答えで替わる物だけ `@httpResponseCode`（`PutMessage` の 201・200） |
| 決まった字の欄 | メッセージの記録の `state` などは、enum でなく `@pattern` の字で書く（castlist と同じ訳: codegen-server 0.1.40 の作る protocol の試験が、要る enum を空の字から作って落ちる） |
| 知らない欄と引数 | restJson1 は読み飛ばす。重ねられない引数を 2 度付ければ初めの物を使う |
| バージョン | バージョンの header とバージョンだけを返す道は無い。形のバージョンは、service のバージョン（`GET /healthz` の `version`）と、定義の release の tag との `smithy diff`（`ci/gen.sh --diff`。壊す変わりで落ちる）で守る |

呼ぶ側は、知らない欄を読み飛ばし、`message` の文で分けないこと（誤りは状態の数と `X-Amzn-Errortype` で見分ける。`message` の字は、頼みの言語とバージョンで変わる: 上の表の「誤りの文の言語」）。

# 操作

| 操作 | 道 |
|---|---|
| `GetHealth` | `GET /healthz`（`{"status":"ok","version":…,"legacySenderQueries":…}`。数は下の「送り手の古い名」） |
| `PutMessage` | `PUT /api/projects/{project}/messages/{id}`（本文は JSON。引数 `sessionIssuer`・`sessionRef`。古い名 `actorIssuer`・`actorRef` は 4.0.0 から 400） |
| `ListMessages` | `GET /api/messages`（引数 `project`・`key`・`to`・`from`・`state`・`heading`・`q`・`sort`・`maxResults`・`nextToken`） |
| `GetMessageFacets` | `GET /api/messages/facets`（引数 `to`・`from`・`key`。1.2.0 から） |

手の道（Smithy の外）: 新着の知らせ `GET /api/events`（SSE）・`GET /api/backup`・`GET /api/logs`。画面の道は無い（2.0.0 で外した。下の「画面」）。

- `/api/` の下の道は、みな生成した層か、名指した手の道に行く。名指していない道（2.x のページの本文 `/{project}/{key}/{kind}-{n}.html`・file の中身 `/{project}/{key}/files/…` も）は、生成した層が 404 `UnknownOperationException` で答える。
- `GET /api/backup`（`crates/server/src/hand.rs`）: DB の隣の一時の file（`<DB>.backup-<pid>-<番号>`）に `VACUUM INTO` で揃ったバックアップを作り、開いてから名を消し（作る・開く・名を消すは別の task でするので、写しを作る間に時間切れで 503 を返しても、client が切っても、一時の file は残らない。止める合図で、写しを作る途中に process が終わった時だけは残り得る）、`application/vnd.sqlite3`（`Content-Disposition: attachment; filename="message-records.db"`）で読みながら送る。読む接続で作る（写しを作る間、書く物を待たせない）。誤りは restJson1 の形の 403 `Forbidden`（下の 1 つ目）・503 `Unavailable`・500 `InternalError`。時間切れは答えの頭まで（写しを作る間）を数え、送る間は数えない（下の「守りの層」）。写しを作るのに 5 秒を過ぎれば 503 `Unavailable`。
  - browser の中のページからの要求（`Origin` が付いた、か `Sec-Fetch-Site` が `none` でない値で付いた）は、バックアップを作る前に 403 `Forbidden` で断る（5.1.3 から。t-w33t。前は断らなかった）。GET でも DB をまるごと写す重い仕事なので、ほかの site のページや、127.0.0.1 の別の口のページ（artifact-shelf の置いたページ・lightboard など）に `<img src="http://127.0.0.1:8806/api/backup">` を繰り返し読ませて、CPU と volume の書き込みを使わせない（中身はそのページから読めない）。browser はページから出した要求に `Sec-Fetch-Site` を必ず付け、ページはそれを替えられない。守りの層は `GET`・`HEAD` の `Origin` を通すので、この道が自分で見る。`curl`・roster・CLI は、どちらの header も付けない（今どおり返す）。browser から取れるのは、人が URL を打った時（`Sec-Fetch-Site: none`）だけ。
  - `HEAD` には、バックアップを作らずに状態 200 と header（`Content-Type`・`Content-Disposition`）だけを返す（5.1.3 から。前は GET と同じに作ってから本文を捨てていた）。上の断る形の `HEAD` は 403。
- `GET /api/logs`: `text/plain; charset=utf-8` で、終わり方の印と、古い順の記録（中身の形は [動かす](../run.html) の「落ちた後に調べる」。行の形は仕様に入らない）。記録の置き場が無い時（Router を直に呼ぶ試験）は 404（形は restJson1 の `NotFound`）。

# 送り手

メッセージの記録の「送った側」の書き込み（下の「書き足しの決まり」）に付随する id（`sessionIssuer`・`sessionRef`）を書けば、[castlist](../glossary.html)（セッションの本当の id と名を持つ、message-records を動かす環境の別の container のサーバー）に送り手を聞き、答えと一緒に残す。後から castlist の答えが変わっても、残した物は変えない。

- castlist の居場所は `MESSAGE_RECORDS_CASTLIST_URL`（聞く先）。`http://<host>:<port>` の形だけ（後ろの `/` はよい。path・利用者の名・`https://`・port の無い物・port 0 は、起きる前に断る）。空か無ければ castlist は無い。起こす binary（`message-records-server`。下の「起こし方」）が、DB を開く前に `Castlist::from_env` で見て、形が違えば止まる。画面の link の頭 `MESSAGE_RECORDS_CASTLIST_LINK_URL` は、2.0.0 で画面と一緒に無くした（書いてあっても読まない。形の違う値でも起きる）。
- 聞くのは `ResolveSessions`（`POST /api/sessions/resolve`、本文 `{"issuer":…,"refs":[…]}`）を 1 度。castlist の定義から作った client（`crates/castlist-client/`）で呼ぶ。書く取引を始める前に聞く（castlist を待つ間、書く接続を握らない）。
- HTTP の client は、`aws-smithy-http-client` の hyper の作りの、TLS の無い HTTP/1.1（`Builder::new().build_http()`。features は `default-client` だけ。`default-client` は証明書を読む crate（`rustls-native-certs`・`rustls-pki-types`）を引くが、TLS の実装（rustls・aws-lc・ring・s2n）は入らない）。接続は使い回さない（`pool_max_idle_per_host(0)`。1 度ごとにつなぐので、castlist が閉じた古い接続で落ちることがない）。
- 待つのは 1 度に 1 秒（つなぐ・送る・答えを読み終えるまでの全部。client の `operation_timeout`）。送り直さない（`RetryConfig::disabled()`。castlist の `Unavailable` は `@retryable` だが、送り直すかは message-records の呼び手が決める）。
- castlist は `Host` が 127.0.0.1・localhost でない要求と、`Origin` の付いた書く要求を断るので、つなぐ先がどこでも `Host: 127.0.0.1` で送り、`Origin` は付けない。
- 答えの見方: 聞いた `ref` の答えが無い・`asOf` が無い（生成した client は、答えに無い `@required` の欄を既定の値で埋めるので、1970 年の初めの時刻は無い物とする）・セッションの `id` が `ai.common#SessionId` の形でない（答えに入れて返す）・`kind` が `ai`・`human` でない・`name` が 1〜128 字でないか制御字を持つ、のどれかなら読めない答えとする。答えの大きさの上限は持たず、1 秒の時間切れに任せる。

| castlist の答え | message-records の答え | 残す物 |
|---|---|---|
| 送り手を知っている | 201 か 200。`sender` に `issuer`・`ref`・`session`（`id`・`name`・`kind`）・`resolvedAt`（答えの `asOf`） | 記録と、送り手の行（答えた時刻は残す字の 24 字） |
| 送り手を知らない（`session` が無い） | 400 `ValidationException`（`message` は、日本語なら「castlist に登録の無い送り手（…）」。`fieldList` の path は `/sessionRef`） | 何も残さない（書き足しなら何も替えない） |
| つながらない・1 秒で答えない・2xx でない・読めない | 503 `Unavailable`（`message` は、聞けない訳ごとの 1 文で、頼みの言語。日本語なら「castlist に聞けない（訳）。…」。訳は記録にも書く。記録の訳は、頼みの言語に依らない決まった英語の字（`castlist: cannot connect ref=…` の形。訳は `no answer within 1 second`・`cannot connect`・`castlist returned <status>`・`cannot read the answer`・`the answer has an unexpected shape`・`the answer lacks the sender that was asked for` の 6 つ）で、答えと同じ粗さ。つなぎの誤りの細かい字（hyper の誤り）は、答えにも記録にも書かない） | 何も残さない |
| castlist が無い（`MESSAGE_RECORDS_CASTLIST_URL` が空） | 201 か 200。`sender` は `issuer`・`ref` だけ | 記録と、答えの欄の空の送り手の行 |

呼び手は、`fieldList` に `/sessionRef` のある 400 を「castlist に登録が無い送り手（session が castlist に登録されてから打ち直す）」と見分ける。503 は、少し待ってから送り直す。

- 知らない送り手を 400 にするのは、castlist の `PutEvent` が、引けない `by` を 400 `ValidationException` にするのと同じにするため（誤りの型を増やさない）。
- 送り手の行は足すだけ（trigger が書き換えと消すのを断る）で、記録の送り手を入れるたびに 1 行（同じ送り手でもまとめない）。記録と同じ取引で足す。2.x のページと file の送り手の行は、3.0.0 の移行でページと file の表を落とした後も残る（足すだけの表なので消さない）。
- `sender` は `ai.messagerecords#Sender`（`ref` は castlist と同じ `ai.common#SessionRef`、`session` は `ai.common#SessionSummary`）。server の骨は、答えにだけ使う形の決まり（`SessionSummary` の `id`・`kind` の `@pattern`）にも使わない検査の関数を作るので、`ci/gen.sh` が骨の `lib.rs` の頭に `#![allow(dead_code)]` を足す。

# 送り手の古い名

3.1.0 で、送り手の名を「アクター」から「セッション」に替えた（castlist 4.1.0・artifact-shelf 1.1.0 と同じ。t-2gjz）。3.1.0 は古い名と新しい名の両方を受けた。4.0.0 は古い名を断る（artifact-shelf 2.0.0 と同じ）。

| 古い名 | 新しい名 | 3.1.0 | 4.0.0 |
|---|---|---|---|
| 引数 `actorIssuer`・`actorRef`（`PutMessage`） | `sessionIssuer`・`sessionRef` | 両方受けた | 古い名が 1 つでもあれば（新しい名と同じ値でも）400 `ValidationException`（下） |
| 答えと新着の知らせの `sender.actor` | `sender.session` | 両方載せた（同じ物） | `session` だけ |
| DB の列 `senders.actor_*`・索引 `senders_actor` | `session_*`・`senders_session` | 替えない | 移行 `0004_rename_session.sql` で替える（[DB](../db.html) の `senders`） |

- 古い名の断り: 何も置かず、castlist にも聞かない。`message` は、日本語なら「古い名 actorIssuer・actorRef は、4.0.0 から受けない。sessionIssuer と sessionRef を使う」。`fieldList` の path は古い名（`actorRef` があれば `/actorRef`、無ければ `/actorIssuer`）。
- 断った要求は、`logs/server.log` に `legacy-sender-query` の warn の行を 1 行書き（`operation=PutMessage issuer=<送り手の issuer か ->`。ref の値は書かない）、`/healthz` の `legacySenderQueries` を 1 足す（起きてからの数。server.log は回るので、数は `/healthz` で見る）。呼ぶ側に古い名が残っていないかを、この数で見る。
- 定義（`model/model/message-records.smithy`）には、断るために古い名の引数を `@deprecated` のまま残した（形を持たないと、生成した層が知らない引数として読み捨てる）。

# メッセージの記録（PutMessage・ListMessages）

ほかの道具（roster。AI のメンバーどうしのメッセージを NATS で配る）が、「誰が誰に何を送り、いつ届いたか」の記録の写しを置き場に置く（1.1.0 から）。lightboard の `/messages` が、この記録を見せる。置き場は**見せるだけ**: メッセージを配らず、時刻を比べて状態を決めず、期限を持たない。状態は、呼ぶ側が書いた字を、そのまま残して返す。消す操作は無い。

## 置く・書き足す（PutMessage）

`PUT /api/projects/{project}/messages/{id}`。同じ project と id に、何度打ってもよい。初めての id なら作って 201、もうある id なら書き足して 200。答えは、書いた後の記録（下の「記録」）。

| 欄・引数 | 決まり |
|---|---|
| `project`（道） | 英数字と `.` `_` `-` で 1〜255 字。`.`・`..`・`api` は 400（server） |
| `id`（道） | 英数字と `.` `_` `-` で 1〜128 字。呼ぶ側が付ける（project の中で 1 つ）。`.`・`..` は 400（server） |
| `sessionIssuer`・`sessionRef`（引数） | 送り手の付随する id（古い名 `actorIssuer`・`actorRef` は 400。下の「送り手の古い名」）。`sessionIssuer` は英小文字・数字・`-`・`.` で 1〜64 字、`sessionRef` の形は `ai.common#SessionRef`（castlist と同じ。`種類:値` で、値は制御字の無い 1〜256 字。空白や `/` も通る）。両方書くか、両方書かない（片方だけは 400）。castlist に聞いて残すのは、「送った側」の書き込みの時だけ（下の「書き足しの決まり」） |
| `key` | 任意。Key（課題の名）。`project` と同じ形（`.`・`..` は 400） |
| `heading` | 要る。メッセージの見出しの名。英小文字で始まり、英小文字・数字・`-` で 1〜32 字（名の一覧は server が持たない） |
| `from`・`to` | 要る。送り手・受け手の名。1〜200 字 |
| `text` | 要る。本文。1〜8000 字。字のまま持つ（HTML として解釈しない） |
| `sentAt` | 要る。送った時刻。UTC の RFC 3339 で、ミリ秒まで（細かい時刻は 400） |
| `state` | 要る。下の「状態」のどれか |
| `deliveredAt` | 任意。届いた時刻（`sentAt` と同じ形） |
| `via` | 任意。どの時に渡したかの名（`heading` と同じ形） |
| `deliveries` | 任意。受け手に本文を出した回数（呼ぶ側が数えて書く）。1 以上 |
| `replyTo` | 任意。返事の先のメッセージの id（`id` と同じ形。その記録が在るかは見ない） |
| `toProject` | 任意（4.1.0 から）。宛先の project の名（ほかの project の受け手へ送った物だけ）。`key` と同じ形（`.`・`..` は 400） |
| `routeId`・`causeId` | 任意（4.2.0 から）。道の id（道を開いた頼みの id）と、元の頼みの id（この送りを出す元になった頼み）。`id` と同じ形 |
| `causeBy` | 任意（4.2.0 から）。道への入り方: `opened`（この頼みが道を開いた）・`reply`（返事の先で、その頼みの道に入った）・`named`（呼ぶ側が元の頼みを名指した）・`picked`（呼ぶ側が、使われていない頼み 1 つから選んだ）・`outside`（道に入らない送り）。書き足しを合わせた記録が `outside` なのに `routeId` か `causeId` を持てば 400（別々の書き込みで揃っても。server。何も替えない） |
| `relayedAt`・`ceoInputAt`・`pmInputAt` | 任意（4.2.0 から。`ceoInputAt` は 5.1.0 から）。`relayedAt` は `ask-human`（前の名 `ask-ceo`・`ask-pm`。同じ物）の行の、TPM が HUMAN に伝えた時刻（送った後の書き足しで入れる）。`ceoInputAt` は `answer` の行の、answer の前の、TPM の居場所への最後の人の入力の時刻。`pmInputAt` は `ceoInputAt` の前の名で、同じ物（どちらで書いてもよい。両方を書くなら同じ時刻にする。違えば 400 で、何も替えない。前の名は後のバージョンで外す）。どれも `sentAt` と同じ形。置き場は、見出しとの組を見ない |

- 字の長さは、byte でなく字（Unicode の符号位置）で数える。長さと形の違いは、生成した層が 400 `ValidationException`（`fieldList` に欄の path）。読めない時刻（時差の付いた物・数）と JSON でない本文は 400 `SerializationException`。
- 検査の順: 引数と本文の形（400）→ `.`・`..`・`api`・時刻の細かさ・答えた時刻の 2 つの名の食い違い・付随する id の組（400）→ castlist（400・503。「送った側」の書き込みの時だけ）→ DB（503・500）。前で断れば、後は見ない（castlist に聞かない・何も替えない）。
- 混んでいて書く接続を 2 秒待っても取れなければ 503 `Unavailable`。409 は無い（同じ id は書き足す）。
- だれが置いてよいかは、呼ぶ側が持つ。browser の中のページからは書けない（守りの層が `Origin` の付いた要求を 403）。

## 状態

| `state` | 意味 |
|---|---|
| `waiting` | まだ届いていない |
| `delivered` | 届いた |
| `undeliverable` | 渡せない |
| `expired` | 期限切れ |
| `carried` | ほかの道具で運んだ |

置き場は、時刻を比べて状態を決めない。ただし、書き足しでは、状態は前へだけ進む（下の「書き足しの決まり」）。

## 書き足しの決まり

「送った」の記録は送り手の process が、「渡した」の記録は受け手の process が、別々に・後からまとめて写すことがある。だから「渡した」が「送った」より先に届くことが、ふつうにある。書き足しは、届く順に依らず、同じ記録になるようにする。

| 欄 | もうある id に打った時 |
|---|---|
| `state` | 前へだけ進む。強さは `waiting`＝`carried`（0）＜ `expired`＝`undeliverable`（1）＜ `delivered`（2）で、今より強い時だけ替える（同じ強さ・弱い時は今のまま）。初めて置く時は、来た `state` のまま |
| `deliveries` | 大きい方を保つ。書かなければ前のまま |
| `via` | `state` を替えた時か、今が空の時だけ入れる。書かなければ前のまま（消す道は無い） |
| `deliveredAt` | まだ無い時だけ入れる。もうあれば、違う時刻が来ても初めの時刻を保つ |
| `key`・`heading`・`from`・`to`・`text`・`sentAt`・`replyTo` | 初めに置いた値を保つ。違う値が来ても変えず、誤りにもしない（形は、書き足す時も見る）。初めに書かなかった `key`・`replyTo` を、後から入れることもしない |
| `toProject` | まだ空なら入れ、もう入っていれば替えない（前のバージョンの呼び手の書き込みが先に届いても、後の書き込みで埋まる） |
| `routeId`・`causeId`・`causeBy`・`relayedAt`・`ceoInputAt`（`pmInputAt`） | 欄ごとに、まだ空なら入れ、もう入っていれば替えない（`toProject` と同じ。4.2.0 から。`ceoInputAt` と `pmInputAt` は 1 つの欄で、どちらの名で来ても同じ） |
| `sender` | 「送った側」の書き込み（`state` が `waiting` か `carried` の書き込み）の送り手だけを残す。まだ空なら入れ、もう入っていれば替えない |
| `createdAt`・`updatedAt` | `createdAt` は初めて受けた時刻のまま。`updatedAt` は、書き足すたびに今にする（値が替わらなくても） |

- **送り手と castlist**: castlist に聞くのは、「送った側」の書き込み（`waiting`・`carried`）に付随する id を書いた時だけ（置く時も書き足す時も。登録の無い送り手は 400、聞けなければ 503 で、何も替えない）。ほかの `state` の書き込みは、付随する id が付いていても castlist に聞かず、送り手として残さない（castlist が止まっていても、渡した時刻の書き足しは通る）。初めて行を作った書き込みが「渡した側」なら、送り手は空のままで、後から来た「送った側」の書き込みの送り手で埋まる。送り手の行（`senders`）を足すのは、記録の送り手を入れる時だけ。
- 見る・書く・答えの記録を読むは、書く接続の 1 つの取引。

## 記録

`PutMessage` の答えと、`ListMessages` の行と、新着の知らせ（`message-record`）の data は、同じメッセージの記録（`ai.messagerecords#Message`）。

- いつもある欄: `project`・`id`・`heading`・`from`・`to`・`text`・`sentAt`・`state`・`createdAt`（置き場が初めて受けた時刻）・`updatedAt`（最後に書き足された時刻）。
- 値のある時だけ: `key`・`deliveredAt`・`via`・`deliveries`・`replyTo`・`toProject`・`routeId`・`causeId`・`causeBy`・`relayedAt`・`ceoInputAt`・`pmInputAt`・`sender`（`ai.messagerecords#Sender`。上の「送り手」）。4.2.0 より前に置いた記録には、道の欄が無い（`null` でなく、欄が無い）。答えた時刻は、5.1.0 から `ceoInputAt` と前の名 `pmInputAt` の両方に同じ値を載せる（5.0.x までを読む呼び手のため。前の名は後のバージョンで外す）。
- 本文（`text`）は、置いたままの字。`url`・`path` は無い（メッセージの記録に、開く URL は無い）。

## 探す（ListMessages）

| 引数 | 決まり |
|---|---|
| `project`・`key`・`to`・`from`・`state`・`heading` | 同じ値の物。形は置く時と同じ（違えば 400） |
| `routeId` | 同じ道の id の物（4.2.0 から）。`project` を書かなければ、project をまたいで探す。道の欄の無い記録（4.2.0 より前の物）は出ない。4.2.0 より前の server は、この引数を読み捨てて、絞らずに返すので、呼ぶ側は `/healthz` のバージョンを見てから使う |
| `q` | 前後の空白を落とし、空なら絞らない。本文か `from` か `to` に `q` を含む物（`instr`。大小を分ける。全文の索引は使わない） |
| `sort` | `-sentAt`（送った時刻の新しい順。既定）か `sentAt`（古い順）。同じ時刻は置いた順（新しい順なら、後に置いた物が先） |
| `maxResults`・`nextToken` | 上の「ページ送り」（keyset。印の頭は `messages` で、前のページの最後の行の `sentAt` と行の id。ほかの検索の印（2.x のページと file の検索の物も）・`sort` の違う印は 400） |

- 並びもページの続きも、置き場が受けた時刻でなく、呼ぶ側が書いた `sentAt` で決める。辿る間に、前のページより新しい `sentAt` の記録が置かれても、新しい順の続きには出ない。
- 読む接続を 3 秒（`READ_WAIT`）待っても取れなければ 503 `Unavailable`、DB の誤りは 500。`explain query plan` の試験（`crates/server/tests/messages.rs`）が、messages を索引なしに端から読まないこと、条件の無い一覧と `nextToken` は送った時刻の索引（`messages_sent`）の順に読むこと、`routeId` で絞る時は道の索引（`messages_route`）で読むことを見る。

## 絞り込みの候補と件数（GetMessageFacets）

lightboard のメッセージの一覧の画面が、絞り込みの列と「まだ届いていない n 件」に使う数（1.2.0 から）。`GET /api/messages/facets` の答えは、5 つの並び。どの並びも `{"value":…,"count":…}` の並びで、**置き場の全部を数える**（引数では絞らない）。件数が 0 の値は出さない。

| 欄 | 中身 |
|---|---|
| `states` | 状態ごとの数。`waiting`・`delivered`・`undeliverable`・`expired`・`carried` の順 |
| `to`・`from` | 受け手・送り手の名ごとの数。件数の多い順（同じなら名の順）に 100 まで |
| `keys` | Key ごとの数。新しく送られた順に 100 まで（Key を書かずに置いた記録は数えない） |
| `projects` | project ごとの数。件数の多い順（同じなら名の順） |

- 引数 `to`・`from`・`key` は、画面が今絞っている値。絞らない。書いた値が、その並びの 100 件に入っていなければ、その値と件数（置き場に無ければ 0）を並びの後ろに足す（画面が、その値を候補に出して、押して外せるように）。形は `ListMessages` の同じ名の引数と同じ（違えば 400）。
- 5 つの並びは、読む接続の 1 つの取引で読む（同じ時点の数）。`ListMessages` の答えとは別の時点なので、間に記録が置かれると、数と行が 1 件ずれることがある。
- 誤りは `ListMessages` と同じ。

# 新着の知らせ（SSE）

`GET /api/events`（手の道。`text/event-stream`）。聞き始めた後に、メッセージの記録を置く・書き足すたび（`PutMessage`。替わらなかった時も）に、書いた後のメッセージの記録を 1 件ずつ流す（`crates/server/src/events.rs`）。event の名は `message-record`、data は `PutMessage` の答えと同じ記録（`ListMessages` の行と同じ。`status` は入らない）。

- 断った書き込み（400・503 など）は送らない。答えの記録に直せてから送る（直せずに 500 を返す書き込みは知らせない）。
- 記録の形は API の答えと同じ camelCase（`sentAt`・`deliveredAt`・`sender.resolvedAt` など。時刻は答えと同じ字）。
- event の名は `message-record`（`message` は、`EventSource` の既定の event の型と同じ名なので使わない）。
- broadcast の channel（容量 64）。聞き手が無くても失敗にしない。遅れて取りこぼした聞き手は、捨てた分を飛ばして続ける（画面は一覧を読み直せば出る）。記録をまとめて写し直した時は、遅い聞き手が知らせを落としうる。keep-alive は axum の既定（15 秒ごとの注釈の行）。
- 守りの層は、ほかの道と同じ（`Host` を見る。時間切れは答えの頭までなので、流し続ける本文には掛からない）。

# 画面

message-records は画面を持たない（2.0.0 で外した）。メッセージの一覧は、lightboard（castlist・artifact-shelf・message-records などの記録を見る画面のサーバー）が、この API を通して出す（`http://127.0.0.1:8803/messages`）。

- 前の画面の道（`/`・`/{project}/`・`/{project}/{key}/`・`/messages`。引数が付いていても）は 404 で、画面（HTML）を返さない。画面のサーバーへ送る redirect も無い（古い URL は閉じる）。

# 起こし方

起こす binary は `message-records-server`（`crates/server/src/main.rs`）。image（`Containerfile`）に `/message-records-server` の名で入る（[release を出す](../release.html)）。

- 引数は付けない。引数を付けると、使い方を出して 2 で終わる。使い方の 1 行は、環境の言語（`LC_ALL` → `LC_MESSAGES` → `LANG` の初めの空でない値。`C`・`POSIX` は英語）で出し、無ければ英語（2.1.0 から）。
- 環境変数: `MESSAGE_RECORDS_DB`（既定 `/data/message-records.db`）・`MESSAGE_RECORDS_LISTEN`（既定 `0.0.0.0:8080`）・`MESSAGE_RECORDS_CASTLIST_URL`（上の「送り手」）。
- 起きずに 1 で終わる物: castlist の設定の形が違う時（stderr に訳を書き、DB も記録の置き場も作らない）と、DB を開けない時（後のバージョンの DB を含む。下の「データ」。記録の置き場に訳を残す）。
- 記録の置き場は DB の隣の `logs/`（大きさで回す記録の file・終わり方の印・生きている印。[動かす](../run.html) の「落ちた後に調べる」）。起きて初めに前の回の終わり方の行（`previous: …`）、待ち受けたら起きた行（`message-records <バージョン> listen=… db=…`。castlist を設定すれば後ろに ` castlist=…`）。
- 問い合わせごとの 1 行（method・uri・status・latency）は記録の file にだけ書き、stdout には出さない（下の「守りの層」）。
- SIGTERM と SIGINT で新しい問い合わせを断り、新着の知らせの流れを閉じ、走っている物を終えてから閉じる（印は `signal` と `stopped`）。知らせの流れは聞き手が切るまで続くので、閉じないと止まらない。走っている物を待つのは 3 秒（`SHUTDOWN_WAIT`。問い合わせの時間切れ 5 秒と、container を止める命令が SIGKILL を送るまでの待ちより短い）まで。過ぎたら記録に `stop wait exceeded wait=3s` を書き、DB を閉じて 0 で終わる（印は `stopped`。固まって切られた時と見分けられる）。ただし backup の写しを作っている間に合図が来ると、DB を閉じるのは写しを作り終えるまで待つ（その分は上限に入らない）。
- 記録の書き手は `crates/server/src/runlog.rs`。
- 試験: 本物の binary を空いた port で起こす物は `crates/server/tests/server.rs`（守りの層・backup・止め方・起きた行）と `crates/server/tests/runlog.rs`（前の回の終わり方・問い合わせの行・logs・上限で回る）。道具は `crates/server/tests/common/server.rs`。backup と logs の中身は `crates/server/tests/backup.rs`（Router を直に呼ぶ）。

# 守りの層

生成した道と手の道の前に、外から順に掛ける（`crates/server/src/guard.rs`。castlist と同じ作り）。断る答えは restJson1 の形。

| 順 | 守り | 振る舞い |
|---|---|---|
| 1 | 頭の印 | どの答えにも `X-Content-Type-Options: nosniff` と `Referrer-Policy: no-referrer`。CSP は付けない（HTML を返す道が無い。2.x では、ページの本文と file の中身の道が付けていた） |
| 2 | 問い合わせの記録 | 1 つにつき 1 行（method・uri・status・latency。tower-http の TraceLayer）。記録の file にだけ書き、stdout には出さない。断った物も残る |
| 3 | Host と Origin | `Host`（port を外して）が 127.0.0.1・localhost でない要求と、`GET`・`HEAD` のほかで `Origin` の付いた要求は、403 `Forbidden`。例外は無い（`Origin` が置き場自身の `http://<Host>` でも、`Origin: null` でも 403） |
| 3 | HEAD | `GET` にして通し、本文を捨てる（生成した骨の道は GET だけなので、ここで揃える）。手の道が重い仕事をしないよう、HEAD だったことを要求の印で渡す（`/api/backup` は作らずに header だけを返す。5.1.3 から） |
| 4 | 時間切れ | 答えの頭まで 5 秒（`REQUEST_TIMEOUT`）を過ぎれば 503 `Unavailable`（待っている物は捨てる）。本文を送る間は数えないので、大きな backup の file や新着の知らせの流れを途中で切らない。試験は `Config` で短くする。接続を待つ長さ（書く `WRITE_WAIT` 2 秒・読む `READ_WAIT` 3 秒）は、これより短くする（混んでいる時に「混んでいる」の 503 が先に答える。`crates/server/tests/guard.rs` で止めている） |
| 5 | 本文の上限 | 16 MiB（`MAX_BODY`。2.x のページと file の上限のまま。メッセージの記録の本文は、ずっと小さい）。`Content-Length` で超えると言う要求は読まずに、大きさを言わずに流す要求は 16 MiB まで読んで、413 `PayloadTooLarge`（何も置かない）。ちょうど 16 MiB は守りの層を通る（その先で、生成した層が本文の形を見る）。生成した層は本文をみな読んでから引数にするので、ここで読んでおく（smithy-rs の生成した層にも本文の上限の設定があるが、既定は上限無しで、超えた時の答えが 413 にならない）。本文を読む間も、外の層の 5 秒の時間切れに数える（送り手は同じ host の中の roster・CLI・lightboard なので、5 秒よりずっと短く届く。遅い送り手に書く接続を握らせない利点もある） |

# データ

- DB は SQLite で、表は `crates/server/migrations/` の SQL で作る（[DB の作り](../db.html)）。3.0.0 の移行 `0003_drop_artifacts.sql` が、2.x のページと file の表を落とす（当てた後は 2.x の image で開けない）。
- 接続は castlist と同じ: 書く接続は 1 本（`WRITE_WAIT` 2 秒まで待つ）、読む接続は読むだけの 4 本（`READ_WAIT` 3 秒）。どの接続も WAL・`foreign_keys`・`recursive_triggers`・`busy_timeout` 5 秒・一時の物は memory。開く時に移行を当て、`foreign_key_check` に崩れがあれば開かない。
- 0.8.x の DB は、v1.0.0 の image の `migrate` で新しい volume へ移した（AI-36 の切り替え。手順と照らしは [release を出す](../release.html) の「切り替え（済み）」）。
- `_sqlx_migrations` に、`crates/server/migrations/` に無いバージョンか、中身の写しの違うバージョンがある DB は、開かない（sqlx の移行が、当てる前に突き合わせて断る）。移行は 1 つも当てないが、記録の置き場（`logs/`）と WAL の file（`-wal`・`-shm`）は書く。無いバージョンがこの server の最も新しいバージョンより後なら、後のバージョン（移行を足したバージョン）が書いた DB として、「この server より新しいバージョンの DB。…書いたバージョンの image で起こす」の訳で断る。ほかは「DB の移行に落ちた: …」。binary は 1 で終わる。試験は `crates/server/tests/migrations.rs`（出した migrations の中身が 1 byte も替わっていないことも見る）。

# 定義の取り方

- message-records の定義は `model/model/message-records.smithy`（名前空間 `ai.messagerecords`）。共通の形 `ai.common` は castlist の `model/model/common.smithy` を使う。
- `ci/gen.sh` が、castlist の release の tag（今は `v5.1.1`）の `common.smithy`・`castlist.smithy`・`sessions.smithy` を `model/castlist/` に取り、`ci/gen.sh` に固めた SHA-256 と合うかを見てから置く。tag と 3 つの digest は `ci/gen.sh` の 1 か所に書く。取った定義は commit するので、`ci/gen.sh --check` は castlist に取りに行かず、入れてある物が digest と合うかを見る。
- 1 つの Smithy の build から、3 つの crate を作る: message-records の server の骨（`crates/message-records-sdk/`。smithy-rs の codegen-server 0.1.40・`http-1x`・`publicConstrainedTypes: false`）と、castlist を呼ぶ crate（`crates/castlist-client/`。codegen-client 0.1.40 の `rust-client-codegen`。http 1 の形）と、message-records を呼ぶ crate（`crates/message-records-client/`。同じ `rust-client-codegen` を、`model/smithy-build.json` の `rust-client-codegen::message-records-client`（`<plugin>::<名>`）の名でもう 1 度使う）。castlist を呼ぶ crate は送り手を castlist に聞く処理（上の「送り手」）で、message-records を呼ぶ crate は人が打つ CLI（[CLI](../cli.html)）で使う。
- 呼ぶ側の 2 つの crate の既定の features から、https の client（rustls・aws-lc）を外す（`ci/gen.sh` が `Cargo.toml` の 1 行を替える）。message-records が castlist を呼ぶのも、CLI が message-records を呼ぶのも同じ host の中の `http://` だけなので、TLS の crate を build しない。HTTP の client は、使う側が設定で渡す（TLS の無い HTTP/1.1。上の「送り手」）。castlist を 1 度呼べること・1 秒の時間切れ・送り直さないことは、`crates/server/tests/senders.rs` が偽の castlist で止める。
- 例（`@httpRequestTests`・`@httpResponseTests`）の id は、castlist の定義と 1 つの model に入るので重なれない。message-records の物は頭に `MessageRecords` を付ける。
