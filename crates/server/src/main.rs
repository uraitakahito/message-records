//! message-records の server を起こす binary（`message-records-server`）。release の image（Containerfile）に /message-records-server の名で入る。
//! 手で動かして見るのにも使う（本物の binary を起こす試験は tests/server.rs など）。
//!
//! - `MESSAGE_RECORDS_DB`（既定 `/data/message-records.db`）を開き、`MESSAGE_RECORDS_LISTEN`（既定 `0.0.0.0:8080`）で待ち受ける。
//! - castlist の設定（`MESSAGE_RECORDS_CASTLIST_URL`）の形が違う時と、server が前の名（pagetray。5.0.0 で替えた）で
//!   読んでいた環境変数（[`OLD_NAMES`]）が付いている時は、記録の置き場も DB も作らずに、stderr に訳を書いて 1 で終わる。
//! - 記録の置き場は DB の隣の `logs/`（[`message_records_server::runlog`]）。起きたら初めに、前の回の終わり方の行（`previous: …`）を出す。
//! - 止める合図（SIGTERM・SIGINT）で新しい問い合わせを断り、新着の知らせの流れを閉じ、走っている物を終えてから閉じる
//!   （待つのは [`SHUTDOWN_WAIT`] まで）。
use std::future::IntoFuture;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use message_records_server::castlist::Castlist;
use message_records_server::db::Db;
use message_records_server::runlog::{self, RunLog};
use message_records_server::{Config, REQUEST_TIMEOUT, app_with};
use tokio::signal::unix::{SignalKind, signal};
use tokio_util::sync::CancellationToken;

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        eprintln!("{}", message_records_server::usage());
        return ExitCode::from(2);
    }
    // 前の名の環境変数は読まない。黙って既定の DB の path で起きると、前の名で DB を指していた起こし方が空の DB で動くので、止める。
    let old = old_names(std::env::vars_os().filter_map(|(name, _)| name.into_string().ok()));
    if !old.is_empty() {
        eprintln!(
            "message-records: 前の名の環境変数（{}）は、5.0.0 から読まない。MESSAGE_RECORDS_ で始まる名に替えてから起こす",
            old.join("・")
        );
        return ExitCode::FAILURE;
    }
    let path = PathBuf::from(env_or("MESSAGE_RECORDS_DB", "/data/message-records.db"));
    // 形の違う castlist の設定は、記録の置き場も DB も作らずに断る（castlist の URL が無ければ、付随する id だけを残す）。
    let castlist = match Castlist::from_env() {
        Ok(castlist) => castlist,
        Err(e) => {
            eprintln!("message-records: {e}");
            return ExitCode::FAILURE;
        }
    };
    // 記録の置き場は DB の隣の logs/。DB を開く前に用意する（開けなかった訳も残すため）。
    let log = RunLog::beside(&path);
    runlog::init(&log);
    let previous = log.previous();
    log.start(env!("CARGO_PKG_VERSION"));
    log.hook_panics();
    tracing::info!("{previous}");

    match serve(&path, castlist, &log).await {
        Ok(()) => {
            log.stopped();
            tracing::info!("message-records stopped");
            ExitCode::SUCCESS
        }
        Err(e) => {
            // 誤りで終わった印を残す。残さないと、次の起動で SIGKILL と見分けられない。
            log.failed(&e.to_string());
            tracing::error!("message-records: {e}");
            ExitCode::FAILURE
        }
    }
}

