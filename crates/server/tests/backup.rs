//! 手の道 `GET /api/backup`（DB の揃ったバックアップ）と `GET /api/logs`（残した記録）。0.8.x の server の同じ道と同じ振る舞い
//! （v0.8.0 の tag の tests/api.rs の backup の試験と tests/logs.rs を移した物）。
mod common;

use std::path::Path;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use common::{App, error_type, get, refused, temp_db};
use http_body_util::BodyExt;
use message_records_server::runlog::RunLog;
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use tower::ServiceExt;

/// DB の folder の中の、バックアップの一時の file の名（`message-records.db.backup-…`）。
fn leftovers(db: &Path) -> Vec<String> {
    std::fs::read_dir(db.parent().unwrap())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.contains(".backup-"))
        .collect()
}

/// 受けたバックアップを別の folder に置き、読むだけで開く（壊れていない・外のキーの崩れが無いことも見る）。
async fn open_copy(bytes: &[u8]) -> (SqlitePool, std::path::PathBuf) {
    let copy = temp_db("backup-copy");
    tokio::fs::write(&copy, bytes).await.unwrap();
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(SqliteConnectOptions::new().filename(&copy).read_only(true))
        .await
        .unwrap();
    let integrity: String = sqlx::query_scalar("pragma integrity_check")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(integrity, "ok");
    let broken: Vec<(String,)> = sqlx::query_as("select \"table\" from pragma_foreign_key_check")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert!(broken.is_empty(), "{broken:?}");
    (pool, copy)
}

#[tokio::test]
async fn backup_is_a_whole_sqlite_file_with_the_messages_and_their_senders() {
    let app = App::start().await;
    app.place_message(
        "p",
        "m-1",
        "sessionIssuer=tpm&sessionRef=claude.session%3Aa",
    )
    .await;
    app.place_message("p", "m-2", "").await;

    let (status, headers, bytes) = app.send(get("/api/backup")).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&bytes)
    );
    assert_eq!(
        headers.get(header::CONTENT_TYPE).unwrap(),
        "application/vnd.sqlite3"
    );
    assert_eq!(
        headers.get(header::CONTENT_DISPOSITION).unwrap(),
        "attachment; filename=\"message-records.db\""
    );
    assert!(bytes.starts_with(b"SQLite format 3\0"));
    // 送り始めたら、一時の file は消す。
    assert_eq!(leftovers(&app.path), Vec::<String>::new());

    let (pool, copy) = open_copy(&bytes).await;
    let messages: Vec<(String, Option<i64>)> =
        sqlx::query_as("select message_id, sender_id from messages order by message_id")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        messages,
        [("m-1".to_owned(), Some(1)), ("m-2".to_owned(), None)]
    );
    let senders: i64 = sqlx::query_scalar("select count(*) from senders")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(senders, 1);
    // 3.0.0 で落としたページと file の表は、写しにも無い。
    let gone: i64 = sqlx::query_scalar(
        "select count(*) from sqlite_master where name in ('pages', 'files', 'removed', 'files_removed')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(gone, 0);
    pool.close().await;
    common::remove_db(&copy);
}

