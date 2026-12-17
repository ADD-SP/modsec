use modsec::{Engine, Header, Outcome, Request};

// Keep response lifecycle suites in this shared integration-test binary; each
// child remains independently selectable by its module-qualified test name.
#[path = "response_lifecycle/keyed_response_replay.rs"]
mod keyed_response_replay;
#[path = "response_lifecycle/ported_phase_behaviors.rs"]
mod ported_phase_behaviors;
#[path = "response_lifecycle/response_body_contracts.rs"]
mod response_body_contracts;
#[path = "response_lifecycle/response_values.rs"]
mod response_values;

#[test]
fn attached_headers_are_available_to_phases_one_and_two_only_after_attachment() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESPONSE_HEADERS:X-Fruit \"@streq pear\" \"id:981301,phase:1,pass,setvar:TX.early=seen\"\n",
            "SecRule RESPONSE_HEADERS_NAMES:X-Fruit \"@streq X-Fruit\" \"id:981302,phase:2,pass,setvar:TX.late=seen\"\n",
        ))
        .unwrap();
    let headers = [
        Header {
            name: b"X-Fruit",
            value: b"apple",
        },
        Header {
            name: b"Content-Type",
            value: b"text/plain",
        },
        Header {
            name: b"X-Fruit",
            value: b"pear",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("early").unwrap(), None);
    tx.attach_response_headers(&headers).unwrap();
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("early").unwrap(), None);
    assert_eq!(tx.tx_get("late").unwrap(), Some(b"seen".as_slice()));
    let values = tx.readback(b"RESPONSE_HEADERS:x-fruit").unwrap().unwrap();
    assert_eq!(values.len(), 2);
    assert_eq!(values[0].bytes.as_ref(), b"apple");
    assert_eq!(values[1].bytes.as_ref(), b"pear");
    let names = tx.readback(b"RESPONSE_HEADERS_NAMES").unwrap().unwrap();
    assert_eq!(names.len(), 3);
    assert_eq!(tx.response_headers_count(), Some(3));
}

#[test]
fn anchored_response_header_name_regex_reads_values_and_names() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule RESPONSE_HEADERS:X-Note \"@streq lychee\" \"id:981399,phase:3,pass,log,setvar:TX.value=%{MATCHED_VAR}\"\n",
        "SecRule RESPONSE_HEADERS_NAMES:/^X-Note$/ \"@streq X-Note\" \"id:981398,phase:3,pass,log,setvar:TX.name=%{MATCHED_VAR}\"\n",
    )).unwrap();
    let headers = [
        Header {
            name: b"X-Note",
            value: b"quince",
        },
        Header {
            name: b"Content-Type",
            value: b"persimmon",
        },
        Header {
            name: b"X-Note",
            value: b"lychee",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    tx.process_response_headers().unwrap();
    assert_eq!(tx.tx_get("value").unwrap(), Some(b"lychee".as_slice()));
    assert_eq!(tx.tx_get("name").unwrap(), Some(b"X-Note".as_slice()));
}

#[test]
fn pattern_selector_keeps_duplicate_response_value_associations_in_native_order() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESPONSE_HEADERS:/^X-Note$/ \"@rx .*\" \"id:981397,phase:3,pass,setvar:TX.first=%{MATCHED_VAR}\"\n",
        ))
        .unwrap();
    let headers = [
        Header {
            name: b"X-Note",
            value: b"quince",
        },
        Header {
            name: b"X-Note",
            value: b"lychee",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    tx.process_response_headers().unwrap();
    assert_eq!(tx.tx_get("first").unwrap(), Some(b"lychee".as_slice()));
}

#[test]
fn broad_response_pattern_keeps_native_name_value_pair_for_tx_and_logdata() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESPONSE_HEADERS:/^X-.*$/ \"@rx .*\" ",
            "\"id:894103,phase:1,pass,log,msg:'p1s3',",
            "logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',",
            "tag:'orchard',tag:'p1s3',",
            "setvar:TX.p1s3=%{MATCHED_VAR},",
            "setvar:TX.p1s3n=%{MATCHED_VAR_NAME}\"\n",
        ))
        .unwrap();
    let headers = [
        Header {
            name: b"x-crate",
            value: b"fig",
        },
        Header {
            name: b"X-Other",
            value: b"guava",
        },
        Header {
            name: b"X-Crate",
            value: b"apricot",
        },
    ];
    let mut tx = rules.transaction(Request::new("PATCH").with_response_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let event = tx
        .messages()
        .iter()
        .find(|message| message.rule_id == 894103)
        .unwrap();
    assert_eq!(event.message.as_deref(), Some("p1s3"));
    assert_eq!(event.tags, ["orchard", "p1s3"]);
    assert_eq!(
        event.logdata.as_deref(),
        Some("RESPONSE_HEADERS:X-Other=guava")
    );
    assert_eq!(tx.tx_get("p1s3").unwrap(), Some(b"guava".as_slice()));
    assert_eq!(
        tx.tx_get("p1s3n").unwrap(),
        Some(b"RESPONSE_HEADERS:X-Other".as_slice())
    );
}

