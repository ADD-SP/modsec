// Synthetic ordinary controls only: independent of the held official UNIT rows.
// The --stage worker uses public Engine/Transaction APIs, unlike the component
// worker's public Regex::captures_iter route. Thus this reaches captures_global.
use super::run;

fn stream(rules: &str, transactions: &[(&str, &str)]) -> String {
    let hex = |value: &str| {
        value
            .bytes()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    let mut input = format!("RULES\t{}\n", hex(rules));
    for (id, uri) in transactions {
        input.push_str(&format!("STAGE\t{id}\t474554\t{}\t\n", hex(uri)));
    }
    input
}

#[test]
fn ordinary_global_capture_slots_reuse_and_fresh_transactions() {
    let rules = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_URI \"@rxGlobal (pear|plum)\" \"id:73601,phase:1,pass,capture\"\n",
        "SecRule TX:0 \"@streq pear\" \"id:73602,phase:1,pass\"\n",
        "SecRule TX:1 \"@streq pear\" \"id:73603,phase:1,pass\"\n",
        "SecRule TX:2 \"@streq plum\" \"id:73604,phase:1,pass\"\n",
        "SecRule TX:3 \"@streq plum\" \"id:73605,phase:1,pass\"\n",
    );
    let input = stream(
        rules,
        &[
            ("first", "/pear/plum"),
            ("negative", "/apple"),
            ("boundary", ""),
            ("repeat", "/pear/plum"),
        ],
    );
    let output = run(&input);
    let stdout = String::from_utf8(output.stdout).unwrap();
    println!("request:\n{input}response:\n{stdout}");
    assert!(output.status.success(), "{stdout}");
    assert!(output.stderr.is_empty());
    assert!(stdout.starts_with("LOAD\tok\t1\n"), "{stdout}");
    for id in ["first", "repeat"] {
        assert!(
            stdout.contains(&format!(
                "STAGE\t{id}\tHEADERS\tContinue\t73601,73602,73603,73604,73605\n"
            )),
            "{stdout}"
        );
    }
    for id in ["negative", "boundary"] {
        assert!(
            stdout.contains(&format!("STAGE\t{id}\tHEADERS\tContinue\t\n")),
            "{stdout}"
        );
    }
}

#[test]
fn ordinary_global_invalid_pattern_is_load_error_not_observation() {
    let input = stream(
        "SecRuleEngine On\nSecRule REQUEST_URI \"@rxGlobal (\" \"id:73606,phase:1,pass,capture\"\n",
        &[("queued", "/pear")],
    );
    let output = run(&input);
    let stdout = String::from_utf8(output.stdout).unwrap();
    println!("request:\n{input}response:\n{stdout}");
    assert!(!output.status.success(), "{stdout}");
    assert!(stdout.starts_with("LOAD\terror\t"), "{stdout}");
    assert!(!stdout.contains("STAGE\tqueued\tHEADERS"), "{stdout}");
}
