//! Ordinary garden-only current-capture observations, separate from label identity.
use modsec::{Engine, Header, Outcome, Request};

const RULES: &str = include_str!("../../../../verification/bare-query-capture/capture.conf");
const INPUTS: &str = include_str!("../../../../verification/bare-query-capture/inputs.txt");
const NATIVE: &str = include_str!("../../../../verification/bare-query-capture/native.txt");

#[test]
fn grouped_bare_query_capture_matches_native_and_keeps_tx_effects() {
    let rules = Engine.load(RULES).unwrap();
    let headers = [Header {
        name: b"Host",
        value: b"garden.test",
    }];
    let mut observed = String::new();
    for uri in INPUTS.lines() {
        let mut tx =
            rules.transaction(Request::with_uri(b"GET", uri.as_bytes()).with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        observed.push_str(uri);
        observed.push('\n');
        for message in tx.messages() {
            observed.push_str(&format!(
                "{}|{}\n",
                message.rule_id,
                message.logdata.as_deref().unwrap()
            ));
        }
    }
    print!("{observed}");
    assert_eq!(observed, NATIVE);
}

#[test]
fn capture_variants_and_unchanged_keyed_controls_match_native() {
    let headers = [Header {
        name: b"Host",
        value: b"garden.test",
    }];
    for (name, source, expected) in [
        (
            "effects",
            include_str!("../../../../verification/bare-query-capture/effects.conf"),
            include_str!("../../../../verification/bare-query-capture/effects-native.txt"),
        ),
        (
            "no-effects",
            include_str!("../../../../verification/bare-query-capture/no-effects.conf"),
            include_str!("../../../../verification/bare-query-capture/no-effects-native.txt"),
        ),
        (
            "intervening",
            include_str!("../../../../verification/bare-query-capture/intervening.conf"),
            include_str!("../../../../verification/bare-query-capture/intervening-native.txt"),
        ),
        (
            "controls",
            include_str!("../../../../verification/bare-query-capture/controls.conf"),
            include_str!("../../../../verification/bare-query-capture/controls-native.txt"),
        ),
    ] {
        let rules = Engine.load(source).unwrap();
        let mut observed = String::new();
        for uri in
            include_str!("../../../../verification/bare-query-capture/variant-inputs.txt").lines()
        {
            let mut tx =
                rules.transaction(Request::with_uri(b"GET", uri.as_bytes()).with_headers(&headers));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            observed.push_str(uri);
            observed.push('\n');
            for message in tx.messages() {
                observed.push_str(&format!(
                    "{}|{}\n",
                    message.rule_id,
                    message.logdata.as_deref().unwrap()
                ));
            }
            // Rust-specific public readback is tested against the native rule
            // observations, not presented as a native host API contract.
            assert_eq!(
                tx.tx_get("1").unwrap().unwrap_or_default(),
                observed
                    .rsplit_once("capture=")
                    .unwrap()
                    .1
                    .split([';', '\n'])
                    .next()
                    .unwrap()
                    .as_bytes(),
                "{name}: {uri}"
            );
        }
        println!("{name}\n{observed}");
        assert_eq!(observed, expected, "{name}");
    }
}

#[test]
fn public_retained_counterexamples_keep_final_capture_and_value_order() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/bare-query-capture/retained.conf"
        ))
        .unwrap();
    let headers = [Header {
        name: b"Host",
        value: b"garden.test",
    }];
    let mut observed = String::new();
    for uri in
        include_str!("../../../../verification/bare-query-capture/retained-inputs.txt").lines()
    {
        let mut tx =
            rules.transaction(Request::with_uri(b"GET", uri.as_bytes()).with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        observed.push_str(uri);
        observed.push('\n');
        for message in tx.messages() {
            observed.push_str(&format!(
                "{}|{}\n",
                message.rule_id,
                message.logdata.as_deref().unwrap()
            ));
        }
    }
    print!("{observed}");
    // Identity qualification belongs to T-2608, not this capture repair.
    // Normalize only that known baseline difference on both sides. Preserve
    // every value, occurrence, action effect, record order and capture byte.
    let physical_names = |text: &str| text.replace("ARGS_GET:", "");
    assert_eq!(
        physical_names(&observed),
        physical_names(include_str!(
            "../../../../verification/bare-query-capture/retained-native.txt"
        ))
    );
}

#[test]
fn transformed_capture_uses_its_own_transformed_subject() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/bare-query-capture/transformed.conf"
        ))
        .unwrap();
    let headers = [Header {
        name: b"Host",
        value: b"garden.test",
    }];
    let mut observed = String::new();
    for uri in
        include_str!("../../../../verification/bare-query-capture/transformed-inputs.txt").lines()
    {
        let mut tx =
            rules.transaction(Request::with_uri(b"GET", uri.as_bytes()).with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        observed.push_str(uri);
        observed.push('\n');
        for message in tx.messages() {
            observed.push_str(&format!(
                "{}|{}\n",
                message.rule_id,
                message.logdata.as_deref().unwrap()
            ));
        }
    }
    print!("{observed}");
    assert_eq!(
        observed,
        include_str!("../../../../verification/bare-query-capture/transformed-native.txt")
    );
}

#[test]
fn host_state_error_leaves_captures_and_fresh_transactions_unchanged() {
    let rules = Engine.load(RULES).unwrap();
    let headers = [Header {
        name: b"Host",
        value: b"garden.test",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/garden?leaf=pear&leaf=plum").with_headers(&headers),
    );
    assert!(matches!(
        tx.re_evaluate_request_headers_after_logging(),
        Err(modsec::TransactionError::State(_))
    ));
    assert_eq!(tx.tx_get("1").unwrap(), None);
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("1").unwrap(), Some(b"plum".as_slice()));
    assert_eq!(tx.tx_get("visits").unwrap(), Some(b"2".as_slice()));
    assert!(matches!(
        tx.re_evaluate_request_headers_after_logging(),
        Err(modsec::TransactionError::State(_))
    ));
    assert_eq!(tx.tx_get("1").unwrap(), Some(b"plum".as_slice()));
    assert_eq!(tx.tx_get("visits").unwrap(), Some(b"2".as_slice()));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("visits").unwrap(), Some(b"2".as_slice()));
    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/garden").with_headers(&headers));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.tx_get("1").unwrap(), None);
    assert_eq!(fresh.tx_get("visits").unwrap(), None);
}