#[test]
fn response_pattern_pairing_survives_order_and_unrelated_label_controls() {
    for (id, selector, headers) in [
        (
            894104,
            "RESPONSE_HEADERS:/^X-.*$/",
            vec![
                Header {
                    name: b"X-Crate",
                    value: b"apricot",
                },
                Header {
                    name: b"X-Other",
                    value: b"guava",
                },
                Header {
                    name: b"x-crate",
                    value: b"fig",
                },
            ],
        ),
        (
            894105,
            "RESPONSE_HEADERS:/^X-Crate$/",
            vec![
                Header {
                    name: b"x-crate",
                    value: b"fig",
                },
                Header {
                    name: b"X-Elsewhere",
                    value: b"plum",
                },
                Header {
                    name: b"X-Crate",
                    value: b"apricot",
                },
            ],
        ),
        (
            894106,
            "RESPONSE_HEADERS:X-Crate",
            vec![
                Header {
                    name: b"x-crate",
                    value: b"fig",
                },
                Header {
                    name: b"X-Elsewhere",
                    value: b"plum",
                },
                Header {
                    name: b"X-Crate",
                    value: b"apricot",
                },
            ],
        ),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule {selector} \"@rx .*\" \"id:{id},phase:1,pass,log,logdata:'%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}',setvar:TX.value=%{{MATCHED_VAR}},setvar:TX.name=%{{MATCHED_VAR_NAME}}\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("PATCH").with_response_headers(&headers));
        tx.process_request_headers().unwrap();
        let event = tx
            .messages()
            .iter()
            .find(|message| message.rule_id == id)
            .unwrap();
        let name = tx.tx_get("name").unwrap().unwrap();
        let value = tx.tx_get("value").unwrap().unwrap();
        assert_eq!(
            event.logdata.as_deref(),
            Some(
                format!(
                    "{}={}",
                    String::from_utf8_lossy(name),
                    String::from_utf8_lossy(value)
                )
                .as_str()
            )
        );
    }

    let rules = Engine
        .load("SecRuleEngine On\nSecRule RESPONSE_HEADERS:/^X-.*$/ \"@rx .*\" \"id:894107,phase:1,pass,log,setvar:TX.value=%{MATCHED_VAR}\"\n")
        .unwrap();
    let mut fresh = rules.transaction(Request::new("PATCH"));
    fresh.process_request_headers().unwrap();
    assert!(
        !fresh
            .messages()
            .iter()
            .any(|message| message.rule_id == 894107)
    );
    assert_eq!(fresh.tx_get("value").unwrap(), None);

    let empty_header = [Header {
        name: b"X-Crate",
        value: b"",
    }];
    let mut empty = rules.transaction(Request::new("PATCH").with_response_headers(&empty_header));
    empty.process_request_headers().unwrap();
    assert!(
        empty
            .messages()
            .iter()
            .any(|message| message.rule_id == 894107)
    );
    assert_eq!(empty.tx_get("value").unwrap(), Some(b"".as_slice()));
}