/// 起きて、止める合図まで受け続ける。
async fn serve(
    path: &Path,
    castlist: Option<Castlist>,
    log: &RunLog,
) -> Result<(), Box<dyn std::error::Error>> {
    let listen = env_or("MESSAGE_RECORDS_LISTEN", "0.0.0.0:8080");
    // container の中では PID 1 になる。PID 1 は、受け口を作らないと止める合図を無視する。
    // 合図が来たら新しい問い合わせを断り、新着の知らせの流れを閉じ（閉じないと、聞き手が切るまで待ち続ける）、
    // 走っている物を終えてから閉じる。
    // 受け口は、DB を開く前に作る。起きた行を見てから合図を送る物（試験など）が、受け口の無い間に合図を送ると、
    // 合図の既定のとおり、記録を書かずに殺される（t-x36a の Linux の測りで 1800 回中 25 回）。行を待たずに送る物
    // （container を止める命令など）の、DB を開く間・待ち受ける間に来た合図は、待ち受けた後に受けて、すぐ閉じる
    // （受け口の無い間に来ると、PID 1 では無視されて SIGKILL まで待つ。t-q4kd）。
    // serve に入る前（runtime と記録の置き場を用意する間）に来た合図は、まだ受けない。
    let mut term = signal(SignalKind::terminate())?;
    let mut int = signal(SignalKind::interrupt())?;
    // 開けない時（移行に落ちた・外のキーの崩れた行がある）は、訳を出して起きない。
    let db = Arc::new(Db::open(path).await?);
    let listener = tokio::net::TcpListener::bind(&listen).await?;
    // 待ち受けた所を出す（port を 0 にして空いた port を取らせた時も、取れた port が読める）。
    tracing::info!(
        "message-records {} listen={} db={}{}",
        env!("CARGO_PKG_VERSION"),
        listener.local_addr()?,
        path.display(),
        castlist
            .as_ref()
            .map_or(String::new(), |c| format!(" castlist={}", c.api()))
    );
    tokio::spawn(runlog::keep_alive(log.clone()));

    let closing = CancellationToken::new();
    let config = Config {
        timeout: REQUEST_TIMEOUT,
        castlist,
        runlog: Some(log.clone()),
        closing: closing.clone(),
    };
    let signalled = log.clone();
    let stopping = closing.clone();
    let serving = axum::serve(listener, app_with(db.clone(), config))
        .with_graceful_shutdown(async move {
            let name = tokio::select! {
                _ = term.recv() => "SIGTERM",
                _ = int.recv() => "SIGINT",
            };
            // 合図を受けた時に 1 行。走っている物を待つ間に切られても、合図を受けたことは残る。
            // 閉じ終えた印（stopped）は、呼んだ側が書く。
            signalled.signal(name);
            tracing::info!("signal {name}");
            closing.cancel();
        })
        .into_future();
    // 合図の後、走っている物を待つのは SHUTDOWN_WAIT まで（受け口を作ったので、2 度目の合図でも終わらない。
    // 遅い送り手・切らない client が居ても、container を止める命令の SIGKILL より前に、DB を閉じて印を残して終わる）。
    let served = tokio::select! {
        served = serving => served,
        () = async {
            stopping.cancelled().await;
            tokio::time::sleep(SHUTDOWN_WAIT).await;
        } => {
            tracing::warn!("stop wait exceeded wait={}s", SHUTDOWN_WAIT.as_secs());
            Ok(())
        }
    };
    // 受けるのに落ちた時も、DB は閉じてから訳を返す（WAL を畳む）。
    db.close().await;
    Ok(served?)
}

/// 止める合図の後、走っている問い合わせを待つ長さ。問い合わせの時間切れ（5 秒）と、container を止める命令が SIGKILL を
/// 送るまでの待ちより短くする。
const SHUTDOWN_WAIT: Duration = Duration::from_secs(3);

fn env_or(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_owned())
}

/// server が前の名（pagetray）で読んでいた環境変数（5.0.0 で `MESSAGE_RECORDS_*` に替えた）。CLI の前の名
/// （`PAGETRAY_URL`・`PAGETRAY_LANG`・`PAGETRAY_NO_DELETE`）は見ない。roster がメンバーの shell に付けて渡すので、
/// その shell から起こした時に止まらないように。
const OLD_NAMES: [&str; 3] = ["PAGETRAY_CASTLIST_URL", "PAGETRAY_DB", "PAGETRAY_LISTEN"];

/// 付いている環境変数の名のうち、[`OLD_NAMES`] に当たる物を並べて返す。
fn old_names(names: impl Iterator<Item = String>) -> Vec<String> {
    let mut old: Vec<String> = names
        .filter(|name| OLD_NAMES.contains(&name.as_str()))
        .collect();
    old.sort();
    old
}
