use modsec::{Engine, Outcome, Request};

#[test]
fn outbound_data_error_tracks_limits_and_is_transaction_local() {
    let rules = Engine.load("SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecResponseBodyLimit 3\nSecResponseBodyLimitAction ProcessPartial\nSecRule OUTBOUND_DATA_ERROR \"@streq 1\" \"id:99003,phase:4,pass,msg:'OVER'\"\nSecRule OUTBOUND_DATA_ERROR \"@streq 0\" \"id:99004,phase:4,pass,msg:'OK'\"\n").unwrap();
    let headers = [modsec::Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    for (body, expected) in [(b"abc".as_slice(), b"0".as_slice()), (b"abcd", b"1")] {
        let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
        tx.process_response_headers().unwrap();
        tx.submit_response_body(body).unwrap();
        tx.process_response_body().unwrap();
        assert_eq!(
            tx.readback(b"OUTBOUND_DATA_ERROR").unwrap().unwrap()[0].bytes,
            expected
        );
    }
    let mut fresh = rules.transaction(Request::new("GET").with_response_headers(&headers));
    fresh.process_response_headers().unwrap();
    fresh.submit_response_body(b"abc").unwrap();
    fresh.process_response_body().unwrap();
    assert_eq!(
        fresh.readback(b"OUTBOUND_DATA_ERROR").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"0"
    );
}

#[test]
fn submitted_ineligible_response_does_not_become_outbound_data_error_in_phase_four() {
    let rules = Engine
        .load("SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecResponseBodyLimit 3\nSecResponseBodyLimitAction ProcessPartial\nSecRule OUTBOUND_DATA_ERROR \"@streq 1\" \"id:99005,phase:4,deny,status:418\"\n")
        .unwrap();
    let headers = [modsec::Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    tx.process_response_headers().unwrap();
    tx.submit_response_body(b"oversized").unwrap();
    assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.readback(b"OUTBOUND_DATA_ERROR").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"0"
    );
}

fn rules(action: &str) -> modsec::RuleSet {
    Engine.load(&format!("SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecResponseBodyLimit 3\nSecResponseBodyLimitAction {action}\nSecRule RESPONSE_BODY \"@contains d\" \"id:99001,phase:4,deny,status:418\"\n")).unwrap()
}

#[test]
fn partial_inspects_only_limited_prefix_and_transactions_are_independent() {
    let rules = rules("ProcessPartial");
    let mut limited = rules.transaction(
        Request::new("GET")
            .with_response_headers(&[modsec::Header {
                name: b"Content-Type",
                value: b"text/plain",
            }])
            .with_response_body(b"abcd"),
    );
    assert_eq!(limited.process_response_body().unwrap(), Outcome::Continue);
    let mut independent = rules.transaction(
        Request::new("GET")
            .with_response_headers(&[modsec::Header {
                name: b"Content-Type",
                value: b"text/plain",
            }])
            .with_response_body(b"dabc"),
    );
    assert_eq!(
        independent.process_response_body().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 99001
        }
    );
}

#[test]
fn reject_boundary_and_media_gating() {
    let rules = rules("Reject");
    let mut oversized = rules.transaction(
        Request::new("GET")
            .with_response_headers(&[modsec::Header {
                name: b"Content-Type",
                value: b"text/plain",
            }])
            .with_response_body(b"abcd"),
    );
    assert_eq!(
        oversized.process_response_body().unwrap(),
        Outcome::ResponseBodyRejected { status: 403 }
    );
    let mut boundary = rules.transaction(
        Request::new("GET")
            .with_response_headers(&[modsec::Header {
                name: b"Content-Type",
                value: b"text/plain",
            }])
            .with_response_body(b"abc"),
    );
    assert_eq!(boundary.process_response_body().unwrap(), Outcome::Continue);
    let mut other = rules.transaction(
        Request::new("GET")
            .with_response_headers(&[modsec::Header {
                name: b"Content-Type",
                value: b"application/json",
            }])
            .with_response_body(b"abcd"),
    );
    assert_eq!(
        other.process_response_body().unwrap(),
        Outcome::ResponseBodyRejected { status: 403 }
    );
}

#[test]
fn reject_is_independent_of_inspection_access_and_mime_filter() {
    for config in [
        "SecResponseBodyAccess Off\n",
        "SecResponseBodyAccess On\nSecResponseBodyMimeType application/json\n",
    ] {
        let rules = Engine
            .load(&format!("SecRuleEngine On\n{config}SecResponseBodyLimit 3\nSecResponseBodyLimitAction Reject\n"))
            .unwrap();
        let mut tx = rules.transaction(
            Request::new("GET")
                .with_response_headers(&[modsec::Header {
                    name: b"Content-Type",
                    value: b"text/plain",
                }])
                .with_response_body(b"abcd"),
        );
        assert_eq!(
            tx.process_response_body().unwrap(),
            Outcome::ResponseBodyRejected { status: 403 }
        );
    }
}

#[test]
fn rejected_response_body_is_not_exposed_to_logging_phase() {
    let rules = Engine
        .load("SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyLimit 3\nSecResponseBodyLimitAction Reject\nSecRule RESPONSE_BODY \"@contains apple\" \"id:99002,phase:5,deny,status:419,msg:'fruit apple'\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET").with_response_body(b"apple"));
    assert_eq!(
        tx.process_response_body().unwrap(),
        Outcome::ResponseBodyRejected { status: 403 }
    );
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert!(tx.messages().is_empty());
}

#[test]
fn invalid_values_fail_loading() {
    for directive in [
        "SecResponseBodyLimit nope",
        "SecResponseBodyLimitAction Ignore",
    ] {
        assert!(
            Engine
                .load(&format!("SecResponseBodyAccess On\n{directive}\n"))
                .is_err()
        );
    }
}
