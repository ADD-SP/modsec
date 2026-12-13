use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(
        std::env::var("CARGO_BIN_EXE_modsec-rule-generator")
            .expect("Cargo supplies test binary path"),
    )
    .args(args)
    .output()
    .expect("test binary should start")
}

#[test]
fn invalid_arguments_exit_two_without_partial_stdout() {
    for args in [
        vec![],
        vec!["1"],
        vec!["1", "1", "0", "extra"],
        vec!["nope", "1"],
        vec!["1", "nope"],
        vec!["1", "1", "nope"],
    ] {
        let output = run(&args);
        assert_eq!(output.status.code(), Some(2), "args: {args:?}");
        assert!(output.stdout.is_empty(), "args: {args:?}");
        assert!(!output.stderr.is_empty(), "args: {args:?}");
    }
}

#[test]
fn zero_count_succeeds_silently_and_batches_reproduce() {
    let empty = run(&["1", "0"]);
    assert!(empty.status.success());
    assert!(empty.stdout.is_empty());
    let first = run(&["42", "3", "2"]);
    let second = run(&["42", "3", "2"]);
    assert!(first.status.success());
    assert_eq!(first.stdout, second.stdout);
    assert_eq!(
        String::from_utf8_lossy(&first.stdout)
            .matches("=== CASE ")
            .count(),
        3
    );
}
