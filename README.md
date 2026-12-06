# Rust Embedded Tools

Six independent Rust tools for embedded development, sensor data and deployment checks. Run these examples from the workspace root.

| Tool | What it does | Run |
| --- | --- | --- |
| [dupes](crates/dupes/) | Finds sets of byte-identical files. | `cargo run -p dupes -- crates/dupes/sample` |
| [log-sift](crates/log-sift/) | Filters plain-text logs by severity. | `cargo run -p log-sift -- crates/log-sift/sample.log ERROR` |
| [sensor-stats](crates/sensor-stats/) | Summarizes sensor readings in one pass. | `cargo run -p sensor-stats -- crates/sensor-stats/sample.csv` |
| [http-pulse](crates/http-pulse/) | Checks HTTP endpoints with bounded concurrency. | Start `cargo run -p http-pulse --example demo_server`, then run `cargo run -p http-pulse -- http://127.0.0.1:3000/health`. |
| [telemetry-replay](crates/telemetry-replay/) | Replays timestamped sensor data at an adjustable speed. | `cargo run -p telemetry-replay -- crates/telemetry-replay/sample.csv --speed 2` |
| [button-debounce](crates/button-debounce/) | Debounces GPIO buttons with a non-blocking `no_std` state machine. | `cargo run -p button-debounce --example trace` |

## Build and test

```sh
cargo build --workspace
cargo test --workspace
```

Each crate includes its original README and usage details.
