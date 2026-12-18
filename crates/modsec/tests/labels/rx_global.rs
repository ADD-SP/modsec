use modsec::{Engine, Outcome, Request};

#[test]
fn rx_global_matches_and_captures_from_repeated_subject_without_leaking() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_URI \"@rxGlobal (apple|pear)\" \"id:92101,phase:1,pass,capture,setvar:TX.hit=+1\"\n",
        "SecRule TX:0 \"@streq apple\" \"id:92102,phase:1,deny,status:409\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"apple pear"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 409,
            rule_id: 92102
        }
    );
    assert_eq!(tx.tx_get("TX.hit").unwrap(), Some(&b"1"[..]));

    let mut tx = rules.transaction(Request::with_uri(b"GET", b"plum"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("TX.hit").unwrap(), None);
}

#[test]
fn rx_global_empty_operand_is_valid_and_malformed_pattern_fails_load() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@rxGlobal\" \"id:92103,phase:1,deny,status:410\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 410,
            rule_id: 92103
        }
    );
    assert!(Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@rxGlobal (\" \"id:92104,phase:1,pass\"\n").is_err());
}

#[test]
fn rx_global_resolves_ordinary_transaction_pattern_and_keeps_literal_control() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:92105,phase:1,pass,nolog,setvar:TX.pattern=^apple$\"\n",
            "SecRule TX:label \"@rxGlobal %{TX.pattern}\" \"id:92106,phase:1,deny,status:411\"\n",
        ))
        .unwrap();
    for (label, expected) in [
        (
            b"apple".as_slice(),
            Outcome::Deny {
                status: 411,
                rule_id: 92106,
            },
        ),
        (b"pear".as_slice(), Outcome::Continue),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
        tx.tx_set("label", label).unwrap();
        assert_eq!(tx.process_request_headers().unwrap(), expected);
        assert_eq!(tx.tx_get("pattern").unwrap(), Some(b"^apple$".as_slice()));
        assert_eq!(tx.tx_get("label").unwrap(), Some(label));
    }
}

#[test]
fn successive_words_publish_global_capture_slots_for_later_rules() {
    for global in [false, true] {
        for grouped in [false, true] {
            for deny in [false, true] {
                let operator = if global { "@rxGlobal" } else { "@rx" };
                let pattern = if grouped {
                    "(apple|pear)"
                } else {
                    "apple|pear"
                };
                let action = if deny { "deny,status:418" } else { "pass" };
                let source = format!(
                    "SecRuleEngine On\n\
                     SecRule REQUEST_URI \"{operator} {pattern}\" \"id:98101,phase:1,pass,capture,log,msg:'word',setvar:TX.hit=+1\"\n\
                     SecRule &TX:4 \"@eq 0\" \"id:98102,phase:1,pass,nolog,setvar:TX.missing=1\"\n\
                     SecRule TX:2 \"@streq pear\" \"id:98103,phase:1,{action},log,msg:'later',setvar:TX.later=1\"\n"
                );
                let rules = Engine.load(&source).unwrap();
                // Reuse the immutable ruleset across match/nonmatch transactions.
                for uri in ["/apple-pear", "/pear", "/plum", "/apple-pear"] {
                    let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
                    let later = global && grouped && uri == "/apple-pear";
                    let expected = if later && deny {
                        Outcome::Deny {
                            status: 418,
                            rule_id: 98103,
                        }
                    } else {
                        Outcome::Continue
                    };
                    assert_eq!(tx.process_request_headers().unwrap(), expected);
                    let mut values: Vec<&[u8]> = match uri {
                        "/apple-pear" => vec![b"apple"],
                        "/pear" => vec![b"pear"],
                        _ => vec![],
                    };
                    if grouped && !values.is_empty() {
                        values.push(values[0]);
                    }
                    if global && uri == "/apple-pear" {
                        values.push(b"pear");
                        if grouped {
                            values.push(b"pear");
                        }
                    }
                    for index in 0..=4 {
                        assert_eq!(
                            tx.tx_get(&index.to_string()).unwrap(),
                            values.get(index).copied(),
                            "{operator} {pattern} {uri} slot {index}"
                        );
                    }
                    assert_eq!(
                        tx.tx_get("hit").unwrap(),
                        (!values.is_empty()).then_some(b"1".as_slice())
                    );
                    assert_eq!(tx.tx_get("missing").unwrap(), Some(b"1".as_slice()));
                    assert_eq!(
                        tx.tx_get("later").unwrap(),
                        later.then_some(b"1".as_slice())
                    );
                    let ids: Vec<_> = tx.messages().iter().map(|m| m.rule_id).collect();
                    let expected_ids = if later {
                        vec![98101, 98103]
                    } else if values.is_empty() {
                        vec![]
                    } else {
                        vec![98101]
                    };
                    assert_eq!(ids, expected_ids);
                }
            }
        }
    }
}
