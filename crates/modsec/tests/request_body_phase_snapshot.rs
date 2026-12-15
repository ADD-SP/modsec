use modsec::{Engine, Header, Outcome, Request};

fn request(body: Option<&'static [u8]>) -> Request<'static> {
    let mut request = Request::new("POST").with_headers(&[Header {
        name: b"Content-Type",
        value: b"text/plain",
    }]);
    if let Some(body) = body {
        request = request.with_request_body(body);
    }
    request
}

#[test]
fn phase_one_snapshot_is_empty_and_phase_two_uses_body() {
    for body in [None, Some(&b""[..]), Some(&b"apple"[..])] {
        let rules = Engine
            .load("SecRuleEngine On\nSecRule REQUEST_BODY \"@streq apple\" \"id:971001,phase:1,deny,status:451\"\n")
            .unwrap();
        let mut tx = rules.transaction(request(body));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.request_body(), body);

        let rules = Engine
            .load("SecRuleEngine On\nSecRule REQUEST_BODY \"@streq apple\" \"id:971002,phase:2,deny,status:452\"\n")
            .unwrap();
        let mut tx = rules.transaction(request(body));
        tx.process_request_headers().unwrap();
        let expected = if body == Some(&b"apple"[..]) {
            Outcome::Deny {
                status: 452,
                rule_id: 971002,
            }
        } else {
            Outcome::Continue
        };
        assert_eq!(tx.process_request_body().unwrap(), expected);
        assert_eq!(tx.request_body(), body);
    }
}

#[test]
fn phase_one_body_length_empty_scalar_is_distinct_from_missing_member() {
    // Native v3.0.17's ordinary scalar has one empty candidate in phase 1.
    // Numeric comparison consumes that candidate as zero, while string
    // comparison sees the empty bytes; neither rule should observe the future
    // borrowed body. A missing collection member remains no candidate.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_BODY_LENGTH \"@eq 0\" \"id:971004,phase:1,deny,status:454\"\n",
            "SecRule REQUEST_BODY_LENGTH \"@eq 5\" \"id:971005,phase:1,deny,status:455\"\n",
            "SecRule REQUEST_HEADERS:X-Missing \"@eq 0\" \"id:971006,phase:1,deny,status:456\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(request(Some(b"apple")));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 454,
            rule_id: 971004
        }
    );
    assert_eq!(tx.request_body(), Some(b"apple".as_slice()));

    let missing = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:X-Missing \"@eq 0\" \"id:971006,phase:1,deny,status:456\"\n",
        ))
        .unwrap();
    let mut missing_tx = missing.transaction(request(Some(b"apple")));
    assert_eq!(
        missing_tx.process_request_headers().unwrap(),
        Outcome::Continue
    );
}

#[test]
fn process_partial_rule_view_is_bounded_and_persists_to_later_phases() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecRequestBodyAccess On\nSecRequestBodyLimit 4\n",
            "SecRequestBodyLimitAction ProcessPartial\n",
            "SecRule REQUEST_BODY \"@streq appl\" \"id:971003,phase:3,deny,status:453\"\n",
        ))
        .unwrap();
    let original = b"apple";
    let mut tx = rules.transaction(request(Some(original)));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 453,
            rule_id: 971003
        }
    );
    assert_eq!(tx.request_body(), Some(original.as_slice()));
}

