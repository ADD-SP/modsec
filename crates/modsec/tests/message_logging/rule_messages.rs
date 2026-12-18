//! Transaction-local rule message and log action behavior.
use modsec::{Engine, Header, MatchReason, Outcome, Request, Severity};

#[test]
fn message_severity_projection_defaults_to_native_zero_without_action_metadata() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:52789,phase:1,pass,log,msg:'action fruit'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:52788,phase:1,pass,log,msg:'rule fruit'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:52787,phase:1,pass,log,msg:'unmatched'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 2);
    for message in tx.messages() {
        assert_eq!(message.severity, None);
        assert_eq!(message.message_severity(), Severity::Numeric(0));
    }
    let mut fresh = rules.transaction(Request::new("PUT"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.messages().len(), 1);
    assert_eq!(fresh.messages()[0].message_severity(), Severity::Numeric(0));
}

#[test]
fn public_patch_omitted_message_severity_is_zero_without_explicit_zero_execution() {
    let omitted = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:231201,phase:1,pass,log,msg:quince,logdata:'pear=%{RULE.severity};plum=%{HIGHEST_SEVERITY}'\"\n",
    )).unwrap();
    let mut tx = omitted.transaction(Request::new("PATCH"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    let message = &tx.messages()[0];
    assert_eq!(message.rule_id, 231201);
    assert_eq!(message.message.as_deref(), Some("quince"));
    assert_eq!(message.logdata.as_deref(), Some("pear=;plum=255"));
    assert_eq!(message.severity, None);
    assert_eq!(message.message_severity(), Severity::Numeric(0));

    let explicit = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:231201,phase:1,pass,log,msg:quince,logdata:'pear=%{RULE.severity};plum=%{HIGHEST_SEVERITY}',severity:0\"\n",
    )).unwrap();
    let mut tx = explicit.transaction(Request::new("PATCH"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].severity, Some(Severity::Numeric(0)));
    assert_eq!(tx.messages()[0].message_severity(), Severity::Numeric(0));
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("pear=;plum=0"));
}

#[test]
fn default_severity_affects_retained_message_and_highest_severity_not_rule_metadata() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction \"phase:1,pass,log,severity:4\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:52790,msg:'inherited'\"\n",
        "SecRule RULE:severity \"@streq 4\" \"id:52791,phase:1,pass,log,msg:'rule metadata stays absent'\"\n",
        "SecRule HIGHEST_SEVERITY \"@streq 4\" \"id:52792,phase:1,pass,log,msg:'execution state is four'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:52793,phase:1,pass,log,msg:'fresh=%{HIGHEST_SEVERITY}'\"\n",
    )).unwrap();
    let mut matched = rules.transaction(Request::new("GET"));
    assert_eq!(
        matched.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(matched.messages()[0].severity, Some(Severity::Numeric(4)));
    assert_eq!(
        matched.messages()[0].message_severity(),
        Severity::Numeric(4)
    );
    let texts = matched
        .messages()
        .iter()
        .filter_map(|m| m.message.as_deref())
        .collect::<Vec<_>>();
    assert!(!texts.contains(&"rule metadata stays absent"));
    assert!(texts.contains(&"execution state is four"));
    assert_eq!(matched.messages()[0].rule_id, 52790);

    let mut fresh = rules.transaction(Request::new("POST"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.messages()[0].message.as_deref(), Some("fresh=4"));
    assert_eq!(fresh.messages()[0].severity, Some(Severity::Numeric(4)));
    assert_eq!(fresh.messages()[0].message_severity(), Severity::Numeric(4));
}

#[test]
fn default_severity_and_explicit_severity_keep_native_retained_and_execution_effects_distinct() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction \"phase:1,pass,log,severity:4\"\n",
        "SecRule REQUEST_URI \"@streq /apple\" \"id:48101,phase:1,pass,log,msg:'apple-subject',severity:6\"\n",
        "SecRule HIGHEST_SEVERITY \"@unconditionalMatch\" \"id:48109,phase:2,pass,log,msg:'apple-readback',logdata:'apple-high=%{HIGHEST_SEVERITY}'\"\n",
    )).unwrap();
    for uri in ["/apple", "/pear", "/apple"] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        let result = tx.process_response_headers().unwrap();
        assert_eq!(result, Outcome::Continue);
        let messages = tx.messages();
        let subject = messages.iter().find(|m| m.rule_id == 48101);
        if uri == "/apple" {
            assert_eq!(subject.unwrap().severity, Some(Severity::Numeric(6)));
        } else {
            assert!(subject.is_none());
        }
        let readback = messages.iter().find(|m| m.rule_id == 48109).unwrap();
        assert_eq!(
            readback.logdata.as_deref(),
            Some(if uri == "/apple" {
                "apple-high=4"
            } else {
                "apple-high=255"
            })
        );
        assert_eq!(readback.severity, None);
    }
}

#[test]
fn default_severity_applies_to_secaction_execution_and_retained_message() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction \"phase:1,pass,log,severity:4\"\n",
        "SecAction \"id:52794,phase:1,log,msg:'action fruit'\"\n",
        "SecRule HIGHEST_SEVERITY \"@unconditionalMatch\" \"id:52795,phase:2,pass,log,msg:'action readback',logdata:'high=%{HIGHEST_SEVERITY}'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    let action = tx.messages().iter().find(|m| m.rule_id == 52794).unwrap();
    assert_eq!(action.severity, Some(Severity::Numeric(4)));
    assert_eq!(action.message_severity(), Severity::Numeric(4));
    let readback = tx.messages().iter().find(|m| m.rule_id == 52795).unwrap();
    assert_eq!(readback.logdata.as_deref(), Some("high=4"));
}

#[test]
fn rule_severity_and_logdata_are_current_rule_members_only() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule RULE:severity \"@streq 4\" \"id:52711,phase:1,pass,log,msg:'apple',severity:WARNING,logdata:'fruit=pear'\"\n",
        "SecRule RULE:logdata \"@streq fruit=pear\" \"id:52712,phase:1,pass,log,msg:'matched',logdata:'fruit=pear'\"\n",
        "SecRule RULE:severity \"@streq 4\" \"id:52713,phase:1,pass,log,msg:'missing'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let messages = tx
        .messages()
        .iter()
        .filter_map(|m| m.message.as_deref())
        .collect::<Vec<_>>();
    assert!(messages.contains(&"apple"));
    assert!(
        messages.contains(&"matched"),
        "the adjacent RULE:logdata rule should select its own logdata"
    );
    assert!(
        !messages.contains(&"missing"),
        "the rule without severity must not inherit the preceding rule's value"
    );
    assert_eq!(messages.len(), 2, "unexpected rule messages: {messages:?}");
}

#[test]
fn retained_logdata_projects_selected_cookie_bytes() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:52701,phase:1,pass,logdata:'%{REQUEST_COOKIES.orchard}|%{REQUEST_COOKIES:orchard}'\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"Cookie",
        value: b"orchard=peach; orchard=plum",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("plum|plum"));

    let empty = [Header {
        name: b"Cookie",
        value: b"orchard=",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&empty));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("|"));
    let missing = [Header {
        name: b"Cookie",
        value: b"other=plum",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&missing));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("|"));
}

#[test]
fn request_header_equality_reason_tracks_the_successful_literal_candidate() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:X-Label \"@streq kiwi\" \"id:52901,phase:1,pass,log,msg:'label'\"\n",
        "SecRule REQUEST_HEADERS:x-label \"@streq kiwi\" \"id:52902,phase:1,pass,log,msg:'repeat'\"\n",
        "SecRule REQUEST_HEADERS:X-Label \"@streq kiwi\" \"id:52904,phase:5,pass,log,msg:'phase five'\"\n",
    )).unwrap();
    let fields = [
        Header {
            name: b"X-Label",
            value: b"",
        },
        Header {
            name: b"x-label",
            value: b"plum",
        },
        Header {
            name: b"X-Label",
            value: b"kiwi",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&fields));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [52901, 52902]
    );
    for index in 0..2 {
        assert_eq!(
            tx.message_match_reason(index),
            Some(&MatchReason::RequestHeaderEquals {
                matched_name: b"REQUEST_HEADERS:X-Label".to_vec(),
                matched: b"kiwi".to_vec(),
                expected: b"kiwi".to_vec(),
            })
        );
    }
    tx.process_request_body().unwrap();
    tx.process_response_headers().unwrap();
    tx.process_response_body().unwrap();
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[2].rule_id, 52904);
    assert_eq!(tx.message_contexts()[2].phase, 5);
    assert!(
        matches!(tx.message_match_reason(2), Some(MatchReason::RequestHeaderEquals { matched, .. }) if matched == b"kiwi")
    );
    let duplicate_matches = [
        Header {
            name: b"X-Label",
            value: b"kiwi",
        },
        Header {
            name: b"x-label",
            value: b"kiwi",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&duplicate_matches));
    tx.process_request_headers().unwrap();
    assert!(
        matches!(tx.message_match_reason(0), Some(MatchReason::RequestHeaderEqualsMultiple { candidates, expected }) if candidates.len() == 2 && candidates.iter().all(|candidate| candidate.matched == b"kiwi") && expected == b"kiwi"),
        "retain ambiguity facts without guessing occurrence identity"
    );
    let miss = [Header {
        name: b"X-Label",
        value: b"plum",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&miss));
    tx.process_request_headers().unwrap();
    assert!(tx.messages().is_empty());
    assert_eq!(tx.message_match_reason(0), None);
}

#[test]
fn request_header_reason_covers_absent_nolog_and_repeated_phase_five_transactions() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:X-Label \"@streq kiwi\" \"id:52911,phase:1,pass,nolog\"\n",
        "SecRule REQUEST_HEADERS:X-Label \"@streq kiwi\" \"id:52912,phase:5,pass,log,msg:'late label'\"\n",
    )).unwrap();

    // A successful no-log rule is not retained as a message and therefore has
    // no public message index at which a reason can be read back.
    let matching = [Header {
        name: b"X-Label",
        value: b"kiwi",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&matching));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(tx.messages().is_empty());
    tx.process_request_body().unwrap();
    tx.process_response_headers().unwrap();
    tx.process_response_body().unwrap();
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 52912);
    assert!(
        matches!(tx.message_match_reason(0), Some(MatchReason::RequestHeaderEquals { matched, expected, .. }) if matched == b"kiwi" && expected == b"kiwi")
    );

    let mut absent = rules.transaction(Request::new("GET"));
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);
    assert!(absent.messages().is_empty());
    absent.process_request_body().unwrap();
    absent.process_response_headers().unwrap();
    absent.process_response_body().unwrap();
    absent.process_logging().unwrap();
    assert!(absent.messages().is_empty());
    assert_eq!(absent.message_match_reason(0), None);

    // Repeat phase five in fresh transactions and reverse the input order to
    // guard against stale indices or retained explanations crossing requests.
    for value in [b"plum".as_slice(), b"kiwi".as_slice(), b"kiwi".as_slice()] {
        let fields = [Header {
            name: b"X-Label",
            value,
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&fields));
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        tx.process_response_headers().unwrap();
        tx.process_response_body().unwrap();
        tx.process_logging().unwrap();
        if value == b"kiwi" {
            assert_eq!(tx.messages().len(), 1);
            assert_eq!(tx.messages()[0].rule_id, 52912);
            assert!(
                matches!(tx.message_match_reason(0), Some(MatchReason::RequestHeaderEquals { matched, .. }) if matched == b"kiwi")
            );
        } else {
            assert!(tx.messages().is_empty());
            assert_eq!(tx.message_match_reason(0), None);
        }
    }
}

#[test]
fn request_header_reason_never_assigns_an_ambiguous_repeated_occurrence() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:X-Tone \"@streq saffron\" \"id:52921,phase:1,pass,log,msg:'tone one',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
        "SecRule REQUEST_HEADERS:x-tone \"@streq saffron\" \"id:52922,phase:5,pass,log,msg:'tone two',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
    )).unwrap();

    // Both physical occurrences are successful candidates even when their
    // field-name spelling differs. Neither order identifies a unique source.
    for fields in [
        [
            Header {
                name: b"X-Tone",
                value: b"saffron",
            },
            Header {
                name: b"x-tone",
                value: b"saffron",
            },
        ],
        [
            Header {
                name: b"x-tone",
                value: b"saffron",
            },
            Header {
                name: b"X-Tone",
                value: b"saffron",
            },
        ],
    ] {
        let expected_names = fields
            .iter()
            .map(|field| {
                let mut name = b"REQUEST_HEADERS:".to_vec();
                name.extend_from_slice(field.name);
                name
            })
            .collect::<Vec<_>>();
        let mut tx = rules.transaction(Request::new("GET").with_headers(&fields));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            [52921]
        );
        assert_eq!(tx.messages()[0].message.as_deref(), Some("tone one"));
        assert!(matches!(
            tx.messages()[0].logdata.as_deref(),
            Some("REQUEST_HEADERS:X-Tone=saffron" | "REQUEST_HEADERS:x-tone=saffron")
        ));
        assert_eq!(tx.message_contexts()[0].phase, 1);
        let Some(MatchReason::RequestHeaderEqualsMultiple {
            candidates,
            expected,
        }) = tx.message_match_reason(0)
        else {
            panic!("ambiguous equality must retain typed observed candidates");
        };
        assert_eq!(expected, b"saffron");
        assert_eq!(
            candidates
                .iter()
                .map(|candidate| candidate.matched_name.clone())
                .collect::<Vec<_>>(),
            expected_names
        );
        assert!(
            candidates
                .iter()
                .all(|candidate| candidate.matched == b"saffron")
        );
        tx.process_request_body().unwrap();
        tx.process_response_headers().unwrap();
        tx.process_response_body().unwrap();
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            [52921, 52922]
        );
        assert_eq!(tx.messages()[1].message.as_deref(), Some("tone two"));
        assert!(matches!(
            tx.messages()[1].logdata.as_deref(),
            Some("REQUEST_HEADERS:X-Tone=saffron" | "REQUEST_HEADERS:x-tone=saffron")
        ));
        assert_eq!(tx.message_contexts()[1].phase, 5);
        let Some(MatchReason::RequestHeaderEqualsMultiple {
            candidates,
            expected,
        }) = tx.message_match_reason(1)
        else {
            panic!("phase-five ambiguous equality must retain typed candidates");
        };
        assert_eq!(expected, b"saffron");
        assert_eq!(
            candidates
                .iter()
                .map(|candidate| candidate.matched_name.clone())
                .collect::<Vec<_>>(),
            expected_names
        );
        assert!(
            candidates
                .iter()
                .all(|candidate| candidate.matched == b"saffron")
        );
    }

    // Repeated keys with only one matching value retain the exact selected
    // field identity, independent of the nonmatching duplicate's position.
    for fields in [
        [
            Header {
                name: b"X-Tone",
                value: b"saffron",
            },
            Header {
                name: b"x-tone",
                value: b"plum",
            },
        ],
        [
            Header {
                name: b"x-tone",
                value: b"plum",
            },
            Header {
                name: b"X-Tone",
                value: b"saffron",
            },
        ],
    ] {
        let mut tx = rules.transaction(Request::new("GET").with_headers(&fields));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.message_match_reason(0),
            Some(&MatchReason::RequestHeaderEquals {
                matched_name: b"REQUEST_HEADERS:X-Tone".to_vec(),
                matched: b"saffron".to_vec(),
                expected: b"saffron".to_vec(),
            })
        );
        tx.process_request_body().unwrap();
        tx.process_response_headers().unwrap();
        tx.process_response_body().unwrap();
        tx.process_logging().unwrap();
        assert_eq!(
            tx.message_match_reason(1),
            Some(&MatchReason::RequestHeaderEquals {
                matched_name: b"REQUEST_HEADERS:X-Tone".to_vec(),
                matched: b"saffron".to_vec(),
                expected: b"saffron".to_vec(),
            })
        );
    }
}

