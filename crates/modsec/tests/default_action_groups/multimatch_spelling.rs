use modsec::{Engine, Header, LoadErrorKind, Outcome, Request};

#[test]
fn multimatch_action_spellings_execute_header_transformation_rounds() {
    for spelling in ["multiMatch", "multimatch", "MULTIMATCH", "MuLtImAtCh"] {
        let source = format!(
            "SecRuleEngine On\n\
             SecAction \"id:281301,phase:1,pass,setvar:tx.rounds=0\"\n\
             SecRule REQUEST_HEADERS:X-Fruit|REQUEST_HEADERS:X-Other \"@contains ear\" \"id:281302,phase:1,pass,t:none,t:lowercase,t:removeWhitespace,{spelling},setvar:tx.rounds=+1\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        for (value, count) in [
            (b"Pear".as_slice(), b"2".as_slice()),
            (b"PEAR", b"1"),
            (b"P e a r", b"1"),
            (b"Plum", b"0"),
        ] {
            let headers = [Header {
                name: b"X-Fruit",
                value,
            }];
            let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.tx_get("rounds").unwrap(),
                Some(count),
                "{spelling}: {value:?}"
            );
        }
        let headers = [
            Header {
                name: b"X-Fruit",
                value: b"Pear",
            },
            Header {
                name: b"X-Other",
                value: b"Pear",
            },
        ];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.tx_get("rounds").unwrap(),
            Some(b"4".as_slice()),
            "{spelling}"
        );
        let mut fresh = rules.transaction(Request::new("GET"));
        assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(fresh.tx_get("rounds").unwrap(), Some(b"0".as_slice()));
    }
}

#[test]
fn multimatch_arguments_and_unsupported_conditions_still_reject() {
    for spelling in ["multiMatch", "multimatch", "MULTIMATCH", "MuLtImAtCh"] {
        let source =
            format!("SecRule REQUEST_METHOD \"@streq GET\" \"id:281303,phase:1,{spelling}:yes\"\n");
        assert_eq!(
            Engine.load(&source).unwrap_err().kind(),
            LoadErrorKind::Syntax
        );
        let source = format!("SecRule TX \"@contains pear\" \"id:281304,phase:1,{spelling}\"\n");
        assert!(Engine.load(&source).is_err());
    }
}

#[test]
fn original_collection_tx_six_executes_all_changed_header_rounds() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/ordinary-multimatch/evidence/original.conf"
        ))
        .unwrap();
    let headers = [
        Header {
            name: b"Cookie",
            value: b"PHPSESSID=rAAAAAAA2t5uvjq435r4q7ib3vtdjq120 - cookie I",
        },
        Header {
            name: b"Cookie2",
            value: b"PHPSESSID=rAAAAAAA2t5uvjq435r4q7ib3vtdjq120 - cookie II",
        },
    ];
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/test.pl?param1=   test   &param2=test2")
            .with_headers(&headers),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.tx_get("critical_anomaly_score").unwrap(),
        Some(b"5".as_slice())
    );
    assert_eq!(tx.tx_get("anomaly_score").unwrap(), Some(b"40".as_slice()));
}

#[test]
fn header_round_suppression_is_adjacent_and_per_physical_occurrence() {
    for selector in [
        "REQUEST_HEADERS",
        "REQUEST_HEADERS:X-Fruit",
        "REQUEST_HEADERS:/^X-Fruit$/",
    ] {
        // hexDecode returns to the original bytes: this is a new round, not
        // a duplicate of the earlier nonadjacent value. The last lowercase
        // leaves the bytes unchanged and must not execute another action.
        let source = format!(
            "SecAction \"id:281321,phase:1,pass,setvar:tx.rounds=0\"\nSecRule {selector} \"@unconditionalMatch\" \"id:281322,phase:1,pass,multimatch,t:none,t:hexEncode,t:hexDecode,t:lowercase,setvar:tx.rounds=+1\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let headers = [
            Header {
                name: b"X-Fruit",
                value: b"pear",
            },
            Header {
                name: b"X-Fruit",
                value: b"pear",
            },
        ];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.tx_get("rounds").unwrap(),
            Some(b"6".as_slice()),
            "{selector}"
        );
    }
}

#[test]
fn multimatch_rounds_compose_with_mode_controls_and_retained_audit_facts() {
    for mode in ["On", "DetectionOnly", "Off"] {
        let source = format!(
            "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts AHZ\n\
             SecAction \"id:281331,phase:1,pass,ctl:ruleEngine={mode},setvar:tx.rounds=0\"\n\
             SecRule REQUEST_HEADERS:X-Fruit \"@contains ear\" \"id:281332,phase:1,pass,mUlTiMaTcH,t:none,t:lowercase,t:removeWhitespace,setvar:tx.rounds=+1,msg:'fruit-round'\"\n\
             SecAction \"id:281333,phase:2,pass,setvar:tx.later=1\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let headers = [Header {
            name: b"X-Fruit",
            value: b"Pear",
        }];
        // A mode change to Off starts suppressing evaluation next phase;
        // it must not erase transformed rounds in the current phase.
        for _ in 0..2 {
            let mut tx = rules.transaction(
                Request::with_uri(b"GET", b"/fruit")
                    .with_protocol(b"HTTP/1.1")
                    .with_unique_id(b"round-audit")
                    .with_remote_addr(b"192.0.2.1")
                    .with_remote_port(b"1234")
                    .with_server_addr(b"192.0.2.2")
                    .with_server_port(b"80")
                    .with_response_status(200)
                    .with_headers(&headers),
            );
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.tx_get("rounds").unwrap(), Some(b"2".as_slice()));
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.tx_get("later").unwrap(),
                if mode == "Off" {
                    None
                } else {
                    Some(b"1".as_slice())
                }
            );
            assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
            let audit = tx
                .serialize_audit_text(modsec::AuditTextContext {
                    transaction_id: "round-audit",
                    boundary: "fruit",
                    timestamp: "20261218-120000",
                })
                .unwrap()
                .unwrap();
            assert!(
                audit
                    .windows(b"fruit-round".len())
                    .any(|w| w == b"fruit-round")
            );
        }
    }
}
