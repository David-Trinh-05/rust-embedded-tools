use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

fn run(args: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_dupes"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args)
        .output()
        .unwrap()
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let path =
            env::temp_dir().join(format!("dupes-{}-{}", std::process::id(), stamp.as_nanos()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn matches_the_demo_and_leaves_files_intact() {
    let sample = Path::new("sample");
    let original = sample.join("original.txt");
    let copy = sample.join("backup").join("copy.txt");
    let different = sample.join("other.txt");
    let paths = [&original, &copy, &different];
    let before = paths.map(|path| fs::read(path).unwrap());
    assert_eq!(before[0].len(), before[2].len());
    let output = run(&[sample]);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("Group 1:\n  {copy:?}\n  {original:?}\n"),
    );
    assert_eq!(paths.map(|path| fs::read(path).unwrap()), before);
}

#[test]
fn separates_equal_length_binary_files_with_a_late_difference() {
    let directory = Scratch::new();
    let root = &directory.0;
    let a = root.join("a.bin");
    let b = root.join("b.bin");
    let c = root.join("c.bin");
    let d = root.join("d.bin");
    let mut bytes = vec![0xFF; 20_000];
    fs::write(&a, &bytes).unwrap();
    fs::write(&c, &bytes).unwrap();
    *bytes.last_mut().unwrap() = 0x00;
    fs::write(&b, &bytes).unwrap();
    fs::write(&d, &bytes).unwrap();
    let output = run(&[root]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("Group 1:\n  {a:?}\n  {c:?}\nGroup 2:\n  {b:?}\n  {d:?}\n"),
    );
}

#[test]
fn reports_a_missing_directory_on_stderr() {
    let directory = Scratch::new();
    let missing = directory.0.join("missing");
    let output = run(&[&missing]);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(
        error.contains("cannot inspect") && error.contains("missing"),
        "{error}"
    );
}

#[cfg(unix)]
#[test]
fn skips_links_including_a_directory_cycle() {
    use std::os::unix::fs::symlink;

    let directory = Scratch::new();
    let root = &directory.0;
    fs::write(root.join("original.bin"), []).unwrap();
    symlink("original.bin", root.join("copy.bin")).unwrap();
    symlink(".", root.join("loop")).unwrap();
    let output = run(&[root]);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}
