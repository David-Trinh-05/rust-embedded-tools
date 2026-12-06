# dupes

`dupes` finds groups of files with identical bytes in a directory tree. The
Rust CLI uses the standard library and only reads the files it scans.

## Run the demo

From the repository root, with Rust and Cargo installed:

```sh
cargo run --quiet -- sample
```

```text
Group 1:
  "sample/backup/copy.txt"
  "sample/original.txt"
```

`sample/other.txt` has the same size as both files but contains a different reading.

## How it works

1. Walk subdirectories and group regular file paths by size.
2. Compare files in each size bucket with a representative of each group.
   Each comparison reads blocks of up to 8 KiB from each file, stops at the
   first mismatch, and checks that both files reach EOF together.
3. Print groups of at least two paths in size order, with members sorted by path.

The scan keeps paths in memory and reads file contents in bounded blocks.
Many distinct files of the same size can require a quadratic number of
comparisons.

An empty report means no duplicates were found. Symbolic links and special
files inside the directory are skipped. The root must be a directory. I/O
errors go to stderr with the affected path and produce a nonzero exit status.
Run the scan on a directory whose contents stay stable during the scan.

## Run the tests

```sh
cargo test
```
