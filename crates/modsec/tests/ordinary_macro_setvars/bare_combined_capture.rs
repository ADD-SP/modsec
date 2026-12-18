//! Query-only combined capture regressions using inert garden transactions.
use modsec::{Engine, Header, Outcome, Request};

#[test]
fn ordinary_combined_capture_matches_released_observations() {
    let headers = [Header {
        name: b"Host",
        value: b"garden.test",
    }];
    for (name, source, expected) in [
        (
            "effects",
            include_str!("../../../../verification/bare-combined-capture/effects.conf"),
            include_str!("../../../../verification/bare-combined-capture/effects-native.txt"),
        ),
        (
            "no-effects",
            include_str!("../../../../verification/bare-combined-capture/no-effects.conf"),
            include_str!("../../../../verification/bare-combined-capture/no-effects-native.txt"),
        ),
        (
            "carry",
            include_str!("../../../../verification/bare-combined-capture/carry.conf"),
            include_str!("../../../../verification/bare-combined-capture/carry-native.txt"),
        ),
        (
            "adjacent",
            include_str!("../../../../verification/bare-combined-capture/adjacent.conf"),
            include_str!("../../../../verification/bare-combined-capture/adjacent-native.txt"),
        ),
    ] {
        let rules = Engine.load(source).unwrap();
        let mut observed = String::new();
        for uri in include_str!("../../../../verification/bare-combined-capture/inputs.txt").lines()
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
            let final_capture = observed
                .rsplit_once("capture=")
                .unwrap()
                .1
                .split([';', '\n'])
                .next()
                .unwrap();
            assert_eq!(
                tx.tx_get("1").unwrap().unwrap_or_default(),
                final_capture.as_bytes(),
                "{name}: {uri}"
            );
        }
        println!("{name}\n{observed}");
        assert_eq!(observed, expected, "{name}");
    }
}

#[test]
fn combined_capture_host_state_and_fresh_transaction_controls() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/bare-combined-capture/effects.conf"
        ))
        .unwrap();
    let headers = [Header {
        name: b"Host",
        value: b"garden.test",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/garden?leaf=pear&stem=plum&leaf=apple").with_headers(&headers),
    );
    assert!(matches!(
        tx.re_evaluate_request_headers_after_logging(),
        Err(modsec::TransactionError::State(_))
    ));
    assert_eq!(tx.tx_get("1").unwrap(), None);
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("1").unwrap(), Some(b"plum".as_slice()));
    assert_eq!(tx.tx_get("visits").unwrap(), Some(b"3".as_slice()));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("visits").unwrap(), Some(b"3".as_slice()));
    assert!(matches!(
        tx.re_evaluate_request_headers_after_logging(),
        Err(modsec::TransactionError::State(_))
    ));
    assert_eq!(tx.tx_get("1").unwrap(), Some(b"plum".as_slice()));
    let mut fresh = rules.transaction(
        Request::with_uri(b"GET", b"/garden?leaf=moss&stem=fern").with_headers(&headers),
    );
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.tx_get("1").unwrap(), None);
    assert_eq!(fresh.tx_get("visits").unwrap(), None);
}

#[test]
fn transformed_combined_capture_survives_phase_two_readback() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/bare-combined-capture/readback.conf"
        ))
        .unwrap();
    let headers = [Header {
        name: b"Host",
        value: b"garden.test",
    }];
    let mut observed = String::new();
    for uri in
        include_str!("../../../../verification/bare-combined-capture/readback-inputs.txt").lines()
    {
        let mut tx =
            rules.transaction(Request::with_uri(b"GET", uri.as_bytes()).with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let capture = tx.tx_get("1").unwrap().unwrap().to_vec();
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("1").unwrap(), Some(capture.as_slice()));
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
        include_str!("../../../../verification/bare-combined-capture/readback-native.txt")
    );
}
