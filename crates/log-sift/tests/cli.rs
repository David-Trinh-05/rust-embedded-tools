use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_log-sift"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args)
        .output()
        .expect("run log-sift")
}

#[test]
fn filters_by_the_first_word() {
    let output = run(&["sample.log", "ERROR"]);

    assert!(output.status.success());
    assert_eq!(
        output.stdout,
        b"ERROR connection timeout\nERROR sensor disconnected\n"
    );
}

#[test]
fn succeeds_when_nothing_matches() {
    let output = run(&["sample.log", "DEBUG"]);

    assert!(output.status.success());
    assert!(output.stdout.is_empty());
}

#[test]
fn reports_missing_arguments() {
    let output = run(&["sample.log"]);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Usage: log-sift"));
}

#[test]
fn reports_invalid_level() {
    let output = run(&["sample.log", "ERR"]);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("invalid log level"));
}

#[test]
fn reports_missing_file() {
    let output = run(&["missing.log", "ERROR"]);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("cannot open missing.log"));
}
