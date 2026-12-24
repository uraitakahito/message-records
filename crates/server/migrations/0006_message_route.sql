-- メッセージの道（4.2.0）。頼みと、そこから出た次の頼み・返事を 1 本の道に集めるための列。roster の送る命令が書く。
-- route_id: 道の id（道を開いた頼みの id）。cause_id: 元の頼みの id。cause_by: 付け方（opened・reply・named・picked・outside）。
-- relayed_at: ask-pm の行だけ。TPM が Product Manager に伝えた時刻。pm_input_at: answer の行だけ。answer の前の、TPM の居場所への
-- 最後の人の入力の時刻。どれも空を許す列を足すだけ（前の行は空のまま。SQLite の add column は表を書き直さない）。列の意味は docs/src/db.md。
alter table messages add column route_id text;
alter table messages add column cause_id text;
alter table messages add column cause_by text;
alter table messages add column relayed_at text;
alter table messages add column pm_input_at text;
-- 道の id で集める読み口（ListMessages の routeId）が、messages を端から読まないための索引。
create index messages_route on messages (route_id, sent_at, id);