#[test]
fn anchored_duplicate_response_value_logdata_uses_native_associated_candidate() {
    let headers = vec![
        Header {
            name: b"X-Basket",
            value: b"kumquat",
        },
        Header {
            name: b"Content-Type",
            value: b"text/plain",
        },
        Header {
            name: b"X-Basket",
            value: b"nectarine",
        },
    ];
    let reversed = headers.iter().rev().cloned().collect::<Vec<_>>();
    for (selector, candidate_headers, expected) in [
        (
            "RESPONSE_HEADERS:/^X-Basket$/",
            &headers,
            "RESPONSE_HEADERS:X-Basket=nectarine",
        ),
        (
            "RESPONSE_HEADERS:/^X-Basket$/",
            &reversed,
            "RESPONSE_HEADERS:X-Basket=kumquat",
        ),
        (
            "RESPONSE_HEADERS:X-Basket",
            &headers,
            "RESPONSE_HEADERS:X-Basket=kumquat",
        ),
    ] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecRule {selector} \"@rx .*\" \"id:981396,phase:1,pass,log,msg:'basket',logdata:'%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}',tag:'orchard',setvar:TX.basket=%{{MATCHED_VAR}}\"\n"
            ))
            .unwrap();
        let mut tx =
            rules.transaction(Request::new("PATCH").with_response_headers(candidate_headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.tx_get("basket").unwrap(),
            Some(expected.split('=').nth(1).unwrap().as_bytes())
        );
        let message = tx
            .messages()
            .iter()
            .find(|message| message.rule_id == 981396)
            .unwrap();
        assert_eq!(message.message.as_deref(), Some("basket"));
        assert_eq!(message.logdata.as_deref(), Some(expected));
        assert_eq!(message.tags, ["orchard"]);
    }
}

#[test]
fn anchored_duplicate_logdata_respects_attachment_phase_and_empty_match_values() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESPONSE_HEADERS:/^X-Basket$/ \"@rx .*\" \"id:981395,phase:2,pass,log,msg:'phase2',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
        ))
        .unwrap();
    let headers = [
        Header {
            name: b"X-Basket",
            value: b"",
        },
        Header {
            name: b"X-Basket",
            value: b"nectarine",
        },
    ];
    let mut tx = rules.transaction(Request::new("PATCH"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(tx.messages().is_empty());
    tx.attach_response_headers(&headers).unwrap();
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("RESPONSE_HEADERS:X-Basket=nectarine")
    );

    let empty = [Header {
        name: b"X-Basket",
        value: b"",
    }];
    let mut empty_tx = rules.transaction(Request::new("PATCH").with_response_headers(&empty));
    empty_tx.process_request_headers().unwrap();
    empty_tx.process_request_body().unwrap();
    assert_eq!(
        empty_tx.messages()[0].logdata.as_deref(),
        Some("RESPONSE_HEADERS:X-Basket=")
    );

    let missing = rules.transaction(Request::new("PATCH"));
    assert_eq!(missing.readback(b"RESPONSE_HEADERS").unwrap(), None);
}

#[test]
fn wildcard_and_case_variant_controls_remain_separate_from_logdata() {
    let headers = [
        Header {
            name: b"x-basket",
            value: b"kumquat",
        },
        Header {
            name: b"X-Basket",
            value: b"nectarine",
        },
        Header {
            name: b"Content-Type",
            value: b"text/plain",
        },
    ];
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule RESPONSE_HEADERS:/^X-.*$/ \"@rx .*\" \"id:981380,phase:1,pass,log,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:TX.wildcard_name=%{MATCHED_VAR_NAME},setvar:TX.wildcard_value=%{MATCHED_VAR}\"\n",
        "SecRule RESPONSE_HEADERS:/^X-Basket$/ \"@streq kumquat\" \"id:981381,phase:1,pass,setvar:TX.case=matched\"\n",
        "SecRule &RESPONSE_HEADERS_NAMES:/^X-Basket$/ \"@ge 0\" \"id:981382,phase:1,pass,setvar:TX.regex_count=%{MATCHED_VAR}\"\n",
        "SecRule &RESPONSE_HEADERS:X-Basket \"@ge 0\" \"id:981383,phase:1,pass,setvar:TX.literal_count=%{MATCHED_VAR}\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let logs: Vec<_> = tx
        .messages()
        .iter()
        .filter(|m| m.rule_id == 981380)
        .map(|m| m.logdata.as_deref().unwrap())
        .collect();
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0], "RESPONSE_HEADERS:X-Basket=nectarine");
    // Retained data and explicit captures both reflect the actual final
    // successful wildcard candidate, not merely an emitted-message prefix.
    assert_eq!(
        tx.tx_get("wildcard_name").unwrap(),
        Some(b"RESPONSE_HEADERS:X-Basket".as_slice())
    );
    assert_eq!(
        tx.tx_get("wildcard_value").unwrap(),
        Some(b"nectarine".as_slice())
    );
    // Anchored selector value matching is independent of retained-logdata
    // selection and counts; preserve the native-positive case separately.
    assert_eq!(tx.tx_get("case").unwrap(), Some(b"matched".as_slice()));
    // Count behavior is not changed by retained-logdata selection.
    assert_eq!(tx.tx_get("regex_count").unwrap(), Some(b"2".as_slice()));
    assert_eq!(tx.tx_get("literal_count").unwrap(), Some(b"2".as_slice()));

    let nonmatching = [Header {
        name: b"Y-Basket",
        value: b"kumquat",
    }];
    let mut miss = rules.transaction(Request::new("GET").with_response_headers(&nonmatching));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(miss.tx_get("case").unwrap(), None);
}

