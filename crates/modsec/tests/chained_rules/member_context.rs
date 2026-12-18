#[path = "../../examples/chain_member_context/client.rs"]
mod client;

use std::collections::BTreeMap;
use std::fmt::Write;

const INPUTS: &str = include_str!(
    "../../../../verification/gaps/CHAIN-QUERY-MULTIMATCH-001/member-context/inputs.txt"
);
const BOUNDARIES: &str = include_str!(
    "../../../../verification/gaps/CHAIN-QUERY-MULTIMATCH-001/member-context/boundaries.txt"
);

fn blocks(text: &str) -> BTreeMap<&str, &str> {
    text.split("case|")
        .skip(1)
        .map(|block| block.split_once('\n').unwrap())
        .collect()
}

fn expected_host(native: &str) -> String {
    let mut host = String::new();
    let mut transactions = 0;
    for transaction in native.split("transaction|").skip(1) {
        transactions += 1;
        let uri = transaction.lines().next().unwrap();
        let readback = transaction
            .lines()
            .find_map(|line| line.strip_prefix("retained|274802|readback|"))
            .unwrap();
        for field in readback.split(';') {
            let (key, value) = field.split_once('=').unwrap();
            let key = if key == "capture" { "1" } else { key };
            writeln!(host, "tx|{uri}|{key}|{value}").unwrap();
        }
    }
    assert_eq!(transactions, 8);
    host
}

fn compare(position: &str, boundary: bool) {
    let sources = blocks(if boundary { BOUNDARIES } else { INPUTS });
    for (observer, transcript) in [
        (
            false,
            include_str!(
                "../../../../verification/gaps/CHAIN-QUERY-MULTIMATCH-001/member-context/none-native.out"
            ),
        ),
        (
            true,
            include_str!(
                "../../../../verification/gaps/CHAIN-QUERY-MULTIMATCH-001/member-context/observer-native.out"
            ),
        ),
    ] {
        let native = blocks(transcript);
        let mut count = 0;
        for (name, source) in &sources {
            if !name.starts_with(position) {
                continue;
            }
            count += 1;
            let expected = native[name];
            let (actual, host) = client::observe(source, observer).unwrap();
            assert_eq!(actual, expected, "{name}: callback={observer}");
            // Native readback is a later rule's public macro expansion, not a
            // private collection inspection. Require Rust's host view as well.
            assert_eq!(host, expected_host(expected), "{name}: host TX");
        }
        assert_eq!(count, if boundary { 4 } else { 40 });
    }
}

#[test]
fn starter_member_metadata_and_log_controls() {
    compare("starter-", false);
}

#[test]
fn interior_member_metadata_and_log_controls() {
    compare("interior-", false);
}

#[test]
fn terminal_member_metadata_and_log_controls() {
    compare("terminal-", false);
}

#[test]
fn independent_fields_and_explicit_empty_inheritance() {
    for position in ["starter-", "interior-", "terminal-"] {
        compare(position, true);
    }
}

#[test]
fn invalid_multimatch_argument_is_still_rejected_with_member_metadata() {
    let sources = blocks(INPUTS);
    let source = sources["interior-all-lower-log"];
    assert!(
        modsec::Engine
            .load(&source.replace("multiMatch,", "multiMatch:orchid,"))
            .is_err()
    );
}

#[test]
fn explicit_empty_member_message_is_rejected_before_transactions() {
    let rejected = blocks(include_str!(
        "../../../../verification/gaps/CHAIN-QUERY-MULTIMATCH-001/member-context/rejected.txt"
    ));
    assert_eq!(rejected.len(), 3);
    for (name, source) in rejected {
        assert!(modsec::Engine.load(source).is_err(), "{name}");
    }
}
