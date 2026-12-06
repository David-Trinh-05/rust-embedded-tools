# http-pulse

A Rust CLI for running HTTP health checks after a deployment. It checks an
explicit list of HTTP(S) endpoints, limits active requests, and returns a
report suitable for a CI smoke test.

## Run the local demo

Start the example server in one terminal.

```sh
cargo run --locked --example demo_server
```

In another terminal, run the checker.

```sh
cargo run --quiet --locked -- --concurrency 2 --timeout-ms 300 \
  http://127.0.0.1:3000/health \
  http://127.0.0.1:3000/unavailable \
  http://127.0.0.1:3000/slow
```

The expected outcomes are `healthy 200`, `http_error 503`, and `timeout` in
input order. The exit code is 1 because two checks fail. Run `http-pulse --help`
for configuration options.

## Output and exit codes

The default output is a table. `--format json` writes a JSON array to stdout
with one row per URL in input order. Example row from a successful check:

```json
{
  "url": "http://127.0.0.1:3000/health",
  "queue_ms": 0,
  "elapsed_ms": 1,
  "outcome": "healthy",
  "status": 200
}
```

| Outcome | Meaning |
| --- | --- |
| `healthy` | HTTP 2xx |
| `http_error` | An HTTP response outside 2xx, including an observed redirect |
| `timeout` | The request exceeded its deadline |
| `connection_error` | The HTTP client classified the failure as a connection error |
| `request_error` | Another request failure |

Rows with an HTTP response include its numeric `status`. Exit code `0` means
all checks passed, `1` means at least one check failed, and `2` means the CLI
could not complete the run due to a usage or tool error.

## Scheduling and timing

The CLI shares one HTTP client across checks. A Tokio `JoinSet` holds at
most `--concurrency` tasks (default 4). The scheduler reaps one result
before adding another task at capacity. A check completes when response
headers arrive, an error occurs, or its deadline expires. The HTTP client
returns the original response for redirects.

`queue_ms` measures the time from the start of the batch until the check
begins. `elapsed_ms` measures the time from check start to its outcome.
The `--timeout-ms` deadline applies to the latter interval. It defaults
to 1,000 ms and accepts values from 1 to 300,000 ms.

## Verify

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
```

The tests launch the actual CLI and bind local HTTP servers on ephemeral
ports. A server-side counter verifies a peak of four concurrent requests
while the CLI checks twenty URLs. Other tests cover a stalled endpoint,
queue timing, HTTP 503, a refused connection, redirects, JSON output, and
invalid configuration. CI runs the same checks.