#[test]

fn retained_phase_one_logdata_exposes_original_expanded_bytes() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:52719,phase:1,pass,log,msg:'fruit label',logdata:'%{REQUEST_HEADERS.X-Fruit}'\"\n",
    )).unwrap();
    for (label, expected, display) in [
        (b"p\xeache".as_slice(), b"p\xeache".as_slice(), "p�che"),
        (
            b"p\xc3\xaache".as_slice(),
            b"p\xc3\xaache".as_slice(),
            "pêche",
        ),
        (b"".as_slice(), b"".as_slice(), ""),
    ] {
        let headers = [Header {
            name: b"X-Fruit",
            value: label,
        }];
        let mut tx = rules.transaction(Request::new("POST").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit label"));
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some(display));
        assert_eq!(tx.message_logdata_bytes(0), Some(expected));
        assert_eq!(tx.message_logdata_bytes(1), None);
    }

    let mut absent = rules.transaction(Request::new("POST"));
    absent.process_request_headers().unwrap();
    assert_eq!(absent.messages()[0].logdata.as_deref(), Some(""));
    assert_eq!(absent.message_logdata_bytes(0), Some(b"".as_slice()));

    let mut no_match = rules.transaction(Request::new("GET"));
    no_match.process_request_headers().unwrap();
    assert!(no_match.messages().is_empty());
    assert_eq!(no_match.message_logdata_bytes(0), None);
}

#[test]
fn keyed_header_name_macros_expand_in_retained_logdata_and_tx_assignment() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:52720,phase:1,pass,logdata:'req=%{REQUEST_HEADERS_NAMES:X-Fruit}',setvar:TX.request_name=%{REQUEST_HEADERS_NAMES:X-Fruit}\"\n",
        "SecRule TX:request_name \"@streq X-Fruit\" \"id:52721,phase:1,pass,logdata:'tx=%{TX.request_name}'\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"X-Fruit",
        value: b"plum",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.message_logdata_bytes(0), Some(b"req=X-Fruit".as_slice()));
    assert_eq!(tx.message_logdata_bytes(1), Some(b"tx=X-Fruit".as_slice()));

    let other = [Header {
        name: b"X-Pear",
        value: b"X-Fruit",
    }];
    let mut fresh = rules.transaction(Request::new("GET").with_headers(&other));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.message_logdata_bytes(0), Some(b"req=".as_slice()));
    assert_eq!(fresh.message_logdata_bytes(1), None);
}

#[test]

fn retained_metadata_interpolates_attached_response_header_member() {
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verification/gaps/T1176-native/",
    );
    for (file, field) in [
        ("msg.conf", "msg"),
        ("logdata.conf", "logdata"),
        ("tag.conf", "tag"),
    ] {
        let rules = Engine.load_file(format!("{fixture}{file}")).unwrap();
        let value = |method: &'static str, fruit: Option<&'static [u8]>| {
            let headers = fruit.map(|value| {
                [Header {
                    name: b"X-Fruit",
                    value,
                }]
            });
            let request = match &headers {
                Some(headers) => {
                    Request::with_uri(method.as_bytes(), b"/other").with_response_headers(headers)
                }
                None => Request::with_uri(method.as_bytes(), b"/other"),
            };
            let mut tx = rules.transaction(request);
            tx.process_response_headers().unwrap();
            tx.messages().first().cloned()
        };
        let matching = value("GET", Some(b"apple")).unwrap();
        let fresh = value("GET", Some(b"pear")).unwrap();
        let literal = value("POST", Some(b"apple")).unwrap();
        let absent = value("PUT", None).unwrap();
        assert!(value("PATCH", Some(b"apple")).is_none());
        match field {
            "msg" => {
                assert_eq!(matching.message.as_deref(), Some("fruit=apple"));
                assert_eq!(fresh.message.as_deref(), Some("fruit=pear"));
                assert_eq!(literal.message.as_deref(), Some("literal"));
                assert_eq!(absent.message.as_deref(), Some("fruit="));
            }
            "logdata" => {
                assert_eq!(matching.logdata.as_deref(), Some("fruit=apple"));
                assert_eq!(fresh.logdata.as_deref(), Some("fruit=pear"));
                assert_eq!(literal.logdata.as_deref(), Some("literal"));
                assert_eq!(absent.logdata.as_deref(), Some("fruit="));
            }
            _ => {
                assert_eq!(matching.tags, ["fruit-apple"]);
                assert_eq!(fresh.tags, ["fruit-pear"]);
                assert_eq!(literal.tags, ["literal"]);
                assert_eq!(absent.tags, ["fruit-"]);
            }
        }
    }
}

#[test]
fn retained_phase_three_logdata_exposes_original_response_bytes() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verification/gaps/T1176-native/logdata.conf"
    );
    let rules = Engine.load_file(path).unwrap();
    for (fruit, expected, display) in [
        (
            b"p\xeache".as_slice(),
            b"fruit=p\xeache".as_slice(),
            "fruit=p�che",
        ),
        (
            b"p\xc3\xaache".as_slice(),
            b"fruit=p\xc3\xaache".as_slice(),
            "fruit=pêche",
        ),
        (b"".as_slice(), b"fruit=".as_slice(), "fruit="),
    ] {
        let headers = [Header {
            name: b"X-Fruit",
            value: fruit,
        }];
        let mut tx =
            rules.transaction(Request::with_uri(b"GET", b"/other").with_response_headers(&headers));
        tx.process_response_headers().unwrap();
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some(display));
        assert_eq!(tx.message_logdata_bytes(0), Some(expected));
    }
    let mut absent = rules.transaction(Request::with_uri(b"PUT", b"/other"));
    absent.process_response_headers().unwrap();
    assert_eq!(absent.messages()[0].logdata.as_deref(), Some("fruit="));
    assert_eq!(absent.message_logdata_bytes(0), Some(b"fruit=".as_slice()));
    let mut nonmatch = rules.transaction(Request::with_uri(b"PATCH", b"/other"));
    nonmatch.process_response_headers().unwrap();
    assert!(nonmatch.messages().is_empty());
    assert_eq!(nonmatch.message_logdata_bytes(0), None);
}

#[test]
fn ordinary_setvar_reads_current_rule_id_colon_alias_without_recursion() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_URI \"@streq /fruit\" \"id:41991,rev:'007',phase:1,pass,setvar:TX.value=%{RULE:id},setvar:TX.combo=ID%{RULE:id}REV%{RULE:rev}\"\n",
        "SecRule TX:value \"@streq 41991\" \"id:41992,phase:1,deny,status:451\"\n",
        "SecRule TX:combo \"@streq ID41991REV007\" \"id:41993,phase:1,deny,status:452\"\n",
    )).unwrap();
    let mut first = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    assert_eq!(
        first.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 41992
        }
    );
    assert_eq!(first.tx_get("value").unwrap(), Some(&b"41991"[..]));
    assert_eq!(first.tx_get("combo").unwrap(), Some(&b"ID41991REV007"[..]));
    let mut miss = rules.transaction(Request::with_uri(b"POST", b"/other"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    assert_eq!(
        fresh.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 41992
        }
    );
}

/// Keeps the exact public GAP-0001 input as a positive engine regression.
#[test]
fn gap_0001_exact_fixture_loads_and_records_message_on_matching_transaction() {
    let source = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:11,phase:1,deny,status:402,log,msg:'paired diagnostic'\"";
    let rules = Engine.load(source).unwrap();

    let mut post = rules.transaction(Request::new("POST"));
    assert_eq!(
        post.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 402,
            rule_id: 11
        }
    );
    assert_eq!(post.messages().len(), 1);
    assert_eq!(post.messages()[0].rule_id, 11);
    assert_eq!(
        post.messages()[0].message.as_deref(),
        Some("paired diagnostic")
    );
    assert_eq!(post.messages()[0].logdata, None);
    assert_eq!(post.message_contexts()[0].phase, 1);
    assert_ne!(post.message_contexts()[0].transaction_id, 0);
    assert_eq!(
        post.message_contexts()[0].decision,
        modsec::RuleMessageDecision::Deny
    );
    assert_eq!(post.message_contexts()[0].status, Some(402));
    assert_eq!(post.message_contexts()[0].origin, None);
    assert_eq!(
        post.message_match_reason(0),
        Some(&MatchReason::RequestMethodEquals {
            method: b"POST".to_vec(),
            expected: b"POST".to_vec(),
        })
    );

    let mut get = rules.transaction(Request::new("GET"));
    assert_eq!(get.process_request_headers().unwrap(), Outcome::Continue);
    assert!(get.messages().is_empty());
}

#[test]
fn included_rule_message_origin_uses_declaration_identity_and_source_line() {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("modsec-message-origin-{unique}"));
    fs::create_dir_all(&dir).unwrap();
    let main = dir.join("main.conf");
    let child = dir.join("child.conf");
    fs::write(&child, "SecRuleEngine On\n# declaration follows\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1701,phase:1,deny,status:417,msg:'origin'\"\n").unwrap();
    fs::write(&main, "Include child.conf\n").unwrap();

    let rules = Engine.load_file(&main).unwrap();
    let expected = rules.rule_origin(1701).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 417,
            rule_id: 1701
        }
    );
    let message = &tx.messages()[0];
    let context = &tx.message_contexts()[0];
    assert_eq!(context.transaction_id, tx.observer_transaction_id());
    let actual = context.origin.as_ref().unwrap();
    assert_eq!(actual.path, expected.path());
    assert_eq!(actual.line, expected.line());
    assert_eq!(actual.path, child);
    assert_eq!(actual.line, 3);
    fs::remove_dir_all(dir).unwrap();
    assert_eq!(message.rule_id, 1701);
}

#[test]
fn secaction_message_origin_survives_overlap_with_pending_chain() {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("modsec-secaction-origin-{unique}"));
    fs::create_dir_all(&dir).unwrap();
    let source = dir.join("rules.conf");
    fs::write(
        &source,
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:1801,phase:1,pass,chain,msg:'starter'\"\nSecAction \"id:1802,phase:1,pass,log,msg:'intervening'\"\nSecAction \"id:1803,phase:1,pass,log,msg:'second'\"\nSecRule ARGS:fruit \"@streq apple\" \"phase:1,log,msg:'child'\"\n",
    )
    .unwrap();

    let rules = Engine.load_file(&source).unwrap();
    let mut hit = rules.transaction(Request::with_uri(b"GET", b"/?fruit=apple"));
    assert_eq!(hit.process_request_headers().unwrap(), Outcome::Continue);
    for (id, line) in [(1802, 3), (1803, 4)] {
        let message = hit
            .messages()
            .iter()
            .find(|message| message.rule_id == id)
            .unwrap();
        let context = hit
            .message_contexts()
            .iter()
            .zip(hit.messages())
            .find_map(|(context, candidate)| (candidate.rule_id == id).then_some(context))
            .unwrap();
        assert_eq!(
            message.message.as_deref(),
            Some(if id == 1802 { "intervening" } else { "second" })
        );
        let origin = context.origin.as_ref().unwrap();
        assert_eq!(origin.path, source);
        assert_eq!(origin.line, line);
    }

    let mut miss = rules.transaction(Request::with_uri(b"GET", b"/?fruit=pear"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    let action = miss
        .messages()
        .iter()
        .position(|message| message.rule_id == 1802)
        .unwrap();
    assert_eq!(
        miss.message_contexts()[action]
            .origin
            .as_ref()
            .unwrap()
            .line,
        3
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn ordinary_msg_projection_preserves_transaction_phase_and_effective_decision() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:12,phase:1,pass,msg:'ordinary'\"",
        )
        .unwrap();
    let mut transaction = rules.transaction(Request::new("POST"));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Continue
    );
    let record = &transaction.messages()[0];
    assert_eq!(
        transaction.message_contexts()[0].decision,
        modsec::RuleMessageDecision::Ordinary
    );
    assert_eq!(record.message.as_deref(), Some("ordinary"));
}

#[test]
fn nolog_suppresses_saved_message_but_observer_reports_effective_rule_decision() {
    use modsec::{Observer, PhaseEvent, PhaseObservation, RuleObservation};
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Debug, Default)]
    struct Events(Arc<Mutex<Vec<RuleObservation>>>);
    impl Observer for Events {
        fn on_phase(&self, _: PhaseEvent) {}
        fn on_rule_context(&self, event: RuleObservation) {
            self.0.lock().unwrap().push(event);
        }
        fn on_phase_context(&self, _: PhaseObservation) {}
    }

    let events = Events::default();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:1702,phase:1,deny,status:416,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:1703,phase:1,deny,status:415,nolog\"\n",
        ))
        .unwrap()
        .with_phase_observer(events.clone());
    let mut post = rules.transaction(Request::new("POST"));
    let id = post.observer_transaction_id();
    assert_eq!(
        post.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 416,
            rule_id: 1702
        }
    );
    assert!(post.messages().is_empty());
    assert!(post.message_contexts().is_empty());
    assert_eq!(
        events.0.lock().unwrap().as_slice(),
        &[RuleObservation {
            transaction_id: id,
            phase: 1,
            rule: modsec::RuleEvent {
                rule_id: 1702,
                matched: true,
                intervention: Some(416)
            },
        }]
    );
}

