-- 答えた時刻の列の名を、利用者の役職名の替え（Product Manager → CEO。t-pdu8）に合わせる（5.1.0）。
-- 値は動かさない（SQLite の rename column は表を書き直さず、列の名だけを替える）。索引 messages_route はこの列を含まない。
-- API は 5.1.0 から ceoInputAt と前の名 pmInputAt の両方を受け、両方の名で返す。列の意味は docs/src/db.md。
alter table messages rename column pm_input_at to ceo_input_at;