#[test]
fn preattached_header_collection_is_visible_in_phase_one_and_empty_is_distinct() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESPONSE_HEADERS:X-Note \"@streq green\" \"id:981311,phase:1,pass,setvar:TX.count=two\"\n",
            "SecRule RESPONSE_HEADERS_NAMES:X-Note \"@streq X-Note\" \"id:981312,phase:1,pass,setvar:TX.name=present\"\n",
            "SecRule &RESPONSE_HEADERS \"@eq 2\" \"id:981313,phase:1,pass,setvar:TX.total=two\"\n",
            "SecRule &RESPONSE_HEADERS:X-Note \"@eq 1\" \"id:981314,phase:1,pass,setvar:TX.named=one\"\n",
        ))
        .unwrap();
    let headers = [
        Header {
            name: b"X-Note",
            value: b"green",
        },
        Header {
            name: b"Content-Type",
            value: b"text/plain",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("count").unwrap(), Some(b"two".as_slice()));
    assert_eq!(tx.tx_get("name").unwrap(), Some(b"present".as_slice()));
    assert_eq!(tx.tx_get("total").unwrap(), Some(b"two".as_slice()));
    assert_eq!(tx.tx_get("named").unwrap(), Some(b"one".as_slice()));
    assert_eq!(tx.response_headers_count(), Some(2));
    assert_eq!(
        tx.readback(b"RESPONSE_HEADERS_NAMES")
            .unwrap()
            .unwrap()
            .len(),
        2
    );
    let empty_rules = Engine.load("SecRuleEngine On\n").unwrap();
    let mut empty = empty_rules.transaction(Request::new("GET").with_response_headers(&[]));
    empty.process_request_headers().unwrap();
    assert_eq!(empty.readback(b"RESPONSE_HEADERS").unwrap(), Some(vec![]));
    assert_eq!(empty.response_headers_count(), Some(0));
    let mut missing = empty_rules.transaction(Request::new("GET"));
    missing.process_request_headers().unwrap();
    assert_eq!(missing.readback(b"RESPONSE_HEADERS").unwrap(), None);
    assert_eq!(missing.response_headers_count(), None);
}

