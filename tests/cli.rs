use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::tempdir;

#[test]
fn summarizes_code_counts_in_directory() {
    let dir = tempdir().unwrap();
    std::fs::write(dir.path().join("app.py"), "# comment\n\nprint('hi')\n").unwrap();

    Command::cargo_bin("cli-loc-counter")
        .unwrap()
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("Python").and(predicate::str::contains("Total")));
}