#[test]
fn reason_belongs_to_saved_record_even_without_msg_text() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:14,phase:1,pass,log\"\n",
        )
        .unwrap();
    let mut post = rules.transaction(Request::new("POST"));
    assert_eq!(post.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(post.messages().len(), 1);
    assert_eq!(post.messages()[0].message, None);
    assert_eq!(
        post.message_match_reason(0),
        Some(&MatchReason::RequestMethodEquals {
            method: b"POST".to_vec(),
            expected: b"POST".to_vec(),
        })
    );

    let mut get = rules.transaction(Request::new("GET"));
    assert_eq!(get.process_request_headers().unwrap(), Outcome::Continue);
    assert!(get.messages().is_empty());
}

#[test]
fn transformed_method_reason_retains_original_and_compared_bytes() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq FUJI\" \"id:15,phase:1,pass,log,t:uppercase\"\n",
        )
        .unwrap();
    let mut transaction = rules.transaction(Request::new("fuji"));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(transaction.messages().len(), 1);
    assert_eq!(
        transaction.message_match_reason(0),
        Some(&MatchReason::RequestMethodMatch {
            subject_name: "REQUEST_METHOD".into(),
            original: b"fuji".to_vec(),
            transformed: b"FUJI".to_vec(),
            operator: "@streq".into(),
            operand: b"FUJI".to_vec(),
        })
    );
}

#[test]
fn contains_method_reason_and_controls_are_transaction_local() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@contains apple\" \"id:1501,phase:1,pass,msg:'contains'\"\n",
            "SecAction \"id:1502,phase:1,pass,msg:'later'\"\n",
        ))
        .unwrap();
    for (method, expected) in [(b"pineapple".as_slice(), true), (b"pear", false)] {
        let mut tx = rules.transaction(Request::new(std::str::from_utf8(method).unwrap()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), if expected { 2 } else { 1 });
        if expected {
            assert_eq!(
                tx.message_match_reason(0),
                Some(&MatchReason::RequestMethodMatch {
                    subject_name: "REQUEST_METHOD".into(),
                    original: method.to_vec(),
                    transformed: method.to_vec(),
                    operator: "@contains".into(),
                    operand: b"apple".to_vec(),
                })
            );
        }
        assert_eq!(tx.message_match_reason(tx.messages().len() - 1), None);
    }
}

#[test]
fn method_match_reason_survives_macro_expanded_tx_setvar_actions() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:1510,phase:1,pass,nolog,setvar:TX.kind=fruit\"\n",
            "SecRule REQUEST_METHOD \"@contains apple\" \"id:1511,phase:1,pass,msg:'fruit method',setvar:TX.%{TX.kind}_seen=matched\"\n",
            "SecRule TX:fruit_seen \"@streq matched\" \"id:1512,phase:1,pass,msg:'destination readback'\"\n",
        ))
        .unwrap();

    let mut transaction = rules.transaction(Request::new("pineapple"));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        transaction.tx_get("fruit_seen").unwrap(),
        Some(b"matched".as_slice())
    );
    assert_eq!(transaction.messages().len(), 2);
    assert_eq!(
        transaction.message_match_reason(0),
        Some(&MatchReason::RequestMethodMatch {
            subject_name: "REQUEST_METHOD".into(),
            original: b"pineapple".to_vec(),
            transformed: b"pineapple".to_vec(),
            operator: "@contains".into(),
            operand: b"apple".to_vec(),
        })
    );
    assert_eq!(transaction.message_match_reason(1), None);
}

#[test]
fn revision_metadata_is_retained_per_rule_and_last_occurrence_wins() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:1101,phase:1,pass,msg:'red apple',rev:'r one',rev:r2\"\n",
        "SecAction \"id:1102,phase:1,pass,msg:'green pear',rev:0007\"\n",
        "SecAction \"id:1103,phase:1,pass,msg:'plain plum'\"\n",
    )).unwrap();
    let mut post = rules.transaction(Request::new("POST"));
    post.process_request_headers().unwrap();
    assert_eq!(
        post.messages()
            .iter()
            .map(|m| m.revision.as_deref())
            .collect::<Vec<_>>(),
        [Some("r2"), Some("0007"), None]
    );
    assert_eq!(post.messages()[0].rule_id, 1101);
    assert_eq!(post.messages()[0].message.as_deref(), Some("red apple"));
    let mut get = rules.transaction(Request::new("GET"));
    get.process_request_headers().unwrap();
    assert_eq!(
        get.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [1102, 1103]
    );
    assert_eq!(get.messages()[0].revision.as_deref(), Some("0007"));
}

#[test]
fn ordinary_setvar_reads_only_its_own_rule_revision() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1160,phase:1,pass,rev:'Fruit-R1',setvar:TX.current=%{RULE:rev}\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1161,phase:1,pass,rev:0007,setvar:TX.zero=%{RULE:rev}\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1164,phase:1,pass,rev:0008,setvar:TX.upper=%{RULE:REV},setvar:TX.upper_dot=%{RULE.REV},setvar:TX.dot=%{RULE.rev},setvar:TX.lower=%{rule.rev}\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1162,phase:1,pass,setvar:TX.absent=%{RULE:rev}\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1163,phase:1,pass,msg:'readback',logdata:'%{TX.current}|%{TX.zero}|%{TX.absent}|%{TX.upper}|%{TX.upper_dot}|%{TX.dot}|%{TX.lower}'\"\n",
    )).unwrap();
    let mut get = rules.transaction(Request::new("GET"));
    get.process_request_headers().unwrap();
    assert_eq!(
        get.messages().last().unwrap().logdata.as_deref(),
        Some("Fruit-R1|0007||||0008|0008")
    );
    let mut post = rules.transaction(Request::new("POST"));
    post.process_request_headers().unwrap();
    assert!(post.messages().is_empty());

    let mut second_get = rules.transaction(Request::new("GET"));
    second_get.process_request_headers().unwrap();
    assert_eq!(
        second_get.messages().last().unwrap().logdata.as_deref(),
        Some("Fruit-R1|0007||||0008|0008")
    );
}

#[test]
fn logdata_expands_current_rule_revision_for_retained_rules() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1190,phase:1,pass,rev:007,logdata:'%{RULE:rev}|%{RULE.rev}'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1191,phase:1,pass,logdata:'[%{RULE:rev}]'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:1193,phase:1,pass,rev:miss,logdata:'miss:%{RULE:rev}'\"\n",
    )).unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some("|"));
        assert_eq!(tx.messages()[1].logdata.as_deref(), Some("[]"));
        assert_eq!(
            tx.messages()
                .iter()
                .map(|message| message.rule_id)
                .collect::<Vec<_>>(),
            [1190, 1191]
        );
    }
    let mut miss = rules.transaction(Request::new("GET"));
    miss.process_request_headers().unwrap();
    assert!(
        miss.messages()
            .iter()
            .all(|message| message.rule_id != 1193)
    );
    let invalid = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1192,phase:1,pass,logdata:'%{unterminated'\"\n",
    ));
    // Native rejects an unfinished runtime-string token while loading.
    assert!(invalid.is_err());
}

#[test]
fn current_rule_revision_is_a_scalar_rule_target() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RULE:rev \"@streq fruit-r1\" \"id:1167,phase:1,pass,rev:fruit-r1,msg:'revision matched'\"\n",
            "SecRule RULE:rev \"@streq 007\" \"id:1168,phase:1,pass,rev:7,msg:'padded revision did not match'\"\n",
            "SecRule RULE:rev \"@streq absent\" \"id:1169,phase:1,pass,msg:'missing revision matched'\"\n",
            "SecRule RULE:REV \"@streq upper\" \"id:1170,phase:1,pass,rev:upper,msg:'upper alias matched'\"\n",
            "SecRule rule:rev \"@streq lower\" \"id:1171,phase:1,pass,rev:lower,msg:'lower alias matched'\"\n",
        ))
        .unwrap();
    let mut transaction = rules.transaction(Request::new("GET"));
    transaction.process_request_headers().unwrap();
    assert_eq!(
        transaction
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [1167, 1170, 1171]
    );
}

#[test]
fn current_rule_revision_matches_exact_own_value_without_inheritance() {
    // Native v3.0.17's RULE:rev subject reads the subject rule's own revision,
    // not the preceding matched rule's metadata. Keep a later marker rule to
    // prove both successful and unsuccessful subjects continue evaluation.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:1170,phase:1,pass,rev:pear,msg:'prior'\"\n",
            "SecRule RULE:rev \"@streq plum\" \"id:1171,phase:1,pass,rev:plum,setvar:TX.hit=1,msg:'own revision'\"\n",
            "SecRule TX:hit \"@streq 1\" \"id:1172,phase:1,pass,msg:'hit marker'\"\n",
            "SecRule RULE:rev \"@streq 007\" \"id:1173,phase:1,pass,rev:007,msg:'padded exact'\"\n",
            "SecRule RULE:rev \"@streq 7\" \"id:1174,phase:1,pass,rev:7,msg:'plain exact'\"\n",
            "SecRule RULE:rev \"@streq pear\" \"id:1175,phase:1,pass,msg:'inherited revision'\"\n",
            "SecRule RULE:rev \"@rx .*\" \"id:1176,phase:1,pass,msg:'absent is a value'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:1177,phase:1,pass,msg:'tail'\"\n",
        ))
        .unwrap();
    let mut transaction = rules.transaction(Request::new("GET"));
    transaction.process_request_headers().unwrap();
    assert_eq!(
        transaction
            .messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [1170, 1171, 1172, 1173, 1174, 1177]
    );
}

#[test]
fn ordinary_setvar_keeps_macro_looking_revision_bytes_literal() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:1165,phase:1,pass,rev:'%{TX.fruit}',setvar:TX.fruit=apple,setvar:TX.revision=%{RULE:rev}\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:1166,phase:1,pass,msg:'revision-bytes',logdata:'[%{TX.revision}]'\"\n",
        ))
        .unwrap();
    let mut get = rules.transaction(Request::new("GET"));
    get.process_request_headers().unwrap();
    assert_eq!(get.messages()[1].logdata.as_deref(), Some("[%{TX.fruit}]"));
}

#[test]
fn descriptive_metadata_action_names_are_ascii_case_insensitive() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:1141,phase:1,pass,MsG:'red apple',LoGdAtA:'orchard',TaG:'fruit:red',TAG:'color:red',VeR:'v1',SeVeRiTy:CrItIcAl\"\n",
        "SecAction \"id:1142,phase:1,pass,MSG:'green pear',LOGDATA:'basket',TAG:'fruit:green',VER:'v2',SEVERITY:WaRnInG\"\n",
    )).unwrap();
    let mut post = rules.transaction(Request::new("POST"));
    post.process_request_headers().unwrap();
    let messages = post.messages();
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[0].rule_id, 1141);
    assert_eq!(messages[0].message.as_deref(), Some("red apple"));
    assert_eq!(messages[0].logdata.as_deref(), Some("orchard"));
    assert_eq!(messages[0].tags, ["fruit:red", "color:red"]);
    assert_eq!(messages[0].version.as_deref(), Some("v1"));
    assert_eq!(messages[0].severity, Some(modsec::Severity::Critical));
    assert_eq!(messages[1].rule_id, 1142);
    assert_eq!(messages[1].message.as_deref(), Some("green pear"));
    assert_eq!(messages[1].logdata.as_deref(), Some("basket"));
    assert_eq!(messages[1].tags, ["fruit:green"]);
    assert_eq!(messages[1].version.as_deref(), Some("v2"));
    assert_eq!(messages[1].severity, Some(modsec::Severity::Warning));
}

#[test]
fn mixed_case_metadata_does_not_make_other_action_names_case_insensitive() {
    let error = Engine
        .load("SecRuleEngine On\nSecAction \"id:1143,phase:1,pass,LoGdAta:'x',UnknownAction\"\n")
        .unwrap_err();
    assert!(error.to_string().contains("UnknownAction"));
}

#[test]
fn logdata_and_tags_expand_tx_at_message_time_within_each_transaction() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1150,phase:1,pass,setvar:TX.label=before\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1151,phase:1,pass,logdata:'prior-%{TX.label}',tag:'fruit:%{TX.label}',setvar:TX.label=after,tag:'again:%{TX.label}',tag:'again:%{TX.label}'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:1152,phase:1,pass,logdata:'missing-%{TX.label}',tag:'fruit:%{TX.label}'\"\n",
    )).unwrap();
    let mut first = rules.transaction(Request::new("GET"));
    first.process_request_headers().unwrap();
    let record = first.messages().iter().find(|m| m.rule_id == 1151).unwrap();
    assert_eq!(record.logdata.as_deref(), Some("prior-after"));
    assert_eq!(record.tags, ["fruit:after", "again:after", "again:after"]);

    let mut second = rules.transaction(Request::new("POST"));
    second.process_request_headers().unwrap();
    let record = second
        .messages()
        .iter()
        .find(|m| m.rule_id == 1152)
        .unwrap();
    assert_eq!(record.logdata.as_deref(), Some("missing-"));
    assert_eq!(record.tags, ["fruit:"]);
}

