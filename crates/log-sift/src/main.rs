use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;
use std::process::ExitCode;

const LEVELS: [&str; 5] = ["TRACE", "DEBUG", "INFO", "WARN", "ERROR"];
const USAGE: &str = "Usage: log-sift <file> <TRACE|DEBUG|INFO|WARN|ERROR>";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("log-sift: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let (Some(path), Some(level), None) = (args.next(), args.next(), args.next()) else {
        return Err(USAGE.to_owned());
    };

    let level = level.to_str().unwrap_or_default();
    if !LEVELS.contains(&level) {
        return Err(format!("invalid log level\n{USAGE}"));
    }

    let path = Path::new(&path);
    let file =
        File::open(path).map_err(|error| format!("cannot open {}: {error}", path.display()))?;
    let mut output = io::stdout().lock();

    for line in BufReader::new(file).lines() {
        let line = line.map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        if matches_level(&line, level) {
            writeln!(output, "{line}").map_err(|error| format!("cannot write output: {error}"))?;
        }
    }

    Ok(())
}

fn matches_level(line: &str, level: &str) -> bool {
    line.split_whitespace().next() == Some(level)
}
