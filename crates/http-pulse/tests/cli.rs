use std::future::pending;
use std::net::SocketAddr;
use std::process::Output;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Arc;
use std::time::Duration;

use axum::extract::State;
use axum::http::StatusCode;
use axum::{routing::get, Router};
use serde_json::Value;
use tokio::net::{TcpListener, TcpSocket};
use tokio::process::Command;
use tokio::sync::Barrier;
use tokio::task::JoinHandle;

struct Server {
    addr: SocketAddr,
    task: JoinHandle<std::io::Result<()>>,
}

impl Server {
    async fn start(app: Router) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let task = tokio::spawn(async move { axum::serve(listener, app).await });
        Self { addr, task }
    }

    fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.addr)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn invoke(args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_http-pulse"));
    command
        .args(args)
        .env("NO_PROXY", "127.0.0.1")
        .env("no_proxy", "127.0.0.1")
        .kill_on_drop(true);
    tokio::time::timeout(Duration::from_secs(12), command.output())
        .await
        .expect("CLI exceeded the test deadline")
        .unwrap()
}

#[tokio::test]
async fn distinguishes_failures_and_starts_deadline_after_queueing() {
    let app = Router::new()
        .route("/slow", get(pending::<StatusCode>))
        .route("/health", get(|| async { StatusCode::OK }))
        .route(
            "/unavailable",
            get(|| async { StatusCode::SERVICE_UNAVAILABLE }),
        );
    let server = Server::start(app).await;
    let closed = TcpSocket::new_v4().unwrap();
    closed.bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let refused = format!("http://{}/health", closed.local_addr().unwrap());
    let urls = [
        server.url("/slow"),
        server.url("/health"),
        server.url("/unavailable"),
        refused,
    ];
    let mut args = vec![
        "--format",
        "json",
        "--concurrency",
        "1",
        "--timeout-ms",
        "400",
    ];
    args.extend(urls.iter().map(String::as_str));

    let output = invoke(&args).await;
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let report: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let expected = ["timeout", "healthy", "http_error", "connection_error"];
    assert_eq!(report.len(), expected.len());
    for ((row, url), outcome) in report.iter().zip(urls).zip(expected) {
        assert_eq!(row["url"], url);
        assert_eq!(row["outcome"], outcome);
    }
    assert_eq!(report[1]["status"], 200);
    assert_eq!(report[2]["status"], 503);
    assert!(
        report[1]["queue_ms"].as_u64().unwrap() >= report[0]["elapsed_ms"].as_u64().unwrap(),
        "{report:?}",
    );
}

struct Load {
    active: AtomicUsize,
    peak: AtomicUsize,
    wave: Barrier,
}

async fn counted(State(load): State<Arc<Load>>) -> StatusCode {
    let active = load.active.fetch_add(1, Relaxed) + 1;
    load.peak.fetch_max(active, Relaxed);
    load.wave.wait().await;
    tokio::time::sleep(Duration::from_millis(30)).await;
    load.active.fetch_sub(1, Relaxed);
    StatusCode::NO_CONTENT
}

#[tokio::test]
async fn completes_twenty_checks_with_four_active_requests_at_peak() {
    let load = Arc::new(Load {
        active: AtomicUsize::new(0),
        peak: AtomicUsize::new(0),
        wave: Barrier::new(4),
    });
    let server = Server::start(
        Router::new()
            .route("/batch", get(counted))
            .with_state(load.clone()),
    )
    .await;
    let urls: Vec<_> = (0..20)
        .map(|id| server.url(&format!("/batch?id={id}")))
        .collect();
    let mut args = vec![
        "--format",
        "json",
        "--concurrency",
        "4",
        "--timeout-ms",
        "3000",
    ];
    args.extend(urls.iter().map(String::as_str));

    let output = invoke(&args).await;
    assert!(output.status.success(), "{output:?}");
    let report: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report.len(), 20);
    assert_eq!(load.peak.load(Relaxed), 4);
    for (row, url) in report.iter().zip(urls) {
        assert_eq!(row["url"], url);
        assert_eq!(row["outcome"], "healthy");
        assert_eq!(row["status"], 204);
    }
}

#[tokio::test]
async fn reports_redirects_as_observed_in_the_table() {
    let app = Router::new()
        .route(
            "/redirect",
            get(|| async { axum::response::Redirect::temporary("/health") }),
        )
        .route("/health", get(|| async { StatusCode::OK }));
    let server = Server::start(app).await;
    let output = invoke(&[&server.url("/redirect")]).await;
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("http_error 307"), "{stdout}");
    assert!(stdout.contains("/redirect"), "{stdout}");
}

#[tokio::test]
async fn rejects_invalid_configuration_before_printing_a_report() {
    let endpoint = "http://127.0.0.1:1/health";
    for args in [
        vec![],
        vec!["--concurrency", "0", endpoint],
        vec!["--timeout-ms", "0", endpoint],
        vec!["--timeout-ms", "300001", endpoint],
        vec!["ftp://127.0.0.1/health"],
    ] {
        let output = invoke(&args).await;
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}