#[test]
fn logdata_reads_current_keyed_global_value_after_same_rule_assignment() {
    use modsec::collections::GlobalCollection;

    let global = GlobalCollection::new();
    let host = global.bind();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:215110,phase:1,initcol:global=fruit,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:215111,phase:1,pass,log,msg:'label',setvar:GLOBAL.label=apple,logdata:'label=%{GLOBAL.label}'\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:215112,phase:1,pass,log,msg:'label',logdata:'label=%{GLOBAL.label}'\"\n",
            "SecRule REQUEST_METHOD \"@streq PUT\" \"id:215115,phase:1,pass,log,msg:'label',logdata:'label=%{GLOBAL.label}'\"\n",
        ))
        .unwrap()
        .with_global_state(&global);

    let mut absent = rules.transaction(Request::new("PUT"));
    absent.process_request_headers().unwrap();
    assert_eq!(absent.messages()[0].logdata.as_deref(), Some("label="));

    let mut first = rules.transaction(Request::new("GET"));
    assert_eq!(first.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(first.messages()[0].logdata.as_deref(), Some("label=apple"));
    assert_eq!(
        host.get_for("fruit", "label").unwrap(),
        Some(b"apple".to_vec())
    );

    // A second transaction in the same ruleset reads the existing value.
    let mut readback = rules.transaction(Request::new("POST"));
    assert_eq!(
        readback.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        readback.messages()[0].logdata.as_deref(),
        Some("label=apple")
    );

    // Same-key overwrite is visible to retained logdata, and other keys stay isolated.
    let replacement = Engine
        .load("SecRuleEngine On\nSecAction \"id:215113,phase:1,initcol:global=fruit,pass,nolog\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:215114,phase:1,pass,log,msg:'label',setvar:GLOBAL.label=pear,logdata:'label=%{GLOBAL.label}'\"\n")
        .unwrap()
        .with_global_state(&global);
    let mut overwrite = replacement.transaction(Request::new("GET"));
    overwrite.process_request_headers().unwrap();
    assert_eq!(
        overwrite.messages()[0].logdata.as_deref(),
        Some("label=pear")
    );
    assert_eq!(
        host.get_for("fruit", "label").unwrap(),
        Some(b"pear".to_vec())
    );
    assert_eq!(host.get_for("berry", "label").unwrap(), None);

    // A different selected key does not borrow the value.
    let berry_rules = Engine
        .load("SecRuleEngine On\nSecAction \"id:215116,phase:1,initcol:global=berry,pass,nolog\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:215117,phase:1,pass,log,msg:'label',logdata:'label=%{GLOBAL.label}'\"\n")
        .unwrap()
        .with_global_state(&global);
    let mut other_key = berry_rules.transaction(Request::new("GET"));
    other_key.process_request_headers().unwrap();
    assert_eq!(other_key.messages()[0].logdata.as_deref(), Some("label="));
}

#[test]
fn logdata_global_readback_after_ordinary_assignment_and_static_control() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_URI \"@streq /seed\" \"id:78411,phase:1,pass,nolog,setvar:GLOBAL.label=apple\"\n",
            "SecRule REQUEST_URI \"@streq /seed\" \"id:78412,phase:1,pass,log,msg:'macro-readback',logdata:'label=%{GLOBAL.label}'\"\n",
            "SecRule REQUEST_URI \"@streq /control\" \"id:78413,phase:1,pass,log,msg:'static-control',logdata:'label=STATIC-MARKER'\"\n",
        ))
        .unwrap();

    let mut seed = rules.transaction(Request::with_uri(b"GET", b"/seed"));
    assert_eq!(seed.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(seed.messages().len(), 1);
    assert_eq!(seed.messages()[0].rule_id, 78412);
    assert_eq!(
        seed.messages()[0].message.as_deref(),
        Some("macro-readback")
    );
    assert_eq!(seed.messages()[0].logdata.as_deref(), Some("label=apple"));

    let mut control = rules.transaction(Request::with_uri(b"GET", b"/control"));
    assert_eq!(
        control.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(control.messages().len(), 1);
    assert_eq!(control.messages()[0].rule_id, 78413);
    assert_eq!(
        control.messages()[0].logdata.as_deref(),
        Some("label=STATIC-MARKER")
    );
}

#[test]
fn retained_message_and_logdata_expand_bound_global_members_with_fresh_and_missing_controls() {
    use modsec::collections::GlobalCollection;

    let global = GlobalCollection::new();
    let _host = global.bind();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAuditEngine Off\n",
            "SecAction \"id:125700,phase:1,pass,nolog,initcol:global=fruit\"\n",
            "SecRule REQUEST_URI \"@streq /seed\" \"id:125701,phase:1,pass,nolog,setvar:GLOBAL.label=apple,setvar:TX.label=peach\"\n",
            "SecAction \"id:125702,phase:1,pass,log,msg:'G=[%{GLOBAL.label}] M=[%{GLOBAL.missing}] T=[%{TX.label}]',logdata:'G=[%{GLOBAL.label}] M=[%{GLOBAL.missing}] T=[%{TX.label}]'\"\n",
            "SecRule GLOBAL:label \"@streq apple\" \"id:125703,phase:1,pass,log,msg:'direct-global-apple'\"\n",
            "SecRule TX:label \"@streq peach\" \"id:125704,phase:1,pass,log,msg:'direct-tx-peach'\"\n",
        ))
        .unwrap()
        .with_global_state(&global);

    for (uri, expected, sees_global, sees_tx) in [
        (b"/fresh".as_slice(), "G=[] M=[] T=[]", false, false),
        (b"/seed".as_slice(), "G=[apple] M=[] T=[peach]", true, true),
        (b"/fresh".as_slice(), "G=[apple] M=[] T=[]", true, false),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let retained = tx.messages().iter().find(|m| m.rule_id == 125702).unwrap();
        assert_eq!(retained.message.as_deref(), Some(expected));
        assert_eq!(retained.logdata.as_deref(), Some(expected));
        assert_eq!(
            tx.messages()
                .iter()
                .any(|m| m.message.as_deref() == Some("direct-global-apple")),
            sees_global,
        );
        assert_eq!(
            tx.messages()
                .iter()
                .any(|m| m.message.as_deref() == Some("direct-tx-peach")),
            sees_tx,
        );
    }
}

#[test]
fn logdata_observes_same_rule_tx_write_like_native_v317() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1153,phase:1,pass,msg:'literal-msg=%{TX.berry}',logdata:'literal-log=%{TX.berry}',setvar:TX.berry=grape\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    let record = &tx.messages()[0];
    assert_eq!(record.message.as_deref(), Some("literal-msg=grape"));
    assert_eq!(record.logdata.as_deref(), Some("literal-log=grape"));
}

#[test]
fn highest_severity_macro_tracks_minimum_and_is_transaction_local() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1170,phase:1,pass,log,msg:'four=%{HIGHEST_SEVERITY}',severity:4\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1171,phase:1,pass,log,msg:'two=%{HIGHEST_SEVERITY}',severity:2\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1172,phase:1,pass,log,msg:'six=%{HIGHEST_SEVERITY}',severity:6\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1173,phase:1,pass,log,msg:'warning=%{HIGHEST_SEVERITY}',severity:WARNING\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1174,phase:1,pass,log,msg:'later=%{HIGHEST_SEVERITY}'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:1175,phase:1,pass,log,msg:'fresh=%{HIGHEST_SEVERITY}'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages()
            .iter()
            .map(|m| m.message.as_deref())
            .collect::<Vec<_>>(),
        [
            Some("four=4"),
            Some("two=2"),
            Some("six=2"),
            Some("warning=2"),
            Some("later=2")
        ]
    );
    let mut fresh = rules.transaction(Request::new("POST"));
    fresh.process_request_headers().unwrap();
    fresh.process_request_headers().unwrap();
    assert_eq!(fresh.messages()[0].message.as_deref(), Some("fresh=255"));
}

#[test]
fn highest_severity_is_an_ordinary_target_and_tracks_only_matched_rules() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1180,phase:1,pass,log,msg:'high',severity:WARNING\"\n",
        "SecRule HIGHEST_SEVERITY \"@eq 4\" \"id:1181,phase:1,pass,log,msg:'numeric marker',severity:2\"\n",
        "SecRule HIGHEST_SEVERITY \"@streq 2\" \"id:1182,phase:1,pass,log,msg:'string marker'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:1183,phase:1,pass,log,msg:'fresh=%{HIGHEST_SEVERITY}'\"\n",
    )).unwrap();
    let mut get = rules.transaction(Request::new("GET"));
    get.process_request_headers().unwrap();
    assert_eq!(
        get.messages()
            .iter()
            .map(|m| m.message.as_deref())
            .collect::<Vec<_>>(),
        [Some("high"), Some("numeric marker"), Some("string marker")]
    );
    assert_eq!(get.messages()[0].severity, Some(Severity::Warning));
    assert_eq!(get.messages()[1].severity, Some(Severity::Numeric(2)));

    let mut post = rules.transaction(Request::new("POST"));
    post.process_request_headers().unwrap();
    assert_eq!(post.messages()[0].message.as_deref(), Some("fresh=255"));
    assert_eq!(post.messages().len(), 1);
}

#[test]
fn logdata_and_tags_observe_same_rule_tx_write_in_either_action_order() {
    for (id, actions) in [
        (
            1154,
            "logdata:'literal-log=%{TX.berry}',tag:'literal-tag=%{TX.berry}',setvar:TX.berry=grape",
        ),
        (
            1155,
            "setvar:TX.berry=grape,logdata:'literal-log=%{TX.berry}',tag:'literal-tag=%{TX.berry}'",
        ),
    ] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,pass,{actions}\"\n"
            ))
            .unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        let record = &tx.messages()[0];
        assert_eq!(record.logdata.as_deref(), Some("literal-log=grape"));
        assert_eq!(record.tags, ["literal-tag=grape"]);
    }
}

#[test]
fn metadata_expansion_distinguishes_surviving_and_deleted_tx_labels() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1160,phase:1,pass,setvar:TX.fruit=apple\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1161,phase:1,pass,logdata:'survivor=%{TX.fruit}',tag:'fruit:%{TX.fruit}'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:1162,phase:1,pass,setvar:TX.fruit=pear\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:1163,phase:1,pass,setvar:!TX.fruit\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:1164,phase:1,pass,logdata:'deleted=%{TX.fruit}',tag:'fruit:%{TX.fruit}'\"\n",
    )).unwrap();

    let mut get = rules.transaction(Request::new("GET"));
    get.process_request_headers().unwrap();
    let surviving = get.messages().iter().find(|m| m.rule_id == 1161).unwrap();
    assert_eq!(surviving.logdata.as_deref(), Some("survivor=apple"));
    assert_eq!(surviving.tags, ["fruit:apple"]);

    // POST seeds and deletes the label within this transaction before the
    // observation, proving deletion rather than merely testing absence.
    let mut post = rules.transaction(Request::new("POST"));
    post.process_request_headers().unwrap();
    let deleted = post.messages().iter().find(|m| m.rule_id == 1164).unwrap();
    assert_eq!(deleted.logdata.as_deref(), Some("deleted="));
    assert_eq!(deleted.tags, ["fruit:"]);
    assert!(post.messages().iter().all(|m| m.rule_id != 1160));
    assert!(post.messages().iter().any(|m| m.rule_id == 1162));
    assert!(post.messages().iter().any(|m| m.rule_id == 1163));
}

#[test]
fn logdata_and_tags_preserve_benign_accented_tx_bytes_and_empty_values() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1156,phase:1,pass,setvar:TX.label=café\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:1157,phase:1,pass,logdata:'fruit=%{TX.label}',tag:'fruit:%{TX.label}'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:1158,phase:1,pass,logdata:'fruit=%{TX.label}',tag:'fruit:%{TX.label}'\"\n",
    )).unwrap();
    let mut populated = rules.transaction(Request::new("GET"));
    populated.process_request_headers().unwrap();
    let record = populated
        .messages()
        .iter()
        .find(|m| m.rule_id == 1157)
        .unwrap();
    assert_eq!(record.logdata.as_deref(), Some("fruit=café"));
    assert_eq!(record.tags, ["fruit:café"]);

    let mut absent = rules.transaction(Request::new("POST"));
    absent.process_request_headers().unwrap();
    let record = absent
        .messages()
        .iter()
        .find(|m| m.rule_id == 1158)
        .unwrap();
    assert_eq!(record.logdata.as_deref(), Some("fruit="));
    assert_eq!(record.tags, ["fruit:"]);
}

#[test]
fn malformed_metadata_macro_returns_transaction_error() {
    // Preserve this regression entry point, but enforce native's earlier error
    // boundary: malformed label macros never produce an executable ruleset.
    let result = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:1159,phase:1,pass,logdata:'fruit=%{TX.label',tag:'fruit:%{TX.label'\"\n");
    assert!(result.is_err());
}

#[test]
fn revision_requires_a_nonempty_value() {
    for directive in [
        "SecAction \"id:1,phase:1,rev\"",
        "SecAction \"id:1,phase:1,rev:''\"",
    ] {
        assert!(
            Engine
                .load(&format!("SecRuleEngine On\n{directive}\n"))
                .is_err()
        );
    }
}

#[test]
fn unconditional_actions_publish_metadata_and_respect_nolog_in_source_order() {
    let source = concat!(
        "SecRuleEngine On\nSecAuditEngine RelevantOnly\n",
        "SecAction \"id:801,phase:1,msg:'red apple',tag:'fruit:red',tag:'color:red',ver:'local-1',severity:CRITICAL,logdata:'orchard',pass\"\n",
        "SecAction \"id:802,phase:1,nolog,msg:'hidden banana',tag:'fruit:yellow',pass\"\n",
        "SecAction \"id:803,phase:1,log,msg:'green pear',severity:4,pass\"\n",
    );
    let rules = Engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(tx.messages()[0].rule_id, 801);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("red apple"));
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("orchard"));
    assert_eq!(tx.messages()[0].tags, ["fruit:red", "color:red"]);
    assert_eq!(tx.messages()[0].version.as_deref(), Some("local-1"));
    assert_eq!(tx.messages()[0].severity, Some(modsec::Severity::Critical));
    assert_eq!(tx.messages()[1].rule_id, 803);
    assert_eq!(
        tx.messages()[1].severity,
        Some(modsec::Severity::Numeric(4))
    );
    let mut next = rules.transaction(Request::new("POST"));
    assert_eq!(next.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(next.messages().len(), 2);
}

#[test]
fn secaction_log_and_nolog_follow_last_action_in_source_order() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:830,phase:1,nolog,log,msg:'red apple',pass\"\n",
            "SecAction \"id:831,phase:1,log,nolog,msg:'green pear',pass\"\n",
            "SecAction \"id:832,phase:1,nolog,log,nolog,log,msg:'yellow plum',pass\"\n",
            "SecAction \"id:833,phase:1,pass,msg:'neighbor',log\"\n",
        ))
        .unwrap();
    let mut first = rules.transaction(Request::new("GET"));
    assert_eq!(first.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        first
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [830, 832, 833]
    );

    let mut independent = rules.transaction(Request::new("POST"));
    assert_eq!(
        independent.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        independent
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [830, 832, 833]
    );
}

