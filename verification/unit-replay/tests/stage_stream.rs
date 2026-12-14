use std::io::Write;
use std::process::{Command, Stdio};

fn run(input: &str) -> std::process::Output {
    let binary = std::env::var_os("CARGO_BIN_EXE_modsec-unit-replay")
        .or_else(|| std::env::var_os("CARGO_BIN_EXE_modsec_unit_replay"))
        .expect("Cargo supplies the stage-bridge binary path");
    let mut child = Command::new(binary)
        .arg("--stage")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("stage bridge starts");
    child
        .stdin
        .take()
        .expect("stdin exists")
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().expect("stage bridge exits")
}

const RULES_FRAME: &str = "RULES\t53656352756c65456e67696e65204f6e0a53656352756c6520524551554553545f555249202240636f6e7461696e73202f667275697422202269643a37333031312c70686173653a312c70617373220a53656352756c6520524551554553545f484541444552533a582d4c6162656c202240737472657120636f6c6f7222202269643a37333031322c70686173653a312c70617373220a53656352756c6520524551554553545f424f44592022407374726571207065617222202269643a37333031332c70686173653a322c70617373220a\n";

#[test]
fn stage_bridge_known_answers_preserve_stage_results_and_isolation() {
    let positive = format!(
        "{RULES_FRAME}STAGE\tfruit\t474554\t2f66727569743f713d31\t485454502f312e31\nHEADER\tfruit\t582d4c6162656c\t\nHEADER\tfruit\t582d4c6162656c\t636f6c6f72\nBODY\tfruit\t70656172\n"
    );
    let output = run(&positive);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("LOAD\tok\t1"));
    assert!(
        stdout.contains("STAGE\tfruit\tHEADERS\tContinue\t73011,73012"),
        "{stdout}"
    );
    assert!(
        stdout.contains("STAGE\tfruit\tBODY\tContinue\t73011,73012,73013"),
        "{stdout}"
    );

    let cases = [
        (
            "STAGE\tnegative\t474554\t2f766567657461626c65\t\nHEADER\tnegative\t582d4c6162656c\t6672756974\nBODY\tnegative\t6170706c65\n",
            "STAGE\tnegative\tBODY\tContinue\t",
        ),
        (
            "STAGE\tisolated\t474554\t2f706c61696e\t\nHEADER\tisolated\t582d4c6162656c\t636f6c6f72\n",
            "STAGE\tisolated\tHEADERS\tContinue\t73012",
        ),
        (
            "STAGE\tincomplete\t474554\t\t\n",
            "STAGE\tincomplete\tHEADERS\tContinue\t",
        ),
    ];
    for (frame, expected) in cases {
        let output = run(&format!("{RULES_FRAME}{frame}"));
        assert!(output.status.success());
        assert!(String::from_utf8(output.stdout).unwrap().contains(expected));
    }
}

#[test]
fn malformed_and_incomplete_frames_are_terminal_failures_not_partial_success() {
    for bad in [
        "STAGE\tbad\t4z\t2f\t\n",
        "STAGE\tgood\t474554\t2f\t\nHEADER\tgood\t582d58\t4z\n",
        "HEADER\tnone\t582d58\t76\n",
        "STAGE\tgood\t474554\t2f\t\nUNKNOWN\tx\n",
    ] {
        let output = run(&format!("{RULES_FRAME}STAGE\tqueued\t474554\t2f\t\n{bad}"));
        assert!(!output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(
            stdout.contains("FRAME\terror") || stdout.contains("STAGE\tbad\terror"),
            "{stdout}"
        );
        assert!(
            !stdout.contains("STAGE\tqueued\tHEADERS"),
            "partial transaction ran: {stdout}"
        );
    }
    let no_rules = run("STAGE\tx\t474554\t2f\t\n");
    assert!(!no_rules.status.success());
    assert!(
        String::from_utf8(no_rules.stdout)
            .unwrap()
            .contains("rules_frame_missing")
    );
}
