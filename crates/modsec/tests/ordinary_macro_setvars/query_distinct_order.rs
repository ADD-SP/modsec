//! Ordinary public-API paired query dictionary-order regressions.
use modsec::{Engine, Header, Outcome, Request};

const INPUTS: &str = include_str!("../../../../verification/query-distinct-order/inputs.txt");

fn compare(source: &str, native: &str) {
    let rules = Engine.load(source).unwrap();
    let headers = [Header {
        name: b"Host",
        value: b"garden.test",
    }];
    let mut observed = String::new();
    for uri in INPUTS.lines() {
        let mut tx =
            rules.transaction(Request::with_uri(b"GET", uri.as_bytes()).with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        observed.push_str(uri);
        observed.push('\n');
        for message in tx.messages() {
            observed.push_str(&format!(
                "{}|{}\n",
                message.rule_id,
                message.logdata.as_deref().unwrap()
            ));
        }
        if source.contains("tx.saved") {
            // Later phase log and host readback must retain the same final pair.
            let last = tx.messages().last().unwrap().logdata.as_deref().unwrap();
            let saved = last.split('|').next().unwrap();
            assert_eq!(
                tx.tx_get("saved").unwrap().unwrap_or_default(),
                saved.as_bytes()
            );
            assert_eq!(
                tx.tx_get("1").unwrap().unwrap_or_default(),
                saved.as_bytes()
            );
        }
    }
    print!("{observed}");
    assert_eq!(observed, native);
}

#[test]
fn one_rule_distinct_names_and_fresh_permutations() {
    compare(
        include_str!("../../../../verification/query-distinct-order/reduction.conf"),
        include_str!("../../../../verification/query-distinct-order/reduction-native.txt"),
    );
}

#[test]
fn candidate_capture_effects_counts_and_later_readback() {
    compare(
        include_str!("../../../../verification/query-distinct-order/effects.conf"),
        include_str!("../../../../verification/query-distinct-order/effects-native.txt"),
    );
}

#[test]
fn malformed_rule_is_rejected_without_a_transaction() {
    assert!(Engine.load("SecRule ARGS_GET").is_err());
}
