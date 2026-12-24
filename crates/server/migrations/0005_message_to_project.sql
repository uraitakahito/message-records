-- メッセージの宛先の project（4.1.0）。ほかの project の受け手へ送った物（roster other-tpm）だけに、送った側が書く。
-- 空を許す列を足すだけ（前の行は空のまま。SQLite の add column は表を書き直さない）。列の意味は docs/src/db.md。
alter table messages add column to_project text;
