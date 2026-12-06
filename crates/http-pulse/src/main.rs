use std::error::Error;
use std::io::{self, Write};
use std::num::NonZeroUsize;
use std::process::ExitCode;
use std::time::Duration;

use clap::{Parser, ValueEnum};
use reqwest::{Client, Url};
use serde::Serialize;
use tokio::task::{JoinError, JoinSet};
use tokio::time::{self, Instant};

#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Maximum number of active HTTP checks.
    #[arg(long, default_value = "4")]
    concurrency: NonZeroUsize,

    /// Milliseconds from request start until response headers are received.
    #[arg(long, default_value_t = 1000, value_parser = clap::value_parser!(u64).range(1..=300_000))]
    timeout_ms: u64,

    /// How to print the completed report.
    #[arg(long, value_enum, default_value = "table")]
    format: Format,

    /// One or more explicit HTTP(S) endpoint URLs.
    #[arg(required = true, value_parser = parse_url)]
    urls: Vec<Url>,
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Table,
    Json,
}

#[derive(Serialize)]
struct Probe {
    url: String,
    queue_ms: u128,
    elapsed_ms: u128,
    #[serde(flatten)]
    outcome: Outcome,
}

#[derive(Serialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
enum Outcome {
    Healthy { status: u16 },
    HttpError { status: u16 },
    Timeout,
    ConnectionError,
    RequestError,
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    match run(Args::parse()).await {
        Ok(code) => code,
        Err(error) => {
            eprintln!("http-pulse: {error}");
            ExitCode::from(2)
        }
    }
}

fn parse_url(value: &str) -> Result<Url, &'static str> {
    let url = Url::parse(value).map_err(|_| "expected a valid HTTP(S) URL")?;
    if !matches!(url.scheme(), "http" | "https") || url.host().is_none() {
        return Err("expected an HTTP(S) URL with a host");
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("endpoint URLs must omit user credentials");
    }
    Ok(url)
}

async fn run(args: Args) -> Result<ExitCode, Box<dyn Error>> {
    let client = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .build()?;
    let report = check_all(
        client,
        args.urls,
        args.concurrency,
        Duration::from_millis(args.timeout_ms),
    )
    .await?;
    write_report(&mut io::stdout().lock(), args.format, &report)?;

    if report
        .iter()
        .all(|probe| matches!(probe.outcome, Outcome::Healthy { .. }))
    {
        Ok(ExitCode::SUCCESS)
    } else {
        Ok(ExitCode::from(1))
    }
}

async fn check_all(
    client: Client,
    urls: Vec<Url>,
    concurrency: NonZeroUsize,
    timeout: Duration,
) -> Result<Vec<Probe>, JoinError> {
    let queued_at = Instant::now();
    let mut completed = Vec::with_capacity(urls.len());
    let mut active = JoinSet::new();

    for (index, url) in urls.into_iter().enumerate() {
        if active.len() == concurrency.get() {
            let finished = active.join_next().await.expect("the task set is full")?;
            completed.push(finished);
        }
        active.spawn(check(index, url, client.clone(), queued_at, timeout));
    }
    while let Some(finished) = active.join_next().await {
        completed.push(finished?);
    }

    completed.sort_unstable_by_key(|(index, _)| *index);
    Ok(completed.into_iter().map(|(_, probe)| probe).collect())
}

async fn check(
    index: usize,
    url: Url,
    client: Client,
    queued_at: Instant,
    timeout: Duration,
) -> (usize, Probe) {
    let display_url = url.to_string();
    let started = Instant::now();
    let outcome = match time::timeout(timeout, client.get(url).send()).await {
        Ok(Ok(response)) => {
            let status = response.status();
            if status.is_success() {
                Outcome::Healthy {
                    status: status.as_u16(),
                }
            } else {
                Outcome::HttpError {
                    status: status.as_u16(),
                }
            }
        }
        Err(_) => Outcome::Timeout,
        Ok(Err(error)) if error.is_timeout() => Outcome::Timeout,
        Ok(Err(error)) if error.is_connect() => Outcome::ConnectionError,
        Ok(Err(_)) => Outcome::RequestError,
    };
    (
        index,
        Probe {
            url: display_url,
            queue_ms: started.duration_since(queued_at).as_millis(),
            elapsed_ms: started.elapsed().as_millis(),
            outcome,
        },
    )
}

fn write_report(
    output: &mut impl Write,
    format: Format,
    report: &[Probe],
) -> Result<(), Box<dyn Error>> {
    match format {
        Format::Json => {
            serde_json::to_writer_pretty(&mut *output, report)?;
            writeln!(output)?;
        }
        Format::Table => {
            writeln!(
                output,
                "{:<18} {:>8} {:>10}  URL",
                "RESULT", "QUEUE MS", "ELAPSED MS"
            )?;
            for probe in report {
                let result = match probe.outcome {
                    Outcome::Healthy { status } => format!("healthy {status}"),
                    Outcome::HttpError { status } => format!("http_error {status}"),
                    Outcome::Timeout => "timeout".to_owned(),
                    Outcome::ConnectionError => "connection_error".to_owned(),
                    Outcome::RequestError => "request_error".to_owned(),
                };
                writeln!(
                    output,
                    "{result:<18} {:>8} {:>10}  {}",
                    probe.queue_ms, probe.elapsed_ms, probe.url,
                )?;
            }
        }
    }
    output.flush()?;
    Ok(())
}
