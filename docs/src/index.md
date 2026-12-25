# message-records

AI 同士のメッセージの記録の置き場のサーバー。roster が NATS で配ったメッセージの「誰が誰に何を送り、いつ届いたか」の写しを DB（SQLite）に持ち、API で絞って探せるようにする。記録は lightboard（castlist・artifact-shelf・message-records などの記録をブラウザで見る画面のサーバー）の `/messages` が見せる。message-records はメッセージを配らない（配るのは roster と NATS。message-records は写しを持つだけで、止まっていても、メッセージを送る・配るのは続く）。
message-records を動かしているマシンの中（`127.0.0.1:8806`）だけで使う。5.0.0 で、名を pagetray から message-records に替えた（[動かす](run.md) の「5.0.0 に上げる」）。

ページ（HTML）と file（画像・PDF・字の file）の置き場は、3.0.0 で [artifact-shelf](https://github.com/uraitakahito/artifact-shelf)（別の repo・別の container。`127.0.0.1:8801` と `127.0.0.1:8800`）に移した。2.x のページと file の操作と道は、もう無い。

<figure data-archify="overview"></figure>

図: メッセージを送る・配るのは、roster と NATS（JetStream）。送り手の側の roster が NATS に送り、NATS が受け手の側の roster に配る。message-records は NATS につながらない。roster が `PutMessage`（`PUT /api/projects/…/messages/…`）で置く写し（送り手の側が「送った」を、受け手の側が「渡した」を置く）を受けて、SQLite（volume `message-records-data-v1`）に持つ。lightboard は `/api/messages…` で記録を読み、`/messages` の画面に出す。

## ドキュメントの構成

| 章 | 中身 |
|---|---|
| [動かす](run.md) | 起こす・確かめる・DB の写しを取る・写しから戻す・止める・版を上げる（5.0.0 に上げる） |
| [CLI](cli.md) | 置き場を端末から操作する命令の入れ方と一覧 |
| [API](api-reference/index.html) | 呼ぶ側が頼ってよい形。手で書いた決まり（操作・誤り・書き足し・新着の知らせ・守りの層）と、定義から作った OpenAPI |
| [release を出す](release.md) | image を出す手順と、image に入ってよい物 |
| [開発](development.md) | source の作り・試験・ドキュメントの直し方 |
| [DB の作り](db.md) | 表・列・一意と索引と、表どうしの結び |
| [用語集](glossary.md) | 文書と code で使う語と、使わない言い方 |
