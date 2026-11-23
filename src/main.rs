use std::collections::BTreeMap;
use std::env;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "Usage: dupes <directory>";
const BLOCK_SIZE: usize = 8 * 1024;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("dupes: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let (Some(root), None) = (args.next(), args.next()) else {
        return Err(USAGE.to_owned());
    };
    let files = files_by_size(Path::new(&root))?;
    let groups = duplicate_groups(files)?;
    write_groups(&mut io::stdout().lock(), groups)
        .map_err(|error| format!("cannot write output: {error}"))
}

fn files_by_size(root: &Path) -> Result<BTreeMap<u64, Vec<PathBuf>>, String> {
    let metadata =
        fs::symlink_metadata(root).map_err(|error| format!("cannot inspect {root:?}: {error}"))?;
    if !metadata.is_dir() {
        return Err(format!("expected a directory: {root:?}"));
    }

    let mut files = BTreeMap::<u64, Vec<PathBuf>>::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let entries = fs::read_dir(&directory)
            .map_err(|error| format!("cannot open directory {directory:?}: {error}"))?;
        for entry in entries {
            let entry =
                entry.map_err(|error| format!("cannot read directory {directory:?}: {error}"))?;
            let path = entry.path();
            let metadata = entry
                .metadata()
                .map_err(|error| format!("cannot inspect {path:?}: {error}"))?;
            if metadata.is_dir() {
                pending.push(path);
            } else if metadata.is_file() {
                files.entry(metadata.len()).or_default().push(path);
            }
        }
    }
    Ok(files)
}

fn duplicate_groups(files: BTreeMap<u64, Vec<PathBuf>>) -> Result<Vec<Vec<PathBuf>>, String> {
    let mut duplicates = Vec::new();
    for mut paths in files.into_values().filter(|paths| paths.len() > 1) {
        paths.sort_unstable();
        let mut groups: Vec<Vec<PathBuf>> = Vec::new();

        // ponytail: pairwise comparisons can be quadratic within a size bucket.
        // A hash prefilter can cut repeated reads for large buckets.
        'candidate: for path in paths {
            for group in &mut groups {
                if same_contents(&group[0], &path)? {
                    group.push(path);
                    continue 'candidate;
                }
            }
            groups.push(vec![path]);
        }
        duplicates.extend(groups.into_iter().filter(|group| group.len() > 1));
    }
    Ok(duplicates)
}

fn same_contents(left_path: &Path, right_path: &Path) -> Result<bool, String> {
    let open = |path: &Path| {
        File::open(path)
            .map(|file| BufReader::with_capacity(BLOCK_SIZE, file))
            .map_err(|error| format!("cannot open {path:?}: {error}"))
    };
    let mut left = open(left_path)?;
    let mut right = open(right_path)?;

    loop {
        let left_bytes = left
            .fill_buf()
            .map_err(|error| format!("cannot read {left_path:?}: {error}"))?;
        let right_bytes = right
            .fill_buf()
            .map_err(|error| format!("cannot read {right_path:?}: {error}"))?;
        // Reads can produce different chunk lengths. Keep any extra bytes for the next comparison.
        let shared = left_bytes.len().min(right_bytes.len());
        if shared == 0 {
            return Ok(left_bytes.is_empty() && right_bytes.is_empty());
        }
        if left_bytes[..shared] != right_bytes[..shared] {
            return Ok(false);
        }
        left.consume(shared);
        right.consume(shared);
    }
}

fn write_groups(output: &mut impl Write, groups: Vec<Vec<PathBuf>>) -> io::Result<()> {
    for (index, paths) in groups.into_iter().enumerate() {
        writeln!(output, "Group {}:", index + 1)?;
        for path in paths {
            writeln!(output, "  {path:?}")?;
        }
    }
    output.flush()
}
