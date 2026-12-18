use modsec::{Engine, Header, LoadErrorKind, Outcome, Request};

#[test]
fn unconfigured_database_is_a_nonmatch_for_present_byte_values() {
    for value in [b"linen".as_slice(), b"", b"\xff\0cloth"] {
        let headers = [Header {
            name: b"X-Textile",
            value,
        }];
        for (operator, deny) in [
            ("@geoLookup", false),
            ("@GeOlOoKuP   ", false),
            ("!@geoLookup", true),
        ] {
            let source = format!(
                "SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Textile \"{operator}\" \"id:277801,phase:1,deny,status:409\"\n"
            );
            let rules = Engine.load(&source).unwrap();
            for _ in 0..2 {
                let mut tx = rules
                    .transaction(Request::with_uri(b"GET", b"/textile").with_headers(&headers));
                assert_eq!(
                    tx.process_request_headers().unwrap(),
                    if deny {
                        Outcome::Deny {
                            status: 409,
                            rule_id: 277801,
                        }
                    } else {
                        Outcome::Continue
                    }
                );
            }
        }
    }
}

#[test]
fn missing_candidates_do_not_make_negated_lookup_match() {
    for target in ["REQUEST_HEADERS:X-Missing", "TX:missing", "TX:/^missing$/"] {
        let rules = Engine.load(&format!("SecRuleEngine On\nSecRule {target} \"!@geoLookup\" \"id:277802,phase:1,deny,status:409\"\n")).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/textile"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Continue,
            "{target}"
        );
    }
}

#[test]
fn scalar_tx_chain_and_later_phase_use_the_real_candidate_path() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@geoLookup\" \"id:277803,phase:1,pass,log,msg:'must not run',setvar:tx.bad=1\"\n",
        "SecRule REQUEST_METHOD \"!@geoLookup\" \"id:277804,phase:1,pass,log,msg:'chain',chain\"\n",
        "SecRule REQUEST_URI \"@streq /textile\" \"setvar:tx.textile=linen\"\n",
        "SecRule TX:textile \"!@geoLookup\" \"id:277805,phase:2,deny,status:410\"\n"
    )).unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/textile"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            [277804]
        );
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Deny {
                status: 410,
                rule_id: 277805
            }
        );
    }
}

#[test]
fn database_configuration_is_explicitly_unsupported_not_ignored() {
    for keyword in ["SecGeoLookupDb", "sEcGeOlOoKuPdB"] {
        let error = Engine
            .load(&format!("{keyword} /inert/not-a-database\n"))
            .unwrap_err();
        assert_eq!(error.kind(), LoadErrorKind::Unsupported);
        assert!(error.to_string().contains("database-backed"));
    }
    assert!(Engine.load("SecGeoLookupDb\n").is_err());
    // Native accepts some tail spellings with scanner-dependent behavior. Do
    // not silently discard them or claim compatibility for the held scope.
    let error = Engine
        .load("SecRule REQUEST_METHOD \"@geoLookup cloth\" \"id:277806,phase:1,pass\"\n")
        .unwrap_err();
    assert_eq!(error.kind(), LoadErrorKind::Unsupported);
}