#[test]
fn secaction_inherits_phase_default_log_unless_explicitly_overridden() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction \"phase:1,pass,nolog\"\n",
        "SecDefaultAction \"phase:2,pass,log\"\n",
        "SecAction \"id:917419,phase:1,pass,msg:'kumquat'\"\n",
        "SecAction \"id:917420,phase:1,log,msg:'apple'\"\n",
        "SecAction \"id:917421,phase:1,nolog,msg:'pear'\"\n",
        "SecAction \"id:917422,phase:2,pass,msg:'medlar'\"\n",
        "SecAction \"id:917424,phase:1,auditlog,msg:'audit override'\"\n",
        "SecAction \"id:917425,phase:1,noauditlog,msg:'noaudit override'\"\n",
        "SecAction \"id:917426,phase:1,auditlog,noauditlog,msg:'last audit control'\"\n",
        "SecAction \"id:917427,phase:1,noauditlog,auditlog,msg:'last audit enable'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:917423,phase:1,pass,msg:'rule default contrast'\"\n",
    )).unwrap();
    let mut hit = rules.transaction(Request::new("GET"));
    assert_eq!(hit.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        hit.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [917420, 917424, 917427]
    );
    assert_eq!(hit.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        hit.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [917420, 917424, 917427, 917422]
    );
    let mut miss = rules.transaction(Request::new("POST"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        miss.messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [917420, 917424, 917427]
    );
}

#[test]
fn inherited_nolog_keeps_secaction_tx_effects_for_fresh_transactions() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction \"phase:1,pass,nolog\"\n",
        "SecAction \"id:917430,phase:1,pass,setvar:TX.fruit=pear\"\n",
        "SecRule TX:fruit \"@streq pear\" \"id:917432,phase:1,pass,log,msg:'fruit-readback',logdata:'%{TX.fruit}'\"\n",
    )).unwrap();
    for method in ["GET", "POST"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"pear".as_slice()));
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            [917432]
        );
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some("pear"));
    }
}

#[test]
fn inherited_nolog_secaction_empty_label_omits_event_but_keeps_tx_copy() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,nolog\"\n",
            "SecAction \"id:917440,phase:1,pass,msg:'inherited-label',setvar:TX.fruit=kumquat\"\n",
            "SecAction \"id:917441,phase:1,pass,log,msg:'explicit-log'\"\n",
            "SecRule TX:fruit \"@streq kumquat\" \"id:917442,phase:1,pass,log,msg:'copy=%{TX.fruit}'\"\n",
        ))
        .unwrap();

    for method in ["GET", "POST"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"kumquat".as_slice()));
        assert_eq!(
            tx.messages()
                .iter()
                .map(|message| (message.rule_id, message.message.as_deref()))
                .collect::<Vec<_>>(),
            [
                (917441, Some("explicit-log")),
                (917442, Some("copy=kumquat"))
            ]
        );
    }
}

#[test]
fn message_list_excludes_tag_only_and_keeps_later_messages() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecAuditEngine RelevantOnly\n",
            "SecAction \"id:820,phase:1,log,tag:'fruit:red',pass\"\n",
            "SecAction \"id:821,phase:1,log,tag:'fruit:empty',pass\"\n",
            "SecAction \"id:822,phase:1,tag:'fruit:ripe',msg:'visible',pass\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 822);
    assert_eq!(tx.messages()[0].tags, ["fruit:ripe"]);
}

#[test]
fn secaction_empty_message_is_rejected_but_whitespace_and_nonempty_are_preserved() {
    assert!(
        Engine
            .load("SecRuleEngine On\nSecAction \"id:821,phase:1,pass,msg:'',tag:'empty'\"\n")
            .is_err()
    );
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecAuditEngine RelevantOnly\n",
            "SecAction \"id:821,phase:1,pass,msg:' ',tag:'space'\"\n",
            "SecAction \"id:822,phase:1,pass,msg:'visible'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(tx.messages()[0].message.as_deref(), Some(" "));
    assert_eq!(tx.messages()[1].message.as_deref(), Some("visible"));
}

/// Permanent paired-report case: message records are distinct from action tags.
#[test]
fn act_message_visibility_original_four_action_case() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecAuditEngine RelevantOnly\n",
            "SecAction \"id:9001,phase:1,pass,log,msg:'logged label',tag:'alpha',tag:'beta'\"\n",
            "SecAction \"id:9002,phase:1,pass,nolog,msg:'hidden label',tag:'hidden'\"\n",
            "SecAction \"id:9003,phase:1,pass,tag:'default tag'\"\n",
            "SecAction \"id:9004,phase:1,pass,msg:'default string label'\"\n",
        ))
        .unwrap();
    for method in ["GET", "POST", "GET"] {
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/probe"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 2);
        assert_eq!(tx.messages()[0].rule_id, 9001);
        assert_eq!(tx.messages()[0].message.as_deref(), Some("logged label"));
        assert_eq!(tx.messages()[0].tags, ["alpha", "beta"]);
        assert_eq!(tx.messages()[1].rule_id, 9004);
        assert_eq!(
            tx.messages()[1].message.as_deref(),
            Some("default string label")
        );
    }
}

#[test]
fn unconditional_message_metadata_rejects_malformed_values() {
    for action in ["tag:'',", "ver:'',", "severity:violet,"] {
        let source = format!("SecRuleEngine On\\nSecAction \\\"id:810,phase:1,{action}pass\\\"\\n");
        assert!(Engine.load(&source).is_err(), "accepted {action}");
    }
}

#[test]
fn captures_messages_order_and_nolog_and_keeps_transactions_isolated() {
    let source = concat!(
        "SecRuleEngine On\nSecAuditEngine RelevantOnly\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:10,phase:1,pass,log,msg:'logged pass',logdata:'data'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:11,phase:1,deny,status:402,log,msg:'paired diagnostic'\"\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:12,phase:1,pass,nolog,msg:'hidden'\"\n",
    );
    let rules = Engine.load(source).unwrap();
    let mut get = rules.transaction(Request::new("GET"));
    assert_eq!(get.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(get.messages().len(), 1);
    assert_eq!(get.messages()[0].message.as_deref(), Some("logged pass"));
    assert_eq!(get.messages()[0].logdata.as_deref(), Some("data"));
    assert!(get.messages()[0].message.as_deref() != Some("hidden"));

    let mut post = rules.transaction(Request::new("POST"));
    assert_eq!(
        post.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 402,
            rule_id: 11
        }
    );
    assert_eq!(
        post.messages()[0].message.as_deref(),
        Some("paired diagnostic")
    );
    let put = rules.transaction(Request::new("PUT"));
    assert_eq!(put.messages().len(), 0);
    let fresh = rules.transaction(Request::new("GET"));
    assert!(fresh.messages().is_empty());
}

#[test]
fn runs_matching_pass_rules_in_order_then_stops_at_deny() {
    let source = concat!(
        "SecRuleEngine On\nSecAuditEngine RelevantOnly\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:20,phase:1,pass,log,msg:'first'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:21,phase:1,pass,log,msg:'second'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:22,phase:1,deny,status:403,log,msg:'denied'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:23,phase:1,pass,log,msg:'must not run'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:24,phase:1,pass,nolog,msg:'also not run'\"\n",
    );
    let rules = Engine.load(source).unwrap();
    let mut post = rules.transaction(Request::new("POST"));
    assert_eq!(
        post.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 22
        }
    );
    assert_eq!(
        post.messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [20, 21, 22]
    );
    assert_eq!(
        post.messages()
            .iter()
            .map(|m| m.message.as_deref())
            .collect::<Vec<_>>(),
        [Some("first"), Some("second"), Some("denied")]
    );
    let mut get = rules.transaction(Request::new("GET"));
    assert_eq!(get.process_request_headers().unwrap(), Outcome::Continue);
    assert!(get.messages().is_empty());
}

#[test]
fn malformed_msg_action_is_rejected() {
    let source =
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:1,phase:1,pass,msg:\"\n";
    assert!(Engine.load(source).is_err());
}

#[test]
fn reflects_ordered_duplicate_tags_and_version_only_for_matching_logged_rules() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecAuditEngine RelevantOnly\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:51,phase:1,pass,log,tag:'first:Ä',tag:'first:Ä',ver:'CRS-4.31'\"\n",
    )).unwrap();
    let mut post = rules.transaction(Request::new("POST"));
    post.process_request_headers().unwrap();
    assert_eq!(post.messages()[0].tags, ["first:Ä", "first:Ä"]);
    assert_eq!(post.messages()[0].version.as_deref(), Some("CRS-4.31"));
    let mut get = rules.transaction(Request::new("GET"));
    get.process_request_headers().unwrap();
    assert!(get.messages().is_empty());
}

#[test]
fn malformed_tag_and_ver_actions_are_rejected() {
    for malformed in ["tag:", "tag", "ver:", "ver"] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1,phase:1,pass,{malformed}\""
        );
        assert!(Engine.load(&source).is_err(), "accepted {malformed}");
    }
}

#[test]
fn severity_textual_and_numeric_operands_are_retained_and_validated() {
    use modsec::Severity;
    let rules = Engine.load(concat!("SecRuleEngine On\nSecAuditEngine RelevantOnly\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:71,phase:1,pass,tag:x,ver:v,severity:CRITICAL\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:72,phase:1,pass,severity:4\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:73,phase:1,pass,severity:0\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:74,phase:1,pass,severity:7\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:75,phase:1,pass,severity:8\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:76,phase:1,pass,severity:255\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:77,phase:1,pass,severity:256\"\n" )).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].severity, Some(Severity::Critical));
    assert_eq!(tx.messages()[1].severity, Some(Severity::Numeric(4)));
    assert_eq!(tx.messages()[2].severity, Some(Severity::Numeric(0)));
    assert_eq!(tx.messages()[3].severity, Some(Severity::Numeric(7)));
    assert_eq!(tx.messages()[4].severity, Some(Severity::Numeric(8)));
    assert_eq!(tx.messages()[5].severity, Some(Severity::Numeric(255)));
    assert_eq!(tx.messages()[6].severity, Some(Severity::Numeric(256)));
    for bad in ["bogus", "2147483648"] {
        let src = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1,phase:1,pass,severity:{bad}\""
        );
        assert!(Engine.load(&src).is_err(), "accepted {bad:?}");
    }
}

#[test]
fn accuracy_maturity_are_numeric_rule_message_metadata() {
    // Keep the original combined input: the first bare numeric operand owns
    // later physical source and its next apostrophe makes the document invalid.
    let source = concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:881,phase:1,pass,msg:'green apple',tag:'fruit:green',severity:4,accuracy:0,maturity:255\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:882,phase:1,pass,msg:'red apple',accuracy:-1,maturity:2147483647\"\n",
    );
    assert!(Engine.load(source).is_err());
    // Numeric projection is still checked on each original declaration, without
    // a subsequent declaration becoming part of its physical numeric token.
    for (declaration, (id, accuracy)) in source.lines().skip(1).zip([(881, 0), (882, -1)]) {
        let rules = Engine
            .load(&format!("SecRuleEngine On\n{declaration}\n"))
            .unwrap();
        for method in ["POST", "GET", "POST"] {
            let mut tx = rules.transaction(Request::new(method));
            tx.process_request_headers().unwrap();
            let matched = id == 881 || method == "POST";
            assert_eq!(tx.messages().len(), usize::from(matched));
            if matched {
                let message = &tx.messages()[0];
                assert_eq!(
                    (message.rule_id, message.accuracy, message.maturity),
                    (id, Some(accuracy), Some(0))
                );
                if id == 881 {
                    assert_eq!(message.tags, ["fruit:green"]);
                    assert_eq!(message.severity, Some(Severity::Numeric(4)));
                }
            }
        }
    }
}

#[test]
fn accuracy_maturity_first_action_wins_for_both_loader_paths() {
    // A bare numeric token owns following physical lines. Keep each numeric
    // projection fixture independent; the original combined input is retained
    // verbatim in verification/numeric-following-message and rejects natively.
    let source = concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:886,phase:1,pass,msg:'reversed action',maturity:5,accuracy:8\"\n",
        "SecAction \"id:887,phase:1,pass,msg:'repeated actions',accuracy:2,accuracy:4,maturity:3,maturity:6\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:888,phase:1,pass,msg:'reversed rule',maturity:5,accuracy:8\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:889,phase:1,pass,msg:'repeated rule',accuracy:2,accuracy:4,maturity:3,maturity:6\"\n",
    );
    let mut messages = Vec::new();
    for declaration in source.lines().skip(1) {
        let rules = Engine
            .load(&format!("SecRuleEngine On\n{declaration}\n"))
            .unwrap();
        let mut tx = rules.transaction(Request::new("POST"));
        tx.process_request_headers().unwrap();
        messages.extend_from_slice(tx.messages());
    }
    assert_eq!(messages.len(), 4);
    for (message, expected) in messages.iter().zip([
        (886, Some(0), Some(5)),
        (887, Some(2), Some(0)),
        (888, Some(0), Some(5)),
        (889, Some(2), Some(0)),
    ]) {
        assert_eq!(message.rule_id, expected.0);
        assert_eq!(
            (message.accuracy, message.maturity),
            (expected.1, expected.2)
        );
    }
    assert_eq!(
        messages
            .iter()
            .map(|m| m.message.as_deref())
            .collect::<Vec<_>>(),
        [
            Some("reversed action"),
            Some("repeated actions"),
            Some("reversed rule"),
            Some("repeated rule")
        ]
    );

    // The opposite declaration order must not let explicit nolog retroactively
    // erase the earlier occurrence's independently inherited log choice.
    let reverse = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:98106,phase:1,pass,msg:'inherited pear'\"\n",
            "SecAction \"id:98106,phase:1,pass,nolog\"\n",
            "SecDefaultAction \"phase:1,pass,log\"\n",
        ))
        .unwrap();
    let mut tx = reverse.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 98106);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("inherited pear"));
}

