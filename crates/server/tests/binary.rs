//! 起こす binary（`message-records-server`）。`MESSAGE_RECORDS_DB`・`MESSAGE_RECORDS_LISTEN` で起き、castlist の聞く先（`MESSAGE_RECORDS_CASTLIST_URL`）の
//! 形が違えば、DB を開く前に断って止まる。前の名（pagetray）の環境変数が付いていても、起きずに止まる（5.0.0 から）。記録・止め方・起きた行・backup は
//! tests/server.rs と tests/runlog.rs（本物の binary を起こす道具は tests/common/server.rs）。

mod common;

use std::process::Command;

use common::server::Server;

const BIN: &str = env!("CARGO_BIN_EXE_message-records-server");

#[test]
fn it_serves_the_api_from_the_env_settings_and_no_screen() {
    let db = common::temp_db("bin");
    let server = Server::start_with(&db, &[]);
    let health = server.get("/healthz");
    let screen = server.get("/");
    drop(server);
    common::remove_db(&db);
    assert_eq!(health.status, 200, "{}", health.head);
    assert!(
        health.text().contains(r#""status":"ok""#),
        "{}",
        health.text()
    );
    // 画面は無い（2.0.0 で外した。画面は lightboard が持つ）。
    assert_eq!(screen.status, 404, "{}", screen.head);
    assert!(!screen.text().contains("<title>"), "{}", screen.text());
}

/// 前の名（pagetray）の環境変数が付いていれば、DB を開く前に、名を挙げて止まる（5.0.0 で名を替えた）。
/// 黙って既定の DB の path で起きると、前の名で DB を指していた起こし方が、空の DB で動いてしまうため。
#[test]
fn an_env_with_the_old_name_stops_it_before_the_db_is_opened() {
    let db = common::temp_db("bin-old-name");
    let old = db.with_extension("old.db");
    let out = Command::new(BIN)
        .env("MESSAGE_RECORDS_DB", &db)
        .env("MESSAGE_RECORDS_LISTEN", "127.0.0.1:0")
        .env_remove("MESSAGE_RECORDS_CASTLIST_URL")
        .env("PAGETRAY_DB", &old)
        .output()
        .expect("起こせない");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert!(stderr.contains("PAGETRAY_DB"), "{stderr}");
    assert!(stderr.contains("MESSAGE_RECORDS_"), "{stderr}");
    assert!(!db.exists(), "DB を作った");
    assert!(!old.exists(), "前の名の DB を作った");
    common::remove_db(&db);
}

#[test]
fn a_bad_castlist_url_stops_it_before_the_db_is_opened() {
    for (name, value) in [
        ("MESSAGE_RECORDS_CASTLIST_URL", "https://127.0.0.1:8802"),
        ("MESSAGE_RECORDS_CASTLIST_URL", "http://127.0.0.1:8802/api"),
    ] {
        let db = common::temp_db("bin-bad");
        let out = Command::new(BIN)
            .env("MESSAGE_RECORDS_DB", &db)
            // 待ち受ける前に止まるので、port は server に選ばせる（取られる口は無い）。
            .env("MESSAGE_RECORDS_LISTEN", "127.0.0.1:0")
            .env_remove("MESSAGE_RECORDS_CASTLIST_URL")
            .env(name, value)
            .output()
            .expect("起こせない");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{name}={value}: {stderr}");
        assert!(stderr.contains(name), "{name}={value}: {stderr}");
        assert!(!db.exists(), "{name}={value}: DB を作った");
        common::remove_db(&db);
    }
}
