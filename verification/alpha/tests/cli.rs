use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(
        std::env::var("CARGO_BIN_EXE_alpha-generator").expect("Cargo provides binary path"),
    )
    .args(args)
    .output()
    .expect("run alpha-generator")
}

#[test]
fn rejects_missing_and_malformed_arguments() {
    for args in [
        &[][..],
        &["bad", "1"][..],
        &["1", "bad"][..],
        &["1", "1", "extra"][..],
    ] {
        let output = run(args);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("usage: alpha-generator"));
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn rejects_counts_above_limit() {
    let output = run(&["1", "1000001"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("one-million"));
}

#[test]
fn emits_requested_jsonl_records() {
    let output = run(&["42", "2"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    assert_eq!(stdout.lines().count(), 2);
    assert!(stdout.lines().all(|line| line.starts_with("{\"index\":")));
}
