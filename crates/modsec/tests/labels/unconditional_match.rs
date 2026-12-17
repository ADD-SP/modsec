use modsec::{Engine, Header, Outcome, Request};

#[test]
fn unconditional_match_runs_for_present_collection_and_tx_targets() {
    let headers = [Header {
        name: b"X",
        value: b"",
    }];
    let request = Request::with_uri(b"GET", b"/").with_headers(&headers);
    for (target, request) in [
        ("REQUEST_HEADERS:X", request),
        ("REQUEST_METHOD", Request::with_uri(b"GET", b"/")),
    ] {
        let rule = format!(
            "SecRuleEngine On\nSecRule {target} \"@unconditionalMatch ignored\" \"id:901,phase:1,deny,status:403\"\n"
        );
        let rules = Engine.load(&rule).unwrap();
        let mut tx = rules.transaction(request);
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id: 901
            }
        );
    }
    let rules = Engine
        .load("SecRule TX:present \"@unconditionalMatch\" \"id:902,phase:1,deny,status:403\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn missing_targets_do_not_match_and_bad_operator_syntax_errors() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_HEADERS:X \"@unconditionalMatch\" \"id:904,phase:1,deny,status:403\"\n").unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(Engine.load("SecRuleEngine On\nSecRule REQUEST_HEADERS:X \"@unconditionalMatch\" \"phase:1,deny\"\n").is_err());
}

#[test]
fn negated_unconditional_match_requires_a_resolved_candidate() {
    let headers = [Header {
        name: b"X",
        value: b"present",
    }];
    for (target, request, expected_deny) in [
        (
            "REQUEST_HEADERS:X",
            Request::with_uri(b"GET", b"/").with_headers(&headers),
            false,
        ),
        (
            "REQUEST_HEADERS:Missing",
            Request::with_uri(b"GET", b"/").with_headers(&headers),
            false,
        ),
        ("TX:present", Request::with_uri(b"GET", b"/"), false),
        ("TX:/^present$/", Request::with_uri(b"GET", b"/"), false),
    ] {
        let rule = format!(
            "SecRuleEngine On\nSecRule {target} \"!@unconditionalMatch ignored\" \"id:905,phase:1,deny,status:403\"\n"
        );
        let rules = Engine.load(&rule).unwrap();
        let mut tx = rules.transaction(request);
        assert_eq!(
            tx.process_request_headers().unwrap(),
            if expected_deny {
                Outcome::Deny {
                    status: 403,
                    rule_id: 905,
                }
            } else {
                Outcome::Continue
            },
            "target {target}"
        );
    }
}

#[test]
fn no_match_is_a_supported_constant_false_operator() {
    let request = Request::with_uri(b"GET", b"/").with_headers(&[Header {
        name: b"X-Fruit",
        value: b"pear",
    }]);
    for (operator, expected) in [
        ("@noMatch", Outcome::Continue),
        (
            "!@NoMaTcH anything",
            Outcome::Deny {
                status: 403,
                rule_id: 906,
            },
        ),
    ] {
        let rules = Engine.load(&format!("SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"{operator}\" \"id:906,phase:1,deny,status:403\"\n")).unwrap();
        let mut tx = rules.transaction(request);
        assert_eq!(tx.process_request_headers().unwrap(), expected);
    }
}

#[test]
fn no_match_controls_pass_log_labels_and_multiple_values() {
    let headers = [
        Header {
            name: b"X-Fruit",
            value: b"pear",
        },
        Header {
            name: b"X-Fruit",
            value: b"apple",
        },
    ];
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:X-Fruit \"@noMatch pear\" \"id:907,phase:1,pass,log,msg:'negative fruit'\"\n",
        "SecRule REQUEST_HEADERS:X-Fruit \"!@noMatch pear\" \"id:908,phase:1,pass,log,msg:'positive fruit'\"\n"
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let messages = tx.messages();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].rule_id, 908);
    assert_eq!(messages[0].message.as_deref(), Some("positive fruit"));
    assert!(!messages.iter().any(|message| message.rule_id == 907));
}

#[test]
fn unregistered_nomatch_spelling_is_a_public_regex_operand() {
    // In v3.0.17, noMatch is absent from the public SecLang operator scanner:
    // the entire quoted operand is the implicit regex. Keep this deliberately
    // distinct from StringOperator::NoMatch and unit-replay component tests.
    let source = concat!(
        "SecRuleEngine On\nSecRequestBodyAccess On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:815390,phase:1,pass,log,msg:'method control'\"\n",
        "SecRule REQUEST_HEADERS:X-Textile \"@noMatch linen\" \"id:815391,phase:1,pass,log,msg:'negative textile',setvar:TX.label=rejected\"\n",
        "SecRule REQUEST_HEADERS:X-Textile \"!@noMatch linen\" \"id:815392,phase:1,pass,log,msg:'positive textile',setvar:TX.label=accepted\"\n",
        "SecRule TX:label \"@streq accepted\" \"id:815393,phase:2,pass,log,msg:'accepted readback'\"\n",
        "SecRule TX:label \"@streq rejected\" \"id:815394,phase:2,pass,log,msg:'rejected readback'\"\n",
        "SecRule REQUEST_URI \"@streq /textile-check\" \"id:815395,phase:1,pass,log,msg:'uri control'\"\n"
    );
    let rules = Engine.load(source).unwrap();
    assert!(Engine
        .load("SecRule REQUEST_METHOD \"@definitelyUnsupported label\" \"id:815399,phase:1,pass\"\n")
        .is_err());
    for (values, expected) in [
        (
            Some(vec![b"@noMatch linen".as_slice()]),
            vec![815390, 815391, 815395, 815394],
        ),
        (
            Some(vec![b"@noMatch linen".as_slice(), b"satin".as_slice()]),
            vec![815390, 815391, 815392, 815395, 815393],
        ),
        (
            Some(vec![b"".as_slice()]),
            vec![815390, 815392, 815395, 815393],
        ),
        (None, vec![815390, 815395]),
    ] {
        let headers = values.as_ref().map(|values| {
            values
                .iter()
                .map(|value| modsec::Header {
                    name: b"X-Textile",
                    value,
                })
                .collect::<Vec<_>>()
        });
        let request = Request::with_uri(b"GET", b"/textile-check");
        let request = if let Some(headers) = headers.as_ref() {
            request.with_headers(headers)
        } else {
            request
        };
        let mut tx = rules.transaction(request);
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            expected
        );
    }
}
