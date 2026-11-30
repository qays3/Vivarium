use std::process::Command;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_vivarium")
}

#[test]
fn explain_prints_a_known_exit_code() {
    let out = Command::new(binary()).args(["--explain", "6"]).output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("isolation"));
}

#[test]
fn two_action_flags_fail_with_usage() {
    let out = Command::new(binary()).args(["--doctor", "--list-labs"]).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn manual_lists_topics() {
    let out = Command::new(binary()).args(["--man", "list"]).output().unwrap();
    assert!(String::from_utf8_lossy(&out.stdout).contains("quickstart"));
}