#[test]
fn attached_collection_counts_follow_attachment_time_without_retroactivity() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule &RESPONSE_HEADERS \"@eq 2\" \"id:981321,phase:1,pass,setvar:TX.p1_total=2\"\n",
            "SecRule &RESPONSE_HEADERS:X-Note \"@eq 2\" \"id:981322,phase:1,pass,setvar:TX.p1_named=2\"\n",
            "SecRule &RESPONSE_HEADERS \"@eq 3\" \"id:981323,phase:2,pass,setvar:TX.p2_total=3\"\n",
            "SecRule &RESPONSE_HEADERS:X-Note \"@eq 2\" \"id:981324,phase:2,pass,setvar:TX.p2_named=2\"\n",
        ))
        .unwrap();
    let headers = [
        Header {
            name: b"X-Note",
            value: b"apple",
        },
        Header {
            name: b"X-Note",
            value: b"pear",
        },
        Header {
            name: b"Content-Type",
            value: b"plum",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.response_headers_count(), None);
    assert_eq!(tx.tx_get("p1_total").unwrap(), None);
    tx.attach_response_headers(&headers).unwrap();
    tx.process_request_body().unwrap();
    assert_eq!(tx.response_headers_count(), Some(3));
    assert_eq!(tx.tx_get("p2_total").unwrap(), Some(b"3".as_slice()));
    assert_eq!(tx.tx_get("p2_named").unwrap(), Some(b"2".as_slice()));
    assert_eq!(tx.tx_get("p1_total").unwrap(), None);
    let named = tx.readback(b"RESPONSE_HEADERS:X-Note").unwrap().unwrap();
    assert_eq!(
        named.iter().map(|v| v.bytes.as_ref()).collect::<Vec<_>>(),
        [b"apple".as_slice(), b"pear".as_slice()]
    );
}

#[test]
fn attachment_lifecycle_keeps_phase_three_fresh_and_failed_ordering_stable() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESPONSE_HEADERS:/^X-Note$/ \"@streq green\" \"id:981331,phase:1,pass,msg:'fruit header',setvar:TX.saved=%{MATCHED_VAR}\"\n",
            "SecRule RESPONSE_HEADERS:/^X-Note$/ \"@streq green\" \"id:981332,phase:3,pass,setvar:TX.phase3=seen\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"X-Note",
        value: b"green",
    }];

    // The attachment borrows host bytes for the transaction lifetime; the rule's
    // TX assignment is separately owned and remains readable in later phases.
    let mut tx = rules.transaction(Request::new("GET"));
    tx.attach_response_headers(&headers).unwrap();
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("saved").unwrap(), Some(b"green".as_slice()));
    assert_eq!(tx.response_headers_count(), Some(1));
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit header"));
    tx.process_request_body().unwrap();
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("phase3").unwrap(), Some(b"seen".as_slice()));
    assert_eq!(tx.tx_get("saved").unwrap(), Some(b"green".as_slice()));
    assert_eq!(
        tx.readback(b"RESPONSE_HEADERS:/^X-Note$/")
            .unwrap()
            .unwrap()[0]
            .bytes
            .as_ref(),
        b"green"
    );

    // A new transaction starts without the prior transaction's attachment or TX.
    let mut fresh = rules.transaction(Request::new("GET"));
    fresh.process_request_headers().unwrap();
    assert_eq!(fresh.response_headers_count(), None);
    assert_eq!(fresh.tx_get("saved").unwrap(), None);
    fresh.attach_response_headers(&headers).unwrap();
    assert_eq!(fresh.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(fresh.tx_get("saved").unwrap(), None);
    fresh.process_response_headers().unwrap();
    assert_eq!(fresh.tx_get("phase3").unwrap(), Some(b"seen".as_slice()));
    // The phase-1 rule ran before attachment and must not be replayed later.
    assert_eq!(fresh.tx_get("saved").unwrap(), None);
    assert_eq!(
        fresh
            .readback(b"RESPONSE_HEADERS:/^X-Note$/")
            .unwrap()
            .unwrap()[0]
            .bytes
            .as_ref(),
        b"green"
    );

    // Invalid phase ordering fails; a later rejected attachment cannot mutate
    // the transaction or make the missing collection appear.
    let mut invalid = rules.transaction(Request::new("GET"));
    assert_eq!(
        invalid.process_response_headers().unwrap(),
        Outcome::Continue
    );
    assert!(invalid.attach_response_headers(&headers).is_err());
    assert_eq!(invalid.response_headers_count(), None);
    assert_eq!(invalid.readback(b"RESPONSE_HEADERS:X-Note").unwrap(), None);
}

#[test]
fn response_header_regex_errors_are_declaration_errors() {
    let invalid = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule RESPONSE_HEADERS:/[/ \"@streq pear\" \"id:981390,phase:3,pass\"\n",
    ));
    assert!(invalid.is_err());
}