#[test]
fn quoted_accuracy_and_maturity_are_independent_metadata_fields() {
    // Both lowering paths must preserve the native quoted-pair behavior while
    // retaining the shared-slot behavior for unquoted operands. Assert the
    // surrounding message record too, so this projection cannot disturb other
    // action metadata.
    let variants = [
        ("accuracy:'7',maturity:'8'", Some(7), Some(8)),
        ("mAtUrItY:'7',AcCuRaCy:'8'", Some(8), Some(7)),
        ("maturity:'8',accuracy:'7'", Some(7), Some(8)),
        ("accuracy:7,maturity:8", Some(7), Some(0)),
        ("maturity:8,accuracy:7", Some(0), Some(8)),
        // The bare scanner path retains the first action's metadata field;
        // it does not clear that field when later bare actions are seen.
        ("maturity:8,accuracy:7,maturity:9", Some(0), Some(8)),
        ("accuracy:1,accuracy:2,maturity:3", Some(1), Some(0)),
        ("maturity:1,maturity:2,accuracy:3", Some(0), Some(1)),
        ("accuracy:'7',maturity:8", Some(7), Some(8)),
        ("accuracy:'7', maturity:8", Some(7), Some(8)),
        ("maturity:'8',accuracy:7", Some(7), Some(8)),
        ("accuracy:'7'", Some(7), Some(0)),
        ("maturity:'8'", Some(0), Some(8)),
    ];
    for directive in ["SecAction", "SecRule REQUEST_METHOD \"@streq POST\""] {
        for (index, (labels, accuracy, maturity)) in variants.iter().enumerate() {
            let id = 9901 + index as u64;
            let source = format!(
                "SecRuleEngine On\n{directive} \"id:{id},phase:1,pass,msg:'ordinary label',logdata:'ordinary data',tag:'kind:synthetic',rev:'r1',ver:'v1',severity:WARNING,{labels}\"\n"
            );
            let rules = Engine
                .load(&source)
                .unwrap_or_else(|error| panic!("{source}: {error}"));
            let mut tx = rules.transaction(Request::new("POST"));
            tx.process_request_headers().unwrap();
            assert_eq!(tx.messages().len(), 1, "{directive} {labels}");
            let message = &tx.messages()[0];
            assert_eq!(message.accuracy, *accuracy, "{directive} {labels}");
            assert_eq!(message.maturity, *maturity, "{directive} {labels}");
            assert_eq!(message.rule_id, id);
            assert_eq!(message.message.as_deref(), Some("ordinary label"));
            assert_eq!(message.logdata.as_deref(), Some("ordinary data"));
            assert_eq!(message.tags, ["kind:synthetic"]);
            assert_eq!(message.revision.as_deref(), Some("r1"));
            assert_eq!(message.version.as_deref(), Some("v1"));
            assert_eq!(message.severity, Some(Severity::Warning));
        }
    }

    // The public v3.0.17 loader rejects an unquoted accuracy followed by a
    // quoted maturity for either directive (the opposite mixed orientation
    // above loads and projects 7/8). Keep that load asymmetry observable.
    for directive in ["SecAction", "SecRule REQUEST_METHOD \"@streq POST\""] {
        let source = format!(
            "SecRuleEngine On\n{directive} \"id:9910,phase:1,pass,accuracy:7,maturity:'8'\"\n"
        );
        assert!(Engine.load(&source).is_err(), "{directive}: {source}");
    }
}

#[test]
fn accuracy_maturity_reject_missing_empty_and_non_integer_operands() {
    for action in ["accuracy", "maturity"] {
        for operand in ["", "nope", "2147483648", "-2147483649"] {
            let rule = format!(
                "SecRuleEngine On\\nSecAction \\\"id:883,phase:1,pass,{action}:{operand}\\\"\\n"
            );
            assert!(Engine.load(&rule).is_err(), "{action}:{operand}");
        }
    }
    for rule in [
        "SecRuleEngine On\nSecAction \"id:884,phase:1,pass,accuracy\"\n",
        "SecRuleEngine On\nSecAction \"id:885,phase:1,pass,maturity\"\n",
    ] {
        assert!(Engine.load(rule).is_err());
    }
}

/// Audit directives are distinct metadata from normal log/nolog and do not
/// imply that an audit sink exists.
#[test]
fn records_last_rule_audit_override_without_changing_rule_messages() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecAuditEngine RelevantOnly\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:41,phase:1,pass,log,auditlog,noauditlog,auditlog\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:42,phase:1,pass,nolog,noauditlog\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].audit_logging, Some(true));
    let mut tx = rules.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    assert!(tx.messages().is_empty());
}

#[test]
fn audit_actions_reject_arguments_and_are_not_confused_with_log() {
    for action in ["auditlog:true", "noauditlog:false"] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:43,phase:1,pass,{action}\""
        );
        assert!(Engine.load(&source).is_err(), "accepted {action}");
    }
}

#[test]
fn sec_audit_engine_exposes_transaction_end_selection_without_sink_side_effects() {
    for (setting, expected) in [
        ("On", Some(true)),
        ("Off", Some(false)),
        ("RelevantOnly", Some(true)),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecAuditEngine {setting}\nSecAction \"id:440,phase:1,auditlog,msg:'red apple',pass\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.audit_decision(), None);
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages().len(), 1);
        tx.process_logging().unwrap();
        assert_eq!(tx.audit_decision(), expected);
        assert_eq!(
            rules.transaction(Request::new("GET")).audit_decision(),
            None
        );
    }
}

#[test]
fn sec_audit_engine_rejects_malformed_values_and_defaults_off() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_logging().unwrap();
    assert_eq!(tx.audit_decision(), Some(false));
    for value in ["Maybe", "Relevant", "", "On Extra"] {
        assert!(
            Engine
                .load(&format!("SecRuleEngine On\nSecAuditEngine {value}\n"))
                .is_err()
        );
    }
}

#[test]
fn relevant_status_selects_response_status_without_changing_retained_messages() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecAuditEngine RelevantOnly\n",
            "SecAuditLogRelevantStatus \"^418$\"\n",
            "SecAction \"id:444,phase:1,noauditlog,msg:'red apple',pass\"\n",
        ))
        .unwrap();
    for (status, expected) in [
        (Some(418), Some(true)),
        (Some(200), Some(false)),
        (None, Some(false)),
    ] {
        let request = status.map_or_else(
            || Request::new("GET"),
            |code| Request::new("GET").with_response_status(code),
        );
        let mut tx = rules.transaction(request);
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        assert_eq!(tx.messages().len(), 0);
        assert_eq!(tx.audit_decision(), expected);
    }
    // The local v3.0.17 load-only fixture accepts this malformed operand
    // alongside an ordinary rule; this implementation deliberately returns a
    // safe explicit load error rather than claiming malformed-input parity.
    let malformed_with_rule = concat!(
        "SecRuleEngine On\nSecAuditEngine RelevantOnly\n",
        "SecAuditLogRelevantStatus \"(\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:446,phase:1,pass\"\n",
    );
    let rules = Engine.load(malformed_with_rule).unwrap();
    let mut tx = rules.transaction(Request::new("GET").with_response_status(418));
    let error = tx.process_logging().unwrap_err();
    assert!(matches!(
        error,
        modsec::TransactionError::InvalidAuditRelevantStatus(_)
    ));

    // Modes that do not evaluate the selector, and RelevantOnly without a
    // response status, must not surface its deferred error.
    for (mode, status, expected) in [
        ("Off", Some(418), false),
        ("On", Some(418), true),
        ("RelevantOnly", None, false),
    ] {
        let source =
            format!("SecRuleEngine On\nSecAuditEngine {mode}\nSecAuditLogRelevantStatus \"(\"\n");
        let rules = Engine.load(&source).unwrap();
        let request = status.map_or_else(
            || Request::new("GET"),
            |code| Request::new("GET").with_response_status(code),
        );
        let mut tx = rules.transaction(request);
        tx.process_logging().unwrap();
        assert_eq!(tx.audit_decision(), Some(expected), "{mode}, {status:?}");
    }
}

#[test]
fn relevant_only_uses_logged_rule_events_or_relevant_status() {
    for (action, status, expected) in [("auditlog", 200, true), ("noauditlog", 418, true)] {
        let rules = Engine.load(&format!(
            "SecRuleEngine On\nSecAuditEngine RelevantOnly\nSecAuditLogRelevantStatus \"^418$\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:445,phase:1,pass,{action}\"\n"
        )).unwrap();
        let mut tx = rules.transaction(Request::new("GET").with_response_status(status));
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        assert_eq!(tx.audit_decision(), Some(expected), "{action} at {status}");
    }

    // The last action controls native-compatible retention independently of
    // the broader legacy Rust messages() view.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecAuditEngine RelevantOnly\n",
            "SecAuditLogRelevantStatus \"^418$\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:446,phase:1,pass,nolog,auditlog\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET").with_response_status(200));
    tx.process_request_headers().unwrap();
    assert!(tx.messages().is_empty());
    assert_eq!(tx.retained_messages().len(), 1);
    tx.process_logging().unwrap();
    assert_eq!(tx.audit_decision(), Some(true));
}

#[test]
fn ctl_audit_engine_overrides_policy_only_for_matching_transaction() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecAuditEngine Off\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:441,phase:1,pass,ctl:auditEngine=On\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:442,phase:1,pass,ctl:auditEngine=RelevantOnly\"\n",
    )).unwrap();
    let mut post = rules.transaction(Request::new("POST"));
    post.process_request_headers().unwrap();
    post.process_logging().unwrap();
    assert_eq!(post.audit_decision(), Some(true));
    let mut unmatched = rules.transaction(Request::new("PUT"));
    unmatched.process_request_headers().unwrap();
    unmatched.process_logging().unwrap();
    assert_eq!(unmatched.audit_decision(), Some(false));
    let mut get = rules.transaction(Request::new("GET"));
    get.process_request_headers().unwrap();
    get.process_logging().unwrap();
    assert_eq!(get.audit_decision(), Some(true));
    for value in ["yes", "on extra", ""] {
        let source = format!(
            "SecRuleEngine On\nSecAction \"id:443,phase:1,pass,ctl:auditEngine={value}\"\n"
        );
        assert!(Engine.load(&source).is_err(), "accepted {value:?}");
    }
}

#[test]
fn force_request_body_variable_ctl_loads_for_secaction_and_secrule() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:9440,phase:1,pass,ctl:forceRequestBodyVariable=on\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:9441,phase:1,pass,ctl:forceRequestBodyVariable=off\"\n",
    );
    let rules = Engine.load(source).unwrap();
    let mut post = rules.transaction(Request::new("POST"));
    assert_eq!(post.process_request_headers().unwrap(), Outcome::Continue);
    let mut fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);

    for value in ["yes", "ON extra", ""] {
        for directive in ["SecAction", "SecRule REQUEST_METHOD \"@streq POST\""] {
            let source = format!(
                "SecRuleEngine On\n{directive} \"id:9442,phase:1,pass,ctl:forceRequestBodyVariable={value}\"\n"
            );
            assert!(
                Engine.load(&source).is_err(),
                "accepted {value:?} via {directive}"
            );
        }
    }
}

#[test]
fn force_request_body_variable_ctl_has_native_no_effect_in_phase_two() {
    for (control, method) in [
        (
            "SecAction \"id:9450,phase:1,pass,ctl:forceRequestBodyVariable=on\"",
            "POST",
        ),
        (
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:9451,phase:1,pass,ctl:forceRequestBodyVariable=on\"",
            "POST",
        ),
        (
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:9452,phase:1,pass,ctl:forceRequestBodyVariable=off\"",
            "POST",
        ),
        (
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:9456,phase:1,pass,ctl:forceRequestBodyVariable=off\"",
            "POST",
        ),
        ("", "POST"),
    ] {
        let source = format!(
            "SecRuleEngine On\n{control}\nSecRule REQUEST_BODY \"@contains apple\" \"id:9453,phase:2,deny,status:418\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let body = b"red apple";
        let request = Request::new(method).with_request_body(body);
        let mut tx = rules.transaction(request);
        assert_eq!(tx.request_body(), Some(body.as_slice()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Deny {
                status: 418,
                rule_id: 9453
            }
        );
    }
    // A new transaction remains independently executable after a matched control.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:9454,phase:1,pass,ctl:forceRequestBodyVariable=on\"\n",
            "SecRule REQUEST_BODY \"@contains apple\" \"id:9455,phase:2,deny,status:418\"\n",
        ))
        .unwrap();
    let mut prior = rules.transaction(Request::new("POST").with_request_body(b"red apple"));
    prior.process_request_headers().unwrap();
    assert_eq!(
        prior.process_request_body().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 9455
        }
    );
    let mut fresh = rules.transaction(Request::new("POST").with_request_body(b"green pear"));
    fresh.process_request_headers().unwrap();
    assert_eq!(fresh.process_request_body().unwrap(), Outcome::Continue);
}

#[test]
fn secaction_audit_policy_controls_message_retention_in_action_order() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecAuditEngine RelevantOnly\n",
            r#"SecAction "id:804,phase:1,auditlog,msg:'red apple',pass""#,
            "\n",
            r#"SecAction "id:805,phase:1,noauditlog,msg:'green pear',pass""#,
            "\n",
            r#"SecAction "id:806,phase:1,auditlog,noauditlog,auditlog,msg:'yellow plum',pass""#,
            "\n",
            r#"SecAction "id:807,phase:1,nolog,auditlog,msg:'hidden fruit',pass""#,
            "\n",
            r#"SecAction "id:808,phase:5,noauditlog,msg:'late fruit',pass""#,
            "\n",
            r#"SecAction "id:810,phase:1,auditlog,nolog,msg:'suppressed fruit',pass""#,
            "\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 3);
    assert_eq!(tx.messages()[0].audit_logging, Some(true));
    assert_eq!(tx.messages()[1].audit_logging, Some(true));
    assert_eq!(tx.messages()[2].audit_logging, Some(true));
    assert_eq!(tx.messages()[0].message.as_deref(), Some("red apple"));
    assert_eq!(tx.messages()[1].message.as_deref(), Some("yellow plum"));
    assert_eq!(tx.messages()[2].message.as_deref(), Some("hidden fruit"));
    tx.process_logging().unwrap();
    assert_eq!(tx.messages().len(), 3);
    assert!(!tx.messages().iter().any(|m| m.rule_id == 805));
    assert!(tx.messages().iter().any(|m| m.rule_id == 807));
    assert!(!tx.messages().iter().any(|m| m.rule_id == 808));
}