#[test]
fn later_phase_snapshots_match_the_recorded_native_public_api_matrix() {
    // Paired with verification/gaps/evidence/T971-native-request-body-phase-evidence.tar.gz.
    // Sample each stage into TX so later processing cannot hide the earlier view.
    for (label, body, limit, expected_body, expected_len) in [
        ("absent", None, 1024, b"".as_slice(), b"".as_slice()),
        (
            "empty",
            Some(b"".as_slice()),
            1024,
            b"".as_slice(),
            b"".as_slice(),
        ),
        (
            "apple",
            Some(b"apple".as_slice()),
            1024,
            b"apple".as_slice(),
            b"5".as_slice(),
        ),
        (
            "apple-partial",
            Some(b"apple".as_slice()),
            4,
            b"appl".as_slice(),
            b"4".as_slice(),
        ),
    ] {
        let mut source = format!(
            "SecRuleEngine On\nSecRequestBodyAccess On\nSecRequestBodyLimit {limit}\nSecRequestBodyLimitAction ProcessPartial\n"
        );
        for phase in 1..=5 {
            source.push_str(&format!(
                "SecRule REQUEST_METHOD \"@unconditionalMatch\" \"id:{},phase:{phase},pass,setvar:TX.macro_b{phase}=%{{REQUEST_BODY}}\"\n",
                971130 + phase
            ));
            source.push_str(&format!(
                "SecRule REQUEST_BODY \"@unconditionalMatch\" \"id:{},phase:{phase},pass,setvar:TX.b{phase}=%{{MATCHED_VAR}},setvar:TX.direct_b{phase}=%{{MATCHED_VAR}}\"\n",
                971110 + phase
            ));
            source.push_str(&format!(
                "SecRule REQUEST_BODY_LENGTH \"@unconditionalMatch\" \"id:{},phase:{phase},pass,setvar:TX.l{phase}=%{{MATCHED_VAR}},setvar:TX.direct_l{phase}=%{{MATCHED_VAR}}\"\n",
                971120 + phase
            ));
        }
        let rules = Engine
            .load(&source)
            .unwrap_or_else(|e| panic!("{label}: {e}"));
        let mut tx = rules.transaction(request(body));
        let rust_length = if expected_len.is_empty() {
            b"0".as_slice()
        } else {
            expected_len
        };
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Continue,
            "{label}"
        );
        assert_eq!(
            tx.tx_get("TX.b1").unwrap(),
            Some(b"".as_slice()),
            "{label} phase1 body"
        );
        assert_eq!(
            tx.tx_get("TX.l1").unwrap(),
            Some(b"".as_slice()),
            "{label} phase-one empty length snapshot"
        );
        assert_eq!(
            tx.tx_get("TX.direct_b1").unwrap(),
            Some(b"".as_slice()),
            "{label} direct empty selector"
        );
        assert_eq!(
            tx.tx_get("TX.direct_l1").unwrap(),
            Some(b"".as_slice()),
            "{label} direct empty length selector"
        );
        assert_eq!(
            tx.tx_get("TX.macro_b1").unwrap(),
            Some(b"".as_slice()),
            "{label} phase1 macro"
        );
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Continue,
            "{label}"
        );
        for (key, expected) in [
            ("TX.b2", expected_body),
            ("TX.l2", rust_length),
            ("TX.direct_b2", expected_body),
            ("TX.direct_l2", rust_length),
            ("TX.macro_b2", expected_body),
        ] {
            let actual = tx.tx_get(key).unwrap();
            assert_eq!(actual, Some(expected), "{label} {key}");
        }
        assert_eq!(
            tx.process_response_headers().unwrap(),
            Outcome::Continue,
            "{label}"
        );
        assert_eq!(
            tx.process_response_body().unwrap(),
            Outcome::Continue,
            "{label}"
        );
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue, "{label}");
        for phase in 1..=5 {
            // This public Request fixture has no response body, so phase 4 is not runnable.
            if phase == 4 {
                continue;
            }
            for (key, expected) in [
                (
                    format!("TX.b{phase}"),
                    if phase == 1 {
                        b"".as_slice()
                    } else {
                        expected_body
                    },
                ),
                (
                    format!("TX.l{phase}"),
                    if phase == 1 {
                        b"".as_slice()
                    } else {
                        rust_length
                    },
                ),
                (
                    format!("TX.direct_b{phase}"),
                    if phase == 1 {
                        b"".as_slice()
                    } else {
                        expected_body
                    },
                ),
                (
                    format!("TX.direct_l{phase}"),
                    if phase == 1 {
                        b"".as_slice()
                    } else {
                        rust_length
                    },
                ),
                (
                    format!("TX.macro_b{phase}"),
                    if phase == 1 {
                        b"".as_slice()
                    } else {
                        expected_body
                    },
                ),
            ] {
                let actual = tx.tx_get(&key).unwrap();
                assert_eq!(actual, Some(expected), "{label} retained {key}");
            }
        }
        assert_eq!(
            tx.request_body(),
            body,
            "{label} caller-owned input remains unchanged"
        );
    }
}