#[tokio::test]
async fn backup_of_an_empty_store_is_a_sqlite_file_too() {
    let app = App::start().await;
    let (status, _, bytes) = app.send(get("/api/backup")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(bytes.starts_with(b"SQLite format 3\0"));
    let (pool, copy) = open_copy(&bytes).await;
    pool.close().await;
    common::remove_db(&copy);
}

/// 時間切れは答えの頭までを数え、本文を送る間は数えない（大きな DB の file を送る途中で切らない）。
#[tokio::test]
async fn backup_body_is_not_cut_by_the_request_timeout() {
    let app = App::start_with(message_records_server::Config {
        timeout: Duration::from_millis(500),
        ..Default::default()
    })
    .await;
    app.place_message("p", "m-1", "").await;
    let response = app.app.clone().oneshot(get("/api/backup")).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    // 時間切れの長さより後に読み始める。
    tokio::time::sleep(Duration::from_millis(800)).await;
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    assert!(bytes.starts_with(b"SQLite format 3\0"));
    let (pool, copy) = open_copy(&bytes).await;
    let messages: i64 = sqlx::query_scalar("select count(*) from messages")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(messages, 1);
    pool.close().await;
    common::remove_db(&copy);
}

/// 写しを作る間に時間切れで待つのをやめても、一時の file は DB の隣に残らない（作る task が終わりまで走って名を消す）。
#[tokio::test]
async fn backup_cut_by_the_timeout_leaves_no_file_beside_the_db() {
    let app = App::start().await;
    // 写しを作るのに 1 ms より長くかかる大きさにする（8000 字の記録を 2000 件。およそ 16 MB）。
    app.execute(
        "with recursive i(n) as (select 1 union all select n + 1 from i where n < 2000)
         insert into messages(project, message_id, heading, from_name, to_name, text, sent_at, state, created_at, updated_at)
         select 'p', 'm-' || n, 'request', 'a', 'b', hex(randomblob(4000)), '2026-11-24T00:00:00.000Z', 'waiting',
                '2026-11-24T00:00:00.000Z', '2026-11-24T00:00:00.000Z'
         from i",
    )
    .await;
    let short = message_records_server::app_with(
        app.db.clone(),
        message_records_server::Config {
            timeout: Duration::from_millis(1),
            ..Default::default()
        },
    );
    let response = short.oneshot(get("/api/backup")).await.unwrap();
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    // 作る task が終わるのを待つ。task がまだ file を作り始めていない時に見ると空と見て通ってしまうので、
    // 読む接続がみな空く（task が接続を返した）まで待ってから見る。
    let mut held = Vec::new();
    for _ in 0..4 {
        held.push(app.db.read().acquire().await.unwrap());
    }
    drop(held);
    // 返した後の「開く・名を消す」が終わるまで。
    let started = std::time::Instant::now();
    while !leftovers(&app.path).is_empty() && started.elapsed() < Duration::from_secs(10) {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(leftovers(&app.path), Vec::<String>::new());
}

#[tokio::test]
async fn backup_from_outside_the_host_is_forbidden() {
    let app = App::start().await;
    let request = Request::get("/api/backup")
        .header(header::HOST, "evil.example")
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = app.send(request).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    refused(&headers, &body, "Forbidden");
}

/// 読む接続をみな握っておく（バックアップは読む接続で作るので、作ろうとすれば待って 503 になる）。
async fn hold_reads(app: &App) -> Vec<sqlx::pool::PoolConnection<sqlx::Sqlite>> {
    let mut held = Vec::new();
    for _ in 0..message_records_server::db::READS {
        held.push(app.db.read().acquire().await.unwrap());
    }
    held
}

fn backup_with(method: Method, headers: &[(&str, &str)]) -> Request<Body> {
    let mut request = Request::builder()
        .method(method)
        .uri("/api/backup")
        .header(header::HOST, common::HOST);
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    request.body(Body::empty()).unwrap()
}

/// 時間切れを短くした App（作ろうとする要求が、握った接続を待って早く 503 になる）。
async fn short_timeout_app() -> App {
    App::start_with(message_records_server::Config {
        timeout: Duration::from_millis(500),
        ..Default::default()
    })
    .await
}

/// browser の中のページからの要求（`Origin` か、`none` でない `Sec-Fetch-Site`。ほかの site・127.0.0.1 の別の口・同じ口の
/// ページの `<img src=…/api/backup>` など）は、バックアップを作る前に 403 で断る（t-w33t。castlist 6.5.2 と同じ形）。
/// 読む接続をみな握っておき、断る答えが待たずに返ることで、作ろうとしていないことを見る（作ろうとする要求は 503 になる。対照）。
#[tokio::test]
async fn backup_for_a_page_in_the_browser_is_refused_before_it_is_made() {
    let app = short_timeout_app().await;
    let held = hold_reads(&app).await;
    let forms: &[&[(&str, &str)]] = &[
        &[("origin", "http://evil.example")],
        &[("origin", "http://127.0.0.1:8806")],
        &[("origin", "null")],
        &[("sec-fetch-site", "cross-site")],
        &[("sec-fetch-site", "Cross-Site")],
        &[("sec-fetch-site", "same-site")],
        &[("sec-fetch-site", "same-origin")],
        &[("sec-fetch-site", "Same-Origin")],
        &[("sec-fetch-site", "something-new")],
        &[("sec-fetch-site", "")],
        &[("sec-fetch-site", "none, same-site")],
        &[("sec-fetch-site", "none"), ("sec-fetch-site", "same-site")],
    ];
    for form in forms {
        for method in [Method::GET, Method::HEAD] {
            let (status, headers, body) = app.send(backup_with(method.clone(), form)).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{method} {form:?}");
            assert_eq!(error_type(&headers), "Forbidden", "{method} {form:?}");
            if method == Method::GET {
                assert_eq!(
                    refused(&headers, &body, "Forbidden"),
                    "browser の中のページからのバックアップの頼みは受けない"
                );
            } else {
                assert!(body.is_empty(), "{form:?}");
            }
        }
    }
    assert_eq!(leftovers(&app.path), Vec::<String>::new());
    // 対照: 同じ握り方で、作ろうとする要求は待って 503 になる。
    let (status, _, _) = app.send(get("/api/backup")).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    drop(held);
}

/// `HEAD` は、バックアップを作らずに GET と同じ header を返す（本文は空。t-w33t の前は作ってから本文を捨てていた）。
#[tokio::test]
async fn backup_head_answers_the_headers_without_making_one() {
    let app = short_timeout_app().await;
    let held = hold_reads(&app).await;
    for form in [&[][..], &[("sec-fetch-site", "none")][..]] {
        let (status, headers, body) = app.send(backup_with(Method::HEAD, form)).await;
        assert_eq!(status, StatusCode::OK, "{form:?}");
        assert_eq!(
            headers.get(header::CONTENT_TYPE).unwrap(),
            "application/vnd.sqlite3"
        );
        assert_eq!(
            headers.get(header::CONTENT_DISPOSITION).unwrap(),
            "attachment; filename=\"message-records.db\""
        );
        assert!(body.is_empty());
    }
    assert_eq!(leftovers(&app.path), Vec::<String>::new());
    drop(held);
}

/// 人が打った URL（`Sec-Fetch-Site: none`。大文字も）は、今どおりバックアップを返す。`curl`・roster・CLI は `Origin` も
/// `Sec-Fetch-Site` も付けない（上の試験の素の要求）。
#[tokio::test]
async fn backup_from_a_typed_url_is_served() {
    let app = App::start().await;
    for value in ["none", "None"] {
        let (status, _, bytes) = app
            .send(backup_with(Method::GET, &[("sec-fetch-site", value)]))
            .await;
        assert_eq!(status, StatusCode::OK, "{value}");
        assert!(bytes.starts_with(b"SQLite format 3\0"), "{value}");
    }
}

#[tokio::test]
async fn logs_are_the_marks_and_the_lines_as_text() {
    let dir = temp_db("logs").with_file_name("logs");
    let log = RunLog::at(dir.clone());
    log.start("9.9.9");
    let app = App::start_with(message_records_server::Config {
        runlog: Some(log),
        ..Default::default()
    })
    .await;
    let (status, headers, body) = app.send(get("/api/logs")).await;
    let body = String::from_utf8(body).unwrap();
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        headers.get(header::CONTENT_TYPE).unwrap(),
        "text/plain; charset=utf-8"
    );
    assert!(body.starts_with("== runs.log\n"), "{body}");
    assert!(body.contains(" start version=9.9.9\n"), "{body}");
    assert!(body.contains("== server.log (oldest first)\n"), "{body}");
    // host の外からの名では断る。
    let request = Request::get("/api/logs")
        .header(header::HOST, "evil.example")
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = app.send(request).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    refused(&headers, &body, "Forbidden");
    common::remove_db(&dir.with_file_name("message-records.db"));
}

/// 記録の置き場を付けない道筋（Router を直に呼ぶ試験）では、`GET /api/logs` は 404 `NotFound`（0.8.x の server と同じく 404）。
#[tokio::test]
async fn logs_without_a_place_for_them_are_not_found() {
    let app = App::start().await;
    let (status, headers, body) = app.send(get("/api/logs")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(error_type(&headers), "NotFound");
    let message = refused(&headers, &body, "NotFound");
    assert!(message.contains("記録の置き場"), "{message}");
}