#[test]
fn secaction_audit_policy_absence_and_default_inheritance_are_distinct() {
    let plain = Engine
        .load("SecRuleEngine On\nSecAction \"id:811,phase:1,msg:'plain apple',pass\"\n")
        .unwrap();
    let mut tx = plain.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].audit_logging, None);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("plain apple"));

    for (policy, expected) in [("auditlog", Some(true)), ("noauditlog", None)] {
        let source = format!(
            "SecRuleEngine On\nSecDefaultAction \"phase:1,pass,{policy}\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:812,msg:'default cherry'\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        if policy == "auditlog" {
            assert_eq!(tx.messages().len(), 1);
            assert_eq!(tx.messages()[0].rule_id, 812);
            assert_eq!(tx.messages()[0].audit_logging, expected);
            assert_eq!(tx.messages()[0].message.as_deref(), Some("default cherry"));
        } else {
            assert!(tx.messages().is_empty());
        }
    }
}

#[test]
fn literal_default_message_is_inherited_and_explicit_message_wins() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,msg:'default apple'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:813\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:814,msg:'own pear'\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:815\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("default apple"));
    assert_eq!(tx.messages()[1].message.as_deref(), Some("own pear"));
}

#[test]
fn secaction_audit_argument_is_a_load_error() {
    // Valid bare forms on neighboring real lines prove the parser reaches
    // action argument validation rather than rejecting the ruleset framing.
    let controls = concat!(
        "SecRuleEngine On\nSecAuditEngine RelevantOnly\n",
        "SecAction \"id:808,phase:1,auditlog,pass\"\n",
        "SecAction \"id:809,phase:1,noauditlog,pass\"\n",
    );
    Engine.load(controls).expect("bare audit actions are valid");
    for action in ["auditlog:true", "noauditlog:false"] {
        let source = format!("SecRuleEngine On\nSecAction \"id:810,phase:1,{action},pass\"\n");
        let error = Engine
            .load(&source)
            .expect_err(&format!("accepted {action}"));
        let diagnostic = error.to_string().to_ascii_lowercase();
        assert!(diagnostic.contains("audit"), "{action}: {error}");
        assert!(
            diagnostic.contains("argument")
                || diagnostic.contains("value")
                || diagnostic.contains("invalid"),
            "{action}: {error}"
        );
    }
}

#[test]
fn accuracy_maturity_accept_numeric_prefixes_via_public_loader_and_projection() {
    // Preserve both numeric-prefix projection assertions in independent
    // documents. The released scanner consumes a following apostrophe-free
    // rule as part of the first bare numeric operand (see the permanent
    // terminal_numeric_metadata regression and retained native evidence).
    let mut messages = Vec::new();
    for rule in [
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:886,phase:1,pass,accuracy:12x,maturity:-7tail\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:887,phase:1,pass,accuracy:+9.ignored,maturity:0x\"\n",
    ] {
        let rules = Engine.load(&format!("SecRuleEngine On\n{rule}")).unwrap();
        let mut tx = rules.transaction(Request::new("POST"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages().len(), 1);
        messages.push(tx.messages()[0].clone());
    }
    assert_eq!(
        (messages[0].accuracy, messages[0].maturity),
        (Some(12), Some(0))
    );
    assert_eq!(
        (messages[1].accuracy, messages[1].maturity),
        (Some(9), Some(0))
    );
}

#[test]
fn audit_log_type_configures_caller_owned_dispatch() {
    use modsec::{AuditDestination, AuditLogType, AuditSink};

    #[derive(Default)]
    struct MemorySink {
        destination: Option<AuditDestination>,
        record: Vec<u8>,
    }
    impl AuditSink for MemorySink {
        type Error = ();
        fn write_record(
            &mut self,
            destination: &AuditDestination,
            record: &[u8],
        ) -> Result<(), Self::Error> {
            self.destination = Some(destination.clone());
            self.record.extend_from_slice(record);
            Ok(())
        }
    }

    for (value, expected) in [
        ("Serial", AuditLogType::Serial),
        ("Concurrent", AuditLogType::Concurrent),
        ("cOnCuRrEnT", AuditLogType::Concurrent),
        ("Parallel", AuditLogType::Concurrent),
        ("pArAlLeL", AuditLogType::Concurrent),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType {value}\nSecAuditLog /synthetic/audit\nSecAction \"id:991,phase:1,pass\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        assert_eq!(rules.audit_destination().unwrap().log_type, expected);
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        assert_eq!(tx.audit_decision(), Some(true));
        let mut sink = MemorySink::default();
        assert_eq!(
            tx.dispatch_audit_record(b"synthetic record", &mut sink),
            Some(Ok(()))
        );
        assert_eq!(sink.destination.unwrap().log_type, expected);
        assert_eq!(sink.record, b"synthetic record");
    }

    assert!(
        Engine
            .load("SecRuleEngine On\nSecAuditLogType Unsupported\n")
            .is_err()
    );

    let defaults = Engine.load("SecRuleEngine On\n").unwrap();
    assert!(defaults.audit_destination().is_none());
    let mut tx = defaults.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(tx.audit_decision(), Some(false));
    let mut sink = MemorySink::default();
    assert!(
        tx.dispatch_audit_record(b"not written", &mut sink)
            .is_none()
    );
    assert!(sink.destination.is_none());
    assert!(sink.record.is_empty());

    let enabled_without_destination = Engine
        .load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\n")
        .unwrap();
    let mut tx = enabled_without_destination.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(tx.audit_decision(), Some(true));
    assert!(
        tx.dispatch_audit_record(b"no configured destination", &mut sink)
            .is_none()
    );
}

#[test]
fn repeated_audit_log_type_directives_use_last_value_in_both_orders() {
    use modsec::{AuditLogType, Engine};

    for (directives, expected) in [
        (
            "Serial\nSecAuditLogType Concurrent",
            AuditLogType::Concurrent,
        ),
        ("Concurrent\nSecAuditLogType Serial", AuditLogType::Serial),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecAuditLogType {directives}\nSecAuditLog /synthetic/audit\n"
        );
        let rules = Engine.load(&source).unwrap();
        assert_eq!(rules.audit_destination().unwrap().log_type, expected);
    }
}

#[test]
fn descriptive_metadata_names_accept_ascii_case_variants_on_rules_and_actions() {
    // Quoted numeric operands delimit metadata before the later quoted message.
    // The previous bare fixture is retained as native-rejection evidence.
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:891,phase:1,pass,ReV:'r Rule',AcCuRaCy:'12',MsG:'Rule label'\"\n",
        "SecAction \"id:892,phase:1,pass,REV:'r Action',MATURITY:'78',MSG:'Action label'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:893,phase:1,pass,REV:'r Mixed',aCcUrAcY:'90',MSG:'Mixed label'\"\n",
        "SecAction \"id:894,phase:1,pass,REV:'r Mixed action',mAtUrItY:'12',MSG:'Mixed action label'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    let messages = tx.messages();
    assert_eq!(messages.len(), 4);
    assert_eq!(messages[0].revision.as_deref(), Some("r Rule"));
    assert_eq!(
        (messages[0].accuracy, messages[0].maturity),
        (Some(12), Some(0))
    );
    assert_eq!(messages[0].message.as_deref(), Some("Rule label"));
    assert_eq!(messages[1].revision.as_deref(), Some("r Action"));
    assert_eq!(
        (messages[1].accuracy, messages[1].maturity),
        (Some(0), Some(78))
    );
    assert_eq!(messages[1].message.as_deref(), Some("Action label"));
    assert_eq!(messages[2].revision.as_deref(), Some("r Mixed"));
    assert_eq!(
        (messages[2].accuracy, messages[2].maturity),
        (Some(90), Some(0))
    );
    assert_eq!(messages[3].revision.as_deref(), Some("r Mixed action"));
    assert_eq!(
        (messages[3].accuracy, messages[3].maturity),
        (Some(0), Some(12))
    );
}

#[test]
fn unknown_metadata_action_still_fails_loading() {
    let error = Engine
        .load("SecRuleEngine On\nSecAction \"id:895,phase:1,pass,unknownMeta:'label'\"\n")
        .expect_err("unknown action must remain rejected");
    assert!(error.to_string().contains("unsupported"));
}

#[test]
fn contexts_attribute_messages_to_their_matching_phase_and_transaction() {
    use modsec::RuleMessageDecision;

    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:1201,phase:1,pass,msg:'header fruit'\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:1202,phase:2,deny,status:419,msg:'body fruit'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.message_contexts().len(), tx.messages().len());
    let first_id = tx.message_contexts()[0].transaction_id;
    assert_eq!(tx.message_contexts()[0].phase, 1);
    assert_eq!(
        tx.message_contexts()[0].decision,
        RuleMessageDecision::Ordinary
    );
    assert_eq!(tx.message_contexts()[0].status, None);
    assert_eq!(first_id, tx.observer_transaction_id());

    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 1202
        }
    );
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(tx.message_contexts().len(), tx.messages().len());
    assert_eq!(tx.message_contexts()[1].phase, 2);
    assert_eq!(tx.message_contexts()[1].decision, RuleMessageDecision::Deny);
    assert_eq!(tx.message_contexts()[1].status, Some(419));
    assert_eq!(tx.message_contexts()[1].transaction_id, first_id);

    let mut other = rules.transaction(Request::new("GET"));
    assert_eq!(other.process_request_headers().unwrap(), Outcome::Continue);
    assert!(other.messages().is_empty());
    assert!(other.message_contexts().is_empty());
    assert_ne!(other.observer_transaction_id(), first_id);
}

#[test]
fn saved_contexts_keep_matching_transactions_distinct() {
    use modsec::RuleMessageDecision;

    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:1210,phase:1,deny,status:418,msg:'fruit'\"\n",
        ))
        .unwrap();

    let mut first = rules.transaction(Request::new("POST"));
    let mut second = rules.transaction(Request::new("POST"));
    assert_eq!(
        first.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 1210
        }
    );
    assert_eq!(
        second.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 1210
        }
    );
    assert_eq!(first.message_contexts().len(), 1);
    assert_eq!(second.message_contexts().len(), 1);
    let first_context = &first.message_contexts()[0];
    let second_context = &second.message_contexts()[0];
    assert_eq!(first_context.phase, 1);
    assert_eq!(second_context.phase, 1);
    assert_eq!(first_context.decision, RuleMessageDecision::Deny);
    assert_eq!(second_context.decision, RuleMessageDecision::Deny);
    assert_eq!(first_context.status, Some(418));
    assert_eq!(second_context.status, Some(418));
    assert_eq!(
        first_context.transaction_id,
        first.observer_transaction_id()
    );
    assert_eq!(
        second_context.transaction_id,
        second.observer_transaction_id()
    );
    assert_ne!(first_context.transaction_id, second_context.transaction_id);
}

#[test]
fn original_rule_message_struct_literal_remains_source_compatible() {
    let _message = modsec::RuleMessage {
        rule_id: 1,
        message: Some("literal".to_owned()),
        logdata: None,
        tags: Vec::new(),
        version: None,
        revision: None,
        severity: None,
        accuracy: None,
        maturity: None,
        audit_logging: None,
    };
}

#[test]
fn literal_default_tags_inherit_in_order_and_are_phase_scoped() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:819,phase:1,pass,log,msg:'early kiwi',tag:'fruit:kiwi'\"\n",
        "SecDefaultAction \"phase:1,pass,tag:'fruit:apple',tag:'fruit:apple'\"\n",
        "SecDefaultAction \"phase:2,pass,tag:'fruit:pear'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:820,phase:1,msg:'first plum'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:821,phase:1,msg:'own peach',tag:'fruit:peach'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:822,phase:1,msg:'miss cherry'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let messages = tx.messages();
    assert_eq!(messages.len(), 3);
    assert_eq!(messages[0].message.as_deref(), Some("early kiwi"));
    assert_eq!(
        messages[0].tags,
        ["fruit:apple", "fruit:apple", "fruit:kiwi"]
    );
    assert_eq!(messages[1].message.as_deref(), Some("first plum"));
    assert_eq!(messages[1].tags, ["fruit:apple", "fruit:apple"]);
    assert_eq!(messages[2].message.as_deref(), Some("own peach"));
    assert_eq!(
        messages[2].tags,
        ["fruit:apple", "fruit:apple", "fruit:peach"]
    );
    let mut isolated = rules.transaction(Request::new("PUT"));
    assert_eq!(
        isolated.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert!(isolated.messages().is_empty());
}

#[test]
fn late_phase_default_message_projects_to_rules_and_secactions() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:98101,phase:1,pass\"\n",
            "SecAction \"id:98102,phase:1,pass\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:98103,phase:1,pass,msg:'own pear'\"\n",
            "SecDefaultAction \"phase:1,pass,msg:'default apple'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let messages = tx.messages();
    assert_eq!(
        messages.iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        vec![98101, 98102, 98103]
    );
    assert_eq!(messages[0].message.as_deref(), Some("default apple"));
    assert_eq!(messages[1].message.as_deref(), Some("default apple"));
    assert_eq!(messages[2].message.as_deref(), Some("own pear"));
}

#[test]
fn duplicate_secaction_ids_keep_log_explicitness_per_declaration() {
    use modsec::{Observer, PhaseEvent, PhaseObservation, RuleObservation};
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Debug, Default)]
    struct Events(Arc<Mutex<Vec<RuleObservation>>>);
    impl Observer for Events {
        fn on_phase(&self, _: PhaseEvent) {}
        fn on_rule_context(&self, event: RuleObservation) {
            self.0.lock().unwrap().push(event);
        }
        fn on_phase_context(&self, _: PhaseObservation) {}
    }

    // IDs are deliberately duplicated: explicit nolog applies only to its
    // declaration, while the later implicit occurrence inherits final log.
    let events = Events::default();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:98105,phase:1,pass,nolog\"\n",
            "SecAction \"id:98105,phase:1,pass,msg:'inherited apple'\"\n",
            "SecDefaultAction \"phase:1,pass,log\"\n",
        ))
        .unwrap()
        .with_phase_observer(events.clone());
    let mut tx = rules.transaction(Request::new("GET"));
    let transaction_id = tx.observer_transaction_id();
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 98105);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("inherited apple"));
    assert_eq!(
        events.0.lock().unwrap().as_slice(),
        &[
            RuleObservation {
                transaction_id,
                phase: 1,
                rule: modsec::RuleEvent {
                    rule_id: 98105,
                    matched: true,
                    intervention: None,
                },
            },
            RuleObservation {
                transaction_id,
                phase: 1,
                rule: modsec::RuleEvent {
                    rule_id: 98105,
                    matched: true,
                    intervention: None,
                },
            },
        ]
    );
}

