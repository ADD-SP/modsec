use std::process::Command;

fn quartz(args: &[&str]) -> std::process::Output {
    Command::new(
        std::env::var("CARGO_BIN_EXE_quartz-seclang-generator").expect("Cargo sets binary path"),
    )
    .args(args)
    .output()
    .expect("built Quartz executable should run")
}

#[test]
fn help_and_argument_errors_are_reported_without_records() {
    let help = quartz(&["--help"]);
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("offline deterministic M1"));
    assert!(help.stderr.is_empty());

    for args in [
        &["0", "1", "0"][..],
        &["not-a-seed", "1", "0"][..],
        &["1", "1"][..],
    ] {
        let failed = quartz(args);
        assert_eq!(failed.status.code(), Some(2));
        assert!(failed.stdout.is_empty());
        assert!(!failed.stderr.is_empty());
    }
}

#[test]
fn cli_emits_complete_m1_records_and_parameter_summary() {
    let run = quartz(&["17", "2", "1"]);
    assert!(run.status.success());
    let records = String::from_utf8(run.stdout).expect("M1 output is ASCII");
    let lines: Vec<_> = records.lines().collect();
    assert_eq!(lines.len(), 3);
    for line in &lines {
        let (rule_hex, methods) = line.split_once('\t').expect("record has TAB");
        assert!(!rule_hex.is_empty());
        assert!(
            rule_hex
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        );
        if methods.is_empty() {
            let decoded = decode_hex(rule_hex);
            let rule = String::from_utf8(decoded).expect("generated rule is ASCII");
            assert!(rule.contains("status:abc") || rule.contains("status:-1"));
        } else {
            let methods: Vec<_> = methods.split(',').collect();
            assert_eq!(methods.len(), 2);
            assert!(methods.iter().all(|method| {
                !method.is_empty()
                    && method
                        .bytes()
                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            }));
        }
    }
    let summary = String::from_utf8_lossy(&run.stderr);
    assert!(summary.contains("profile=bootstrap-m1"));
    assert!(summary.contains("seed=17 valid=2 rejection_only=1 records=3 duplicates=0"));
}

fn decode_hex(s: &str) -> Vec<u8> {
    s.as_bytes()
        .chunks(2)
        .map(|pair| {
            assert_eq!(pair.len(), 2, "hex output must have even length");
            let digit = |b: u8| match b {
                b'0'..=b'9' => b - b'0',
                b'a'..=b'f' => b - b'a' + 10,
                _ => panic!("hex output must use lowercase digits"),
            };
            digit(pair[0]) * 16 + digit(pair[1])
        })
        .collect()
}
