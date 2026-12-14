//! Quickening exits cleanly when whatever reads its output stops reading (#51).

use std::io::pipe;
use std::process::{Command, Stdio};

/// Runs quickening with `args`, its stdout a pipe whose reading end is already closed.
fn run_with_closed_stdout(args: &[&str]) -> std::process::Output {
    let (reader, writer) = pipe().expect("a pipe should open");
    drop(reader);
    Command::new(env!("CARGO_BIN_EXE_quickening"))
        .args(args)
        .stdout(Stdio::from(writer))
        .stderr(Stdio::piped())
        .output()
        .expect("quickening should run")
}

#[test]
fn help_exits_cleanly_when_its_reader_has_gone() {
    let output = run_with_closed_stdout(&["--help"]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "status {:?}, stderr: {stderr}",
        output.status
    );
    assert!(!stderr.contains("panicked"), "{stderr}");
}

#[test]
fn new_writes_everything_and_exits_cleanly_when_its_reader_has_gone() {
    let root = std::env::temp_dir().join(format!("quickening-closed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let into = root.to_str().expect("a UTF-8 temporary path");
    let output = run_with_closed_stdout(&["new", "sample", "--into", into, "--no-vcs"]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "status {:?}, stderr: {stderr}",
        output.status
    );
    assert!(!stderr.contains("panicked"), "{stderr}");
    assert!(
        root.join("AGENTS.md").is_file(),
        "the project is written before anything prints"
    );
    std::fs::remove_dir_all(&root).expect("the temporary project should be removable");
}
