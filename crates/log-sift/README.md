# log-sift

`log-sift` finds lines at a chosen level in plain-text logs. It uses Rust's
standard library and reads the input one line at a time with `BufReader`.

## Run the demo

With Rust and Cargo installed, run this from the repository root.

```sh
cargo run --quiet -- sample.log ERROR
```

```text
ERROR connection timeout
ERROR sensor disconnected
```

The input uses UTF-8. The first whitespace-delimited word on each line
determines its level. Supported levels are `TRACE`, `DEBUG`, `INFO`, `WARN`,
and `ERROR`. Matching is case-sensitive and preserves the line order. For
example, `INFO previous ERROR was cleared` matches `INFO`.

A search with no matches succeeds with empty output. Argument and I/O errors
go to stderr and produce a nonzero exit status.

## Run the tests

```sh
cargo test
```

The integration tests exercise the CLI with matching lines, an empty result,
missing arguments, an invalid level, and a missing file.