#[test]
fn late_phase_default_duration_projects_in_message_and_explicit_message_overrides() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:98111,phase:1,pass\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:98112,phase:1,pass,msg:'literal override'\"\n",
            "SecDefaultAction \"phase:1,pass,msg:'default %{DURATION}'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let messages = tx.messages();
    assert_eq!(messages.len(), 2);
    let inherited = messages[0].message.as_deref().unwrap();
    let value = inherited.strip_prefix("default ").unwrap();
    let (whole, fractional) = value.split_once('.').unwrap();
    assert!(!whole.is_empty() && whole.bytes().all(|byte| byte.is_ascii_digit()));
    assert_eq!(fractional.len(), 6);
    assert!(fractional.bytes().all(|byte| byte.is_ascii_digit()));
    assert_eq!(messages[1].message.as_deref(), Some("literal override"));
}

#[test]
fn ordinary_phase_one_message_bytes_are_available_by_occurrence() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:99001,phase:1,pass,log,msg:'fruit café'\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:99002,phase:1,pass,log,msg:'not retained'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit café"));
    assert_eq!(tx.message_text_bytes(0), Some("fruit café".as_bytes()));
    assert_eq!(tx.message_text_bytes(1), None);
}

#[test]
fn phase_one_tag_bytes_preserve_order_duplicates_empty_and_encoding_per_occurrence() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/T-1265-native/rules.conf"
        ))
        .unwrap();
    for row in include_str!("../../../../verification/gaps/T-1265-native/inputs.tsv").lines() {
        let [label, method, fruit_hex, missing]: [&str; 4] = row
            .split('\t')
            .collect::<Vec<_>>()
            .try_into()
            .unwrap_or_else(|_| panic!("invalid shared fixture row: {row}"));
        let decode = |hex: &str| {
            let (pairs, remainder) = hex.as_bytes().as_chunks::<2>();
            assert!(remainder.is_empty(), "odd-length hex fixture");
            pairs
                .iter()
                .map(|pair| {
                    let digit = |b: u8| match b {
                        b'0'..=b'9' => b - b'0',
                        b'a'..=b'f' => b - b'a' + 10,
                        _ => panic!("invalid hex fixture"),
                    };
                    digit(pair[0]) * 16 + digit(pair[1])
                })
                .collect::<Vec<_>>()
        };
        let fruit = (fruit_hex != "-").then(|| decode(fruit_hex));
        let missing = (missing == "empty").then_some(b"".as_slice());
        let mut headers = Vec::new();
        if let Some(fruit) = &fruit {
            headers.push(Header {
                name: b"X-Fruit",
                value: fruit,
            });
        }
        if let Some(missing) = missing {
            headers.push(Header {
                name: b"X-Missing",
                value: missing,
            });
        }
        let request = if headers.is_empty() {
            Request::new(method)
        } else {
            Request::new(method).with_headers(&headers)
        };
        let mut tx = rules.transaction(request);
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        if method == "GET" {
            assert!(tx.messages().is_empty(), "{label}");
            assert_eq!(tx.message_tag_bytes(0), None);
            continue;
        }
        assert_eq!(tx.messages().len(), 3, "{label}");
        assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit tags"));
        assert_eq!(tx.messages()[0].logdata, None);
        let fruit = fruit.as_deref().unwrap();
        let expected = [b"fruit:".as_slice(), fruit].concat();
        let display = String::from_utf8_lossy(&expected);
        assert_eq!(tx.messages()[0].tags[0], display);
        assert_eq!(
            tx.message_tag_bytes(0),
            Some(
                &[
                    expected.to_vec(),
                    b"duplicate".to_vec(),
                    b"duplicate".to_vec(),
                    Vec::new()
                ][..]
            )
        );
        assert_eq!(tx.message_tag_bytes(1), Some(&[Vec::new()][..]));
        assert_eq!(tx.message_tag_bytes(2), Some(&[][..]));
        assert_eq!(tx.message_tag_bytes(3), None);
    }
}

#[test]
fn later_phase_tag_bytes_are_retained_per_message_and_transaction() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:99101,phase:2,pass,log,msg:'body fruit',tag:'fruit:%{REQUEST_BODY}',tag:'%{REQUEST_HEADERS.X-Missing}',tag:'fruit:%{REQUEST_BODY}'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:99102,phase:2,pass,log,msg:'body empty',tag:'%{REQUEST_HEADERS.X-Missing}'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:99103,phase:3,pass,log,msg:'response fruit',tag:'fruit:%{RESPONSE_HEADERS:X-Fruit}',tag:'fruit:%{RESPONSE_HEADERS:X-Fruit}'\"\n",
    )).unwrap();

    let mut body = rules.transaction(Request::new("POST").with_request_body(b"apple"));
    body.process_request_headers().unwrap();
    body.process_request_body().unwrap();
    assert_eq!(body.messages()[0].message.as_deref(), Some("body fruit"));
    assert_eq!(body.messages()[0].tags, ["fruit:apple", "", "fruit:apple"]);
    assert_eq!(
        body.message_tag_bytes(0),
        Some(&[b"fruit:apple".to_vec(), Vec::new(), b"fruit:apple".to_vec()][..])
    );
    let mut empty = rules.transaction(Request::new("GET"));
    empty.process_request_headers().unwrap();
    empty.process_request_body().unwrap();
    assert_eq!(empty.messages()[0].message.as_deref(), Some("body empty"));
    assert_eq!(empty.message_tag_bytes(0), Some(&[Vec::new()][..]));

    let headers = [Header {
        name: b"X-Fruit",
        value: b"pear",
    }];
    let mut response = rules.transaction(Request::new("GET").with_response_headers(&headers));
    response.process_response_headers().unwrap();
    assert_eq!(
        response.messages()[0].message.as_deref(),
        Some("response fruit")
    );
    assert_eq!(
        response.message_tag_bytes(0),
        Some(&[b"fruit:pear".to_vec(), b"fruit:pear".to_vec()][..])
    );
    assert_eq!(
        body.message_tag_bytes(0),
        Some(&[b"fruit:apple".to_vec(), Vec::new(), b"fruit:apple".to_vec()][..])
    );

    let mut fresh = rules.transaction(Request::new("PUT"));
    fresh.process_request_headers().unwrap();
    fresh.process_request_body().unwrap();
    assert!(fresh.messages().is_empty());
    assert_eq!(fresh.message_tag_bytes(0), None);
}

#[test]
fn retained_message_bytes_match_shared_native_phase_one_fixtures() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/T-1224/rules.conf"
        ))
        .unwrap();
    let fixtures = [
        (
            "latin1",
            include_bytes!("../../../../verification/gaps/T-1224/input/latin1.bin").as_slice(),
            Some(
                include_bytes!("../../../../verification/gaps/T-1224/input/latin1.bin").as_slice(),
            ),
            Some(
                include_bytes!("../../../../verification/gaps/T-1224/input/latin1.bin").as_slice(),
            ),
        ),
        (
            "utf8",
            include_bytes!("../../../../verification/gaps/T-1224/input/utf8.bin").as_slice(),
            Some(include_bytes!("../../../../verification/gaps/T-1224/input/utf8.bin").as_slice()),
            Some(include_bytes!("../../../../verification/gaps/T-1224/input/utf8.bin").as_slice()),
        ),
        (
            "ascii",
            include_bytes!("../../../../verification/gaps/T-1224/input/ascii.bin").as_slice(),
            Some(include_bytes!("../../../../verification/gaps/T-1224/input/ascii.bin").as_slice()),
            Some(include_bytes!("../../../../verification/gaps/T-1224/input/ascii.bin").as_slice()),
        ),
        (
            "empty",
            include_bytes!("../../../../verification/gaps/T-1224/input/ascii.bin").as_slice(),
            Some(include_bytes!("../../../../verification/gaps/T-1224/input/empty.bin").as_slice()),
            Some(include_bytes!("../../../../verification/gaps/T-1224/input/empty.bin").as_slice()),
        ),
        (
            "absent",
            include_bytes!("../../../../verification/gaps/T-1224/input/ascii.bin").as_slice(),
            None,
            Some(include_bytes!("../../../../verification/gaps/T-1224/input/empty.bin").as_slice()),
        ),
        (
            "nonmatch_latin1",
            include_bytes!("../../../../verification/gaps/T-1224/input/nonmatch.bin").as_slice(),
            Some(
                include_bytes!("../../../../verification/gaps/T-1224/input/latin1.bin").as_slice(),
            ),
            None,
        ),
        (
            "nonmatch_absent",
            include_bytes!("../../../../verification/gaps/T-1224/input/nonmatch.bin").as_slice(),
            None,
            None,
        ),
    ];
    for (name, selector, label, expected) in fixtures {
        let mut headers = vec![Header {
            name: b"X-Fruit",
            value: selector,
        }];
        if let Some(label) = label {
            headers.push(Header {
                name: b"X-Label",
                value: label,
            });
        }
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Continue,
            "{name}"
        );
        if let Some(expected) = expected {
            assert_eq!(tx.messages().len(), 2, "{name}");
            assert_eq!(tx.messages()[0].rule_id, 122401, "{name}");
            assert_eq!(tx.message_text_bytes(0), Some(expected), "{name}");
            assert_eq!(
                tx.message_text_bytes(1),
                Some(b"literal peach".as_slice()),
                "{name}"
            );
        } else {
            assert!(tx.messages().is_empty(), "{name}");
            assert_eq!(tx.message_text_bytes(0), None, "{name}");
        }
    }
}

#[test]
fn keyed_header_macros_choose_last_duplicate_without_changing_collections() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:52730,phase:1,pass,log,msg:'name=%{REQUEST_HEADERS_NAMES:X-Fruit};value=%{REQUEST_HEADERS:X-Fruit}',logdata:'[%{REQUEST_HEADERS:X-Fruit}]',setvar:TX.request_value=%{REQUEST_HEADERS:X-Fruit}\"\n",
        "SecRule TX:request_value \"@streq pear\" \"id:52731,phase:1,pass,logdata:'later=[%{TX.request_value}]'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:52732,phase:3,pass,log,msg:'name=%{RESPONSE_HEADERS_NAMES:X-Fruit};value=%{RESPONSE_HEADERS:X-Fruit}',logdata:'[%{RESPONSE_HEADERS:X-Fruit}]'\"\n",
    )).unwrap();
    let request = [
        Header {
            name: b"X-Fruit",
            value: b"apple",
        },
        Header {
            name: b"x-Fruit",
            value: b"pear",
        },
    ];
    let response = [
        Header {
            name: b"X-Fruit",
            value: b"apple",
        },
        Header {
            name: b"x-Fruit",
            value: b"pear",
        },
    ];
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_headers(&request)
            .with_response_headers(&response),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let first = tx
        .messages()
        .iter()
        .position(|m| m.rule_id == 52730)
        .unwrap();
    assert_eq!(
        tx.messages()[first].message.as_deref(),
        Some("name=x-Fruit;value=pear")
    );
    assert_eq!(tx.message_logdata_bytes(first), Some(b"[pear]".as_slice()));
    let later = tx
        .messages()
        .iter()
        .position(|m| m.rule_id == 52731)
        .unwrap();
    assert_eq!(
        tx.message_logdata_bytes(later),
        Some(b"later=[pear]".as_slice())
    );
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    let response_i = tx
        .messages()
        .iter()
        .position(|m| m.rule_id == 52732)
        .unwrap();
    assert_eq!(
        tx.messages()[response_i].message.as_deref(),
        Some("name=x-Fruit;value=pear")
    );
    assert_eq!(
        tx.message_logdata_bytes(response_i),
        Some(b"[pear]".as_slice())
    );
}

#[test]
fn keyed_header_macro_duplicate_priority_tracks_input_order_and_empty_cases() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:52740,phase:1,pass,log,msg:'req=%{REQUEST_HEADERS:X-Fruit};name=%{REQUEST_HEADERS_NAMES:X-Fruit}',logdata:'[%{REQUEST_HEADERS:X-Fruit}]',setvar:TX.value=%{REQUEST_HEADERS:X-Fruit}\"\n",
        "SecRule TX:value \"@rx ^.*$\" \"id:52741,phase:1,pass,logdata:'later=[%{TX.value}]'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:52742,phase:3,pass,log,msg:'resp=%{RESPONSE_HEADERS:X-Fruit};name=%{RESPONSE_HEADERS_NAMES:X-Fruit}',logdata:'[%{RESPONSE_HEADERS:X-Fruit}]'\"\n",
    )).unwrap();
    let cases: &[(&[Header<'_>], &str, &str)] = &[
        (
            &[
                Header {
                    name: b"X-Fruit",
                    value: b"\xffapple",
                },
                Header {
                    name: b"x-fruit",
                    value: b"pear",
                },
            ],
            "pear",
            "x-fruit",
        ),
        (
            &[
                Header {
                    name: b"x-fruit",
                    value: b"pear",
                },
                Header {
                    name: b"X-Fruit",
                    value: b"\xffapple",
                },
            ],
            "\u{fffd}apple",
            "X-Fruit",
        ),
        (
            &[Header {
                name: b"X-Fruit",
                value: b"",
            }],
            "",
            "X-Fruit",
        ),
        (&[], "", ""),
    ];
    for (headers, expected_value, expected_name) in cases {
        let mut tx = rules.transaction(
            Request::new("GET")
                .with_headers(headers)
                .with_response_headers(headers),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let first = tx.messages().iter().find(|m| m.rule_id == 52740).unwrap();
        assert_eq!(
            first.message.as_deref(),
            Some(format!("req={expected_value};name={expected_name}").as_str())
        );
        let expected_logdata = if *expected_name == "X-Fruit" && *expected_value == "�apple" {
            b"[\xffapple]".to_vec()
        } else {
            format!("[{expected_value}]").into_bytes()
        };
        assert_eq!(
            tx.message_logdata_bytes(
                tx.messages()
                    .iter()
                    .position(|m| m.rule_id == 52740)
                    .unwrap()
            ),
            Some(expected_logdata.as_slice())
        );
        let later = tx.messages().iter().find(|m| m.rule_id == 52741).unwrap();
        assert_eq!(
            later.logdata.as_deref(),
            Some(format!("later=[{expected_value}]").as_str())
        );
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        let response = tx.messages().iter().find(|m| m.rule_id == 52742).unwrap();
        assert_eq!(
            response.message.as_deref(),
            Some(format!("resp={expected_value};name={expected_name}").as_str())
        );
    }
}