#[test]
fn response_header_regex_reads_across_attachment_phases_without_leaking() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule RESPONSE_HEADERS:X-Note \"@streq pear\" \"id:981391,phase:1,pass,setvar:TX.early=%{MATCHED_VAR}\"\n",
        "SecRule RESPONSE_HEADERS_NAMES:/^X-Note$/ \"@streq X-Note\" \"id:981392,phase:2,pass,setvar:TX.between=%{MATCHED_VAR}\"\n",
        "SecRule RESPONSE_HEADERS:X-Note \"@streq pear\" \"id:981393,phase:3,pass,setvar:TX.late=%{MATCHED_VAR}\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"X-Note",
        value: b"pear",
    }];

    let mut attached = rules.transaction(Request::new("GET").with_response_headers(&headers));
    assert_eq!(
        attached.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(attached.tx_get("early").unwrap(), Some(b"pear".as_slice()));
    assert_eq!(attached.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        attached.tx_get("between").unwrap(),
        Some(b"X-Note".as_slice())
    );
    assert_eq!(
        attached.process_response_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(attached.tx_get("late").unwrap(), Some(b"pear".as_slice()));

    let mut delayed = rules.transaction(Request::new("GET"));
    delayed.process_request_headers().unwrap();
    assert_eq!(delayed.tx_get("early").unwrap(), None);
    delayed.attach_response_headers(&headers).unwrap();
    delayed.process_request_body().unwrap();
    assert_eq!(
        delayed.tx_get("between").unwrap(),
        Some(b"X-Note".as_slice())
    );
    delayed.process_response_headers().unwrap();
    assert_eq!(delayed.tx_get("late").unwrap(), Some(b"pear".as_slice()));

    let mut fresh = rules.transaction(Request::new("GET"));
    fresh.process_request_headers().unwrap();
    assert_eq!(fresh.tx_get("early").unwrap(), None);
    assert_eq!(fresh.tx_get("between").unwrap(), None);
    assert_eq!(fresh.tx_get("late").unwrap(), None);
    assert_eq!(fresh.readback(b"RESPONSE_HEADERS").unwrap(), None);
    let mut reused = rules.transaction(Request::new("GET"));
    reused.attach_response_headers(&headers).unwrap();
    reused.process_request_headers().unwrap();
    assert_eq!(reused.tx_get("early").unwrap(), Some(b"pear".as_slice()));
    assert_eq!(
        reused
            .readback(b"RESPONSE_HEADERS:X-Note")
            .unwrap()
            .unwrap()[0]
            .bytes
            .as_ref(),
        b"pear"
    );
}

#[test]
fn response_logdata_and_keyed_query_candidate_effects_coexist() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS_GET:fruit \"@rx ^(pear|plum)$\" \"id:981390,phase:1,pass,log,msg:'query %{MATCHED_VAR}',setvar:TX.query=%{TX.query}|%{MATCHED_VAR}\"\n",
            "SecRule RESPONSE_HEADERS:/^X-Basket$/ \"@rx .*\" \"id:981391,phase:1,pass,log,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
        ))
        .unwrap();
    let headers = [
        Header {
            name: b"X-Basket",
            value: b"kumquat",
        },
        Header {
            name: b"Content-Type",
            value: b"text/plain",
        },
        Header {
            name: b"X-Basket",
            value: b"nectarine",
        },
    ];
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/?fruit=pear&fruit=plum").with_response_headers(&headers),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("query").unwrap(), Some(b"|plum|pear".as_slice()));
    let query = tx
        .messages()
        .iter()
        .find(|message| message.rule_id == 981390)
        .unwrap();
    assert_eq!(query.message.as_deref(), Some("query pear"));
    let basket = tx
        .messages()
        .iter()
        .find(|message| message.rule_id == 981391)
        .unwrap();
    assert_eq!(
        basket.logdata.as_deref(),
        Some("RESPONSE_HEADERS:X-Basket=nectarine")
    );
    assert_eq!(
        tx.readback(b"RESPONSE_HEADERS:X-Basket")
            .unwrap()
            .unwrap()
            .iter()
            .map(|value| value.bytes.as_ref())
            .collect::<Vec<_>>(),
        [b"kumquat".as_slice(), b"nectarine"]
    );
}
