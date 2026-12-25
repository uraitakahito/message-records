# 動かす

Apple Container（`container` CLI）で、release の image を動かす。`127.0.0.1` だけで待ち受け、LAN にもインターネットにも開かない。

| 物 | 値 |
|---|---|
| image | `ghcr.io/uraitakahito/message-records:v<version>`（[release](https://github.com/uraitakahito/message-records/releases) に digest がある。arm64） |
| container | `message-records.box`（5.0.0 から。4.x までは `pagetray.box`。`127.0.0.1:8806` → 中の 8080。メモリは Apple Container の下限の 200 MiB、CPU は 1） |
| URL | `http://127.0.0.1:8806`（API）。2.x の `8801`・`8800` は、3.0.0 からページと file の置き場の artifact-shelf が使う |
| DB | 名前つきの volume `message-records-data-v1`（中の `/data/message-records.db`。5.0.0 から。4.x までは volume `pagetray-data-v2` の `/data/pages.db`: 下の「5.0.0 に上げる」）。Mac の folder は mount しない |
| 記録 | 同じ volume の `/data/logs/`（0.7.0 から。合わせて 4 MiB と 64 KiB まで）。下の「落ちた後に調べる」 |
| 設定 | 環境変数 `MESSAGE_RECORDS_DB`（既定 `/data/message-records.db`）・`MESSAGE_RECORDS_LISTEN`（既定 `0.0.0.0:8080`）。image の既定のままでよい。`MESSAGE_RECORDS_CASTLIST_URL`（0.6.0 から。既定は無し）は下の「送り手を castlist に聞く」 |

誤りの文（`message`）は、頼みの `Accept-Language` の言語（日本語か英語）で返る（2.1.0 から）。言語を付けない頼み（素の `curl` など）には英語で返るので、日本語で読むには `-H 'Accept-Language: ja'` を付ける。CLI（`message-records`）の字は、`MESSAGE_RECORDS_LANG=ja` か `--lang ja` で日本語になる（[CLI](cli.md) の「言語」）。記録（log）の行は英語（起こす時の誤りの字は、日本語のまま）。

message-records が持つのは、AI 同士のメッセージの記録の写しだけ（3.0.0 から）。メッセージを送る・配るのは roster（NATS）で、message-records を止めても、送る・配るは続く（止めている間の記録の写しが残らないだけ）。記録の画面は、画面のサーバー lightboard（`http://127.0.0.1:8803`）が出す。ページと file は [artifact-shelf](https://github.com/uraitakahito/artifact-shelf) が持つ。

5.0.0 で、名を pagetray から message-records に替えた（image・container・volume・DB の file・環境変数・CLI の名）。API の形と DB の中身は替わっていない。前の名で動かしている時は、下の「5.0.0 に上げる」。

`roster` を使う Mac では、container と volume に触る命令を `roster infra run pagetray -- <命令>` で打つ（この repo の `.claude/roles/config.jsonc` と、roster の設定が、環境 `pagetray` を「TPM に相談」の手続きで宣言している。環境の名は、前の名の物を片付けるまで前の名のまま）。下の命令は、その頭を省いて書いてある。使う版は、roster の `.message-records-version`（roster の cli と合わせてある版）。

## 送り手を castlist に聞く

castlist の居場所は、環境変数 `MESSAGE_RECORDS_CASTLIST_URL` で書く（`http://<host>:<port>` の形だけ。後ろの `/` は無くてよい）。message-records は、container の中から castlist に聞く。

| 環境変数 | 使う所 | 本番の値 |
|---|---|---|
| `MESSAGE_RECORDS_CASTLIST_URL` | message-records が、container の中から castlist に送り手を聞く先。container の中の `127.0.0.1` は container 自身なので、host の port には届かない | `http://castlist.box:8080`。castlist の container `castlist.box` の port 8080 に、名でつなぐ（既定の network では、Apple Container の DNS が domain `box` の名を答える） |

`MESSAGE_RECORDS_CASTLIST_URL` を書くと、付随する id を付けて置かれたメッセージの記録（「送った側」の書き込み）の送り手を、受けたその時に castlist に聞いて残す（[API](api-reference/index.html) のページの「送り手」）。本番では、下の「起こす」の `container run` に `-e MESSAGE_RECORDS_CASTLIST_URL=http://castlist.box:8080` を足す。

- 書かなければ、castlist に聞かず、付随する id だけを残す（記録の `sender` は `issuer`・`ref` だけ）。
- 書いた時は、castlist が止まっている・1 秒で答えない間、付随する id を付けた置く要求は `503` で断られる（何も置かない）。付けない要求は前のまま置ける。
- 形が `http://<host>:<port>` でなければ、サーバーは起きない。起きた時の log の頭の行の後ろに ` castlist=<聞く先>` が付く。
- 前の名の `-e PAGETRAY_CASTLIST_URL=…`（と `PAGETRAY_DB`・`PAGETRAY_LISTEN`）が付いていると、サーバーは起きずに、名を挙げて止まる（5.0.0 から。前の名で DB を指していた起こし方が、黙って空の DB で起きないように）。
- castlist へは、つなぐ先に関わらず `Host: 127.0.0.1` で送る（castlist は `Host` が `127.0.0.1`・`localhost` でない要求を断るので、`castlist.box` の名でつないでも、`Host` は変えない）。

## 起こす

```sh
container image pull ghcr.io/uraitakahito/message-records:v<version>
container image inspect ghcr.io/uraitakahito/message-records:v<version> | grep -o '"digest" *: *"sha256:[0-9a-f]*"'   # release の digest がこの中にあるか
container volume create message-records-data-v1                        # 初めての時だけ
container run -d --name message-records.box \
  -p 127.0.0.1:8806:8080 \
  -v message-records-data-v1:/data \
  -m 200M -c 1 \
  ghcr.io/uraitakahito/message-records:v<version>
```

- container の名は `message-records.box`（5.0.0 から。1.2.0〜4.x は `pagetray.box`）。同じ network の container（画面を出す lightboard）が、名 `message-records.box` で message-records に届く（Apple Container の DNS は、domain `box` の付いた名だけを答える）。host からの URL は `http://127.0.0.1:8806`。
- digest の見方: `container image list` に出る digest は、Apple Container が付ける別の値。release の digest は、`container image inspect` の `variants` の中の `digest` に出る。

> [!WARNING]
> `-p` には必ず `127.0.0.1:` を書く。`-p 8806:8080` と書くと LAN に開く。

- 8806 が使われていたら別の port にする。roster が記録を写す先の URL は、roster の設定で合わせる（roster の docs）。
- 起きる時に、まだ当てていない移行の SQL（`crates/server/migrations/`）を DB に当てる。

## 確かめる

1. `container list` で `message-records.box` が `running`。
2. `lsof -nP -iTCP:8806 -sTCP:LISTEN` が `127.0.0.1:8806` だけを出す（`*:` で始まる行があれば LAN に開いている）。
3. `curl -s http://127.0.0.1:8806/healthz` が `{"status":"ok","version":"<version>",…}` を返す（`version` が起こした版。3.1.0 からは `legacySenderQueries` も付く）。
4. `container logs message-records.box` の頭の 2 行が、前回の終わり方（`previous: …`。下の「落ちた後に調べる」）と、`message-records <version> listen=0.0.0.0:8080 db=/data/message-records.db` で終わる行（0.7.0 から、どの行も頭に時刻と `INFO` などの重さが付く。castlist に聞く時は、後ろに ` castlist=http://castlist.box:8080`）。
5. `container stats --no-stream message-records.box` のメモリが数 MiB〜20 MiB ほど（初めて起こした直後と、たくさん置いた直後は、OS が file を覚えている分で 50 MiB を超えることがある。起こし直すと戻る）。
6. `curl -s 'http://127.0.0.1:8806/api/messages?maxResults=1'` が、一番新しいメッセージの記録を返す（roster が写していれば）。
7. ほかの container から名 `message-records.box` が引ける（Apple Container の時。名で呼ぶ lightboard などのため）。起こし直した後は、host の port が戻っても、DNS が新しい IP を答えるまで 1 分を超えることがある（2026-12-25 に artifact-shelf を 2.2.0 に上げた時は約 76 秒。その間、lightboard から artifact-shelf の名が引けず、lightboard の `/api/pages` が 503 だった）。下の 2 行目が、`container list` に出る `message-records.box` の IP を返せば引けた。何も返らない・前の IP が返る間は、10 秒ほど置いて打ち直す。3 分を過ぎても返らなければ、`container system dns list` に `box` が在るかを見る。在るのに返らなければ、名で呼ぶ側がつながるかを見て、つながらなければ落ちとして扱う（roster を使う host では `roster ask tpm` で知らせる）。

   ```sh
   container network inspect default | grep ipv4Gateway   # DNS の番地（status.ipv4Gateway）
   dig +short @<dns-address> message-records.box
   ```

## DB の写しを取る

**版を上げる前と、volume に触る前**に取る。動かしたまま取れる。

```sh
mkdir -p -m 700 ~/message-records-backups
B=~/message-records-backups/message-records-$(date +%Y%m%d-%H%M).db
(umask 077 && curl -fsS -o "$B" http://127.0.0.1:8806/api/backup)
sqlite3 "$B" 'select count(*) from messages'    # 開けて、件数が合うか
```

- 置き場は `~/message-records-backups/`（無ければ本人だけが入れる 700 で作る）。file は `umask 077` で、作る時から本人だけが読める 600 にする（中身はメッセージの記録の本文）。CLI の `message-records backup -o <file>` も、4.0.1 より後の版は file を作る時から 600 にする（4.0.1 までは umask のままの mode なので、`(umask 077 && message-records backup -o "$B")` と打つ）。CLI は folder を作らないので、先に上の `mkdir` を打つ。
- 名に日時を入れるのは、写しを取り直した時に前の物を上書きしないため。

写しには、メッセージの記録の本文がみな入っている。この repo にも CI にも置かない。

写しの中の表と列は [DB の作り](db.md) にある。

## 写しから戻す

volume を失った・DB が壊れた時。戻す間、メッセージの記録の写しは残らない（送る・配るは roster が続ける）。

```sh
container stop message-records.box
container run --rm \
  -v message-records-data-v1:/data -v "$HOME/message-records-backups:/in:ro" \
  docker.io/library/rust:1.100.0-alpine \
  sh -c 'rm -f /data/message-records.db-wal /data/message-records.db-shm && cp /in/message-records-<timestamp>.db /data/message-records.db'
container start message-records.box
```

- 動かす image は空で `cp` も無いので、file を volume に入れる時だけ、shell のある image を借りる（上は `Containerfile` の build の段と同じ物。何でもよい）。
- 起こしたら「確かめる」をする。
- 写しが前の名（pagetray）の版の物でもよい（file の名が `pages.db` でも、中身は同じ）。起きる時に、まだ当てていない移行を当てる（2.x の物なら、移行 0003 がページと file の表を落とす）。
- 写しが無ければ、空の volume で起こす（前の記録は戻らない。roster が写すのは、起こした後のメッセージから）。

## 落ちた後に調べる

0.7.0 から、message-records は自分の終わり方と、時刻つきの記録を volume の `/data/logs/` に残す。`container logs` は container を起こし直すと頭から書き直されるが、こちらは起こし直しても、版を上げても残る。

| file | 中身 | 上限 |
|---|---|---|
| `server.log`・`server.log.1`〜`server.log.3` | 時刻（UTC）つきの行。`container logs` に出る行と、問い合わせごとの 1 行（method・path・status・かかった時間） | 1 つ 1 MiB、合わせて 4 MiB。超える前に回し、一番古い物を消す |
| `runs.log` | 終わり方の印。起きた・止める合図を受けた・閉じ終えた・panic・誤りで終わった、を 1 行ずつ | 64 KiB。超える前に、古い半分を落とす |
| `alive` | 生きている印の時刻。30 秒ごとに上書きする | 数十 byte |

読むのは `curl -s http://127.0.0.1:8806/api/logs`（止めなくてよい。印と記録を、古い順の字で返す）。message-records が起きない時は、止めたまま volume を別の container に付けて読む（volume は、動いている container と同時には付けられない）:

```sh
container run --rm -v message-records-data-v1:/data docker.io/library/rust:1.100.0-alpine \
  sh -c 'cat /data/logs/runs.log; tail -n 200 /data/logs/server.log'
```

起きるたびに、前回の終わり方を 1 行で出す（`container logs message-records.box` の頭と、`server.log`）。

| 行 | 前回に起きたこと | 次に見る所 |
|---|---|---|
| `previous: none (first start)` | 印が無い。初めて起きた | — |
| `previous: stopped cleanly (…)` | 止める合図（`container stop` など）を受けて、閉じ終えた | 誰が止めたかは、message-records からは見えない。host の側の記録を見る |
| `previous: got a stop signal but did not finish (…)` | 止める合図は受けたが、閉じ終える前に切られた | 同じ |
| `previous: panicked (…)` | message-records の中の誤り。行に、場所（file と行の番号）と文が入る | その場所と、`server.log` のその時刻の前の行 |
| `previous: failed (…)` | 起きられずに終わった（DB を開けない・移行に落ちた・待ち受けられない）。行に訳が入る | 行の訳 |
| `previous: no stop mark (…; last alive …)` | 合図も来ず、何も書けずに終わった（SIGKILL・メモリ不足・VM ごと切られた）。`last alive` は最後に生きていた時刻で、落ちたのはその後の 30 秒の内 | `server.log` のその時刻の前の行と、host の側の記録 |

- 4 MiB に入るのは、問い合わせの行でおよそ 2 万行。
- 記録を書けない時（volume が満ちた、など）も message-records は動く。行は捨て、`container logs` には、書けなくなった時と戻った時に 1 行ずつ出る。
- 「DB の写しを取る」の写しに、記録は入らない。

## 止める・Mac を起こし直した後

- 止めている間、メッセージの記録の写しは残らない（roster が置けずに断られる。メッセージを送る・配るのは NATS で続く）。止めるのは `container stop message-records.box`。DB は volume に残る。
- Mac を起こし直すと止まったままになる。`container system start` の後に `container start message-records.box` を打ち、「確かめる」をする。
- volume（`message-records-data-v1`）は消さない。4.x までの `pagetray-data-v2`（と 2.x の `pagetray-data-v1`）も、消すのは TPM メンバーに相談してから。

## 版を上げる

1. [CHANGELOG.md](https://github.com/uraitakahito/message-records/blob/main/CHANGELOG.md) で、API の形が替わるか・移行の SQL が足されるか・先に上げておく呼び手があるかを見る（前の名 pagetray の 4.x から 5.0.0 へは、下の「5.0.0 に上げる」の手順。移行が足された版は、当てた後に前の版へ戻せない。1.0.0 から後の server は、自分より新しい版が移行を足した DB では起きない）。
2. 新しい版の image を pull し、digest を release の値と見比べる。
3. 「DB の写しを取る」をする。移行の足された版なら、続けて下の「移行のある版を、写しで試す」をし、数が合うのを見てから 4 へ進む。
4. `container stop message-records.box`・`container delete message-records.box` の後、新しい版で「起こす」の `container run` を打ち、「確かめる」をする（volume はそのまま付く）。
5. 駄目なら、`container delete message-records.box` の後、前の版で `container run` を打つ（移行が足されていなければ、同じ volume で起きる。足されていたら、3 の写しから戻す）。
6. 古い image は `container image delete` で消す。

## 移行のある版を、写しで試す

移行の SQL を足した版（5.1.0 の `0007_ceo_input_at.sql` など）は、当てた後に前の版へ戻せない。上げる前に、「DB の写しを取る」で取った写し `$B` を、別の名の volume と container で新しい版に開かせ、移行の前と後の値を突き合わせる。動いている `message-records.box` と `message-records-data-v1` には触らない（試しの名は、roster の guard が守る名 `message-records.box`・`message-records-data*` に当たらない物にする）。

```sh
V=v<version>
sqlite3 "$B" "select count(*) || '|' || coalesce(group_concat(id || ':' || pm_input_at, ',' ), '') from (select id, pm_input_at from messages where pm_input_at is not null order by id)" > "$B.before"
container volume create message-records-try
container run --rm -v message-records-try:/data -v "$HOME/message-records-backups:/in:ro" \
  docker.io/library/rust:1.100.0-alpine \
  sh -c "cp /in/$(basename "$B") /data/message-records.db"
container run -d --name message-records-try.box -p 127.0.0.1:8816:8080 -v message-records-try:/data -m 200M -c 1 \
  ghcr.io/uraitakahito/message-records:$V
curl -s http://127.0.0.1:8816/healthz                    # version is the new one
(umask 077 && curl -fsS -o "$B.try" http://127.0.0.1:8816/api/backup)
sqlite3 "$B.try" "select count(*) || '|' || coalesce(group_concat(id || ':' || ceo_input_at, ',' ), '') from (select id, ceo_input_at from messages where ceo_input_at is not null order by id)" > "$B.after"
diff "$B.before" "$B.after" && echo same
sqlite3 "$B" 'select count(*) from messages'; sqlite3 "$B.try" 'select count(*) from messages'   # the row counts match too
```

- 上の 2 つの `sqlite3` の SQL は 5.1.0 の物（列 `pm_input_at` が `ceo_input_at` に名を替える）。ほかの移行では、その移行の替える物を突き合わせる。
- `diff` が何も出さず（`same` と出る）、行の数も同じなら、試しを片付けてから「版を上げる」の 4 へ進む。違えば上げない（試しの物を残して、訳を調べる）。
- 片付け（名を書いて消す）: `container stop message-records-try.box`・`container delete message-records-try.box`・`container volume delete message-records-try`・`rm "$B.try" "$B.before" "$B.after"`（`$B` は戻すための控えなので残す）。
- 8816 が使われていたら、別の port にする（`127.0.0.1:` は必ず書く）。

## 5.0.0 に上げる（pagetray から改名した版）

5.0.0 は、名を pagetray から message-records に替えた版（AI-110）。API の形と DB の中身は 4.2.x と同じで、移行の SQL は足していない。替わるのは次の物。host の口 `127.0.0.1:8806` は替わらないので、roster が記録を書く先は替えなくてよい。

| 物 | 4.x（pagetray） | 5.0.0（message-records） |
|---|---|---|
| image | `ghcr.io/uraitakahito/pagetray` | `ghcr.io/uraitakahito/message-records` |
| container | `pagetray.box` | `message-records.box` |
| volume と DB の file | `pagetray-data-v2` の `/data/pages.db` | `message-records-data-v1` の `/data/message-records.db` |
| 環境変数 | `PAGETRAY_DB`・`PAGETRAY_LISTEN`・`PAGETRAY_CASTLIST_URL`（CLI は `PAGETRAY_URL`・`PAGETRAY_LANG`） | `MESSAGE_RECORDS_*`（CLI の `PAGETRAY_NO_DELETE` は無くした） |

前の container と volume には触らず、写して上げる（戻す道を残す）。止まるのは 3 から 5 の間（その間のメッセージの記録の写しは残らない。メッセージそのものは届く）。

1. 新しい image を pull し、digest を release の値と見比べる（「起こす」の 1・2 行目）。
2. 戻すための控えに、動いている間に写しを取り、件数を控える（「DB の写しを取る」）。
3. 前の container を止める（消さない）: `container stop pagetray.box`
4. 前の volume を読むだけ（`:ro`）で付け、新しい volume に、DB と、在れば `-wal`・`-shm` も、同じ名替えで写す（`-wal` を置き去りにすると、その中の書き込みが新しい名の DB から外れる）:

   ```sh
   container volume create message-records-data-v1
   container run --rm -v pagetray-data-v2:/old:ro -v message-records-data-v1:/new \
     docker.io/library/rust:1.100.0-alpine \
     sh -c 'for s in "" -wal -shm; do [ ! -e "/old/pages.db$s" ] || cp "/old/pages.db$s" "/new/message-records.db$s"; done; ls -l /new'
   ```

5. 「起こす」の `container run` で起こす（castlist に聞くなら `-e MESSAGE_RECORDS_CASTLIST_URL=http://castlist.box:8080`。前の container の `-e`（`PAGETRAY_*`）は写さない。付いていると起きない）。「確かめる」をし、写しをもう 1 つ取って、件数が 2 の控え以上かを見る（2 は動いている間に取るので、2 と 3 の間に置かれた記録の分だけ多くなりうる）。
6. 同じ network でこの container を名で引く物を、新しい名に向ける（lightboard は `LIGHTBOARD_MESSAGE_RECORDS_URL=http://message-records.box:8080`。lightboard の docs の「動かす」）。
7. 駄目なら、`container stop message-records.box` で止める。5 の後に新しい DB に入った記録も前の volume に戻すなら、ここで、前の volume に残った `-wal`・`-shm` を先に消してから、逆向きに写す（残すと、写した DB と合わない WAL を SQLite が当てて、DB を壊しうる。戻さなければ、前の volume は 3 で止めた時のまま）:

   ```sh
   container run --rm -v message-records-data-v1:/new:ro -v pagetray-data-v2:/old \
     docker.io/library/rust:1.100.0-alpine \
     sh -c 'rm -f /old/pages.db-wal /old/pages.db-shm && for s in "" -wal -shm; do [ ! -e "/new/message-records.db$s" ] || cp "/new/message-records.db$s" "/old/pages.db$s"; done; ls -l /old'
   ```

   その後、`container start pagetray.box` で前の版を起こし、6 で向けた物も前の名に戻す。5.0.0 は移行を足していないので、4.2.x の image で開ける。
8. 落ち着いたら、`container delete pagetray.box`。前の volume `pagetray-data-v2` と前の image は、消す前に TPM メンバーに相談する。
