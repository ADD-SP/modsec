use modsec::{Engine, Header, Outcome, Request};

fn rules() -> modsec::RuleSet {
    Engine
        .load("SecRuleEngine On\nSecRule RESPONSE_CONTENT_TYPE \"@streq text/html\" \"id:53701,phase:3,deny,status:451\"\n")
        .unwrap()
}

#[test]
fn exposes_media_type_token_from_preloaded_headers_in_early_phases() {
    let rules = rules();
    let headers = [Header {
        name: b"cOnTeNt-TyPe",
        value: b"text/html; charset=utf-8",
    }];
    let early = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESPONSE_CONTENT_TYPE \"@streq text/html\" \"id:53715,phase:1,pass,nolog,setvar:TX.p1=%{RESPONSE_CONTENT_TYPE}\"\n",
            "SecRule TX:p1 \"@streq text/html\" \"id:53716,phase:1,deny,status:465\"\n",
            "SecRule RESPONSE_CONTENT_TYPE \"@streq text/html\" \"id:53717,phase:2,pass,nolog,setvar:TX.p2=%{RESPONSE_CONTENT_TYPE}\"\n",
            "SecRule TX:p2 \"@streq text/html\" \"id:53718,phase:2,deny,status:466\"\n",
        ))
        .unwrap();
    let mut tx = early.transaction(Request::new("GET").with_response_headers(&headers));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 465,
            rule_id: 53716
        }
    );
    assert_eq!(tx.tx_get("p1").unwrap(), Some(b"text/html".as_slice()));

    let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 53701
        }
    );

    let padded = [Header {
        name: b"Content-Type",
        value: b"  text/html ; charset=utf-8",
    }];
    let mut padded_tx = rules.transaction(Request::new("GET").with_response_headers(&padded));
    assert_eq!(
        padded_tx.process_response_headers().unwrap(),
        Outcome::Continue
    );

    let mut missing = rules.transaction(Request::new("GET"));
    assert_eq!(
        missing.process_response_headers().unwrap(),
        Outcome::Continue
    );

    let mut reused = rules.transaction(Request::new("GET").with_response_headers(&[Header {
        name: b"Content-Type",
        value: b"application/json; charset=utf-8",
    }]));
    assert_eq!(
        reused.process_response_headers().unwrap(),
        Outcome::Continue
    );
}

#[test]
fn response_content_type_attached_after_phase_one_is_not_retroactive() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule RESPONSE_CONTENT_TYPE \"@streq text/pear\" \"id:53719,phase:1,deny,status:467\"\n",
        "SecRule RESPONSE_CONTENT_TYPE \"@streq text/pear\" \"id:53720,phase:2,deny,status:468\"\n",
        "SecRule RESPONSE_CONTENT_TYPE \"@streq text/pear\" \"id:53723,phase:3,deny,status:469\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    let headers = [Header {
        name: b"Content-Type",
        value: b"text/pear",
    }];
    tx.attach_response_headers(&headers).unwrap();
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 469,
            rule_id: 53723
        }
    );
}

#[test]
fn response_content_type_preserves_token_whitespace() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule RESPONSE_CONTENT_TYPE \"@streq application/x-pear\" \"id:53702,phase:3,deny,status:452\"\n")
        .unwrap();

    // The media-type projection ends at `;`, but does not trim the bytes
    // before it. These controls distinguish leading and trailing padding.
    for (value, expected) in [
        (&b"application/x-pear; charset=utf-8"[..], true),
        (&b" application/x-pear; charset=utf-8"[..], false),
        (&b"application/x-pear ; charset=utf-8"[..], false),
        (&b"application/x-pear"[..], true),
    ] {
        let headers = [Header {
            name: b"Content-Type",
            value,
        }];
        let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
        let outcome = tx.process_response_headers().unwrap();
        assert_eq!(
            matches!(outcome, Outcome::Deny { rule_id: 53702, .. }),
            expected,
            "value={value:?}, outcome={outcome:?}"
        );
    }
}

#[test]
fn repeated_content_type_uses_last_field_for_scalar_projection() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule RESPONSE_CONTENT_TYPE \"@streq application/x-pear\" \"id:53730,phase:3,pass,nolog,setvar:TX.kind=%{RESPONSE_CONTENT_TYPE}\"\n",
        "SecRule TX:kind \"@streq application/x-pear\" \"id:53731,phase:3,deny,status:471\"\n",
    )).unwrap();
    for (headers, expected) in [
        (
            [
                Header {
                    name: b"cOnTeNt-TyPe",
                    value: b"application/x-pear; charset=utf-8",
                },
                Header {
                    name: b"Content-Type",
                    value: b"application/x-plum",
                },
            ],
            false,
        ),
        (
            [
                Header {
                    name: b"Content-Type",
                    value: b"application/x-plum",
                },
                Header {
                    name: b"cOnTeNt-TyPe",
                    value: b"application/x-pear; charset=utf-8",
                },
            ],
            true,
        ),
    ] {
        let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
        assert_eq!(
            tx.process_response_headers().unwrap(),
            if expected {
                Outcome::Deny {
                    status: 471,
                    rule_id: 53731,
                }
            } else {
                Outcome::Continue
            }
        );
        assert_eq!(tx.response_headers().unwrap().len(), 2);
    }
}

#[test]
fn response_content_type_is_available_in_runtime_macro_operands() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESPONSE_CONTENT_TYPE \"@streq text/pear\" \"id:53703,phase:3,pass,setvar:TX.label=%{RESPONSE_CONTENT_TYPE}\"\n",
            "SecRule TX:label \"@streq text/pear\" \"id:53704,phase:3,deny,status:454\"\n",
            "SecRule RESPONSE_CONTENT_TYPE \"@streq text/plum\" \"id:53705,phase:3,deny,status:455\"\n",
        ))
        .unwrap();
    for value in [b"text/pear".as_slice(), b"text/pear; charset=utf-8"] {
        let headers = [Header {
            name: b"Content-Type",
            value,
        }];
        let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
        assert_eq!(
            tx.process_response_headers().unwrap(),
            Outcome::Deny {
                status: 454,
                rule_id: 53704
            }
        );
    }
    let headers = [Header {
        name: b"Content-Type",
        value: b"text/plum; charset=utf-8",
    }];
    let mut plum = rules.transaction(Request::new("GET").with_response_headers(&headers));
    assert_eq!(
        plum.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 455,
            rule_id: 53705
        }
    );

    let absent_rules = Engine.load("SecRuleEngine On\nSecRule RESPONSE_CONTENT_TYPE \"@rx ^$\" \"id:53706,phase:3,deny,status:456\"\n").unwrap();
    let mut absent = absent_rules.transaction(Request::new("GET"));
    assert_eq!(
        absent.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 456,
            rule_id: 53706
        }
    );
}

#[test]
fn response_content_type_projection_and_assignment_are_phase_scoped() {
    let direct = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule RESPONSE_CONTENT_TYPE \"@streq text/pear\" \"id:53711,phase:3,deny,status:461\"\n",
    )).unwrap();
    let assignment = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule RESPONSE_CONTENT_TYPE \"@streq text/pear\" \"id:53712,phase:3,pass,setvar:TX.kind=%{RESPONSE_CONTENT_TYPE}\"\n",
        "SecRule TX:kind \"@streq text/pear\" \"id:53713,phase:3,deny,status:462\"\n",
    )).unwrap();
    for (value, expected) in [
        (&b"text/pear; charset=utf-8"[..], true),
        (&b"text/plum; charset=utf-8"[..], false),
    ] {
        let headers = [Header {
            name: b"Content-Type",
            value,
        }];
        let mut tx = direct.transaction(Request::new("GET").with_response_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_response_headers().unwrap(),
            if expected {
                Outcome::Deny {
                    status: 461,
                    rule_id: 53711,
                }
            } else {
                Outcome::Continue
            }
        );

        let mut tx = assignment.transaction(Request::new("GET").with_response_headers(&headers));
        assert_eq!(
            tx.process_response_headers().unwrap(),
            if expected {
                Outcome::Deny {
                    status: 462,
                    rule_id: 53713,
                }
            } else {
                Outcome::Continue
            }
        );
    }
    let mut no_content_type = assignment.transaction(Request::new("GET"));
    assert_eq!(
        no_content_type.process_response_headers().unwrap(),
        Outcome::Continue
    );

    let early = Engine.load("SecRuleEngine On\nSecRule RESPONSE_CONTENT_TYPE \"@streq text/pear\" \"id:53714,phase:1,deny,status:463\"\n").unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"text/pear",
    }];
    let mut tx = early.transaction(Request::new("GET").with_response_headers(&headers));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 463,
            rule_id: 53714
        }
    );
}

#[test]
fn absent_content_type_is_an_empty_scalar_for_direct_and_assigned_predicates() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule RESPONSE_CONTENT_TYPE \"@rx ^$\" \"id:53721,phase:3,pass,nolog,setvar:TX.kind=%{RESPONSE_CONTENT_TYPE}\"\n",
        "SecRule TX:kind \"@rx ^$\" \"id:53722,phase:3,deny,status:464\"\n",
    )).unwrap();
    let mut absent = rules.transaction(Request::new("GET"));
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        absent.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 464,
            rule_id: 53722
        }
    );
    assert_eq!(absent.tx_get("kind").unwrap(), Some(b"".as_slice()));

    let media = [Header {
        name: b"Content-Type",
        value: b"text/pear; charset=utf-8",
    }];
    let mut fresh = rules.transaction(Request::new("GET").with_response_headers(&media));
    assert_eq!(fresh.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.tx_get("kind").unwrap(), None);
}

#[test]
fn response_content_type_count_is_a_distinct_numeric_target() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule &RESPONSE_CONTENT_TYPE \"@eq 1\" \"id:53740,phase:3,pass,nolog,setvar:TX.seen=1\"\n",
        "SecRule TX:seen \"@streq 1\" \"id:53741,phase:3,deny,status:481\"\n",
    )).unwrap();
    for (headers, expected) in [
        // Scalar variables are represented by one scalar slot even when their
        // byte value is empty; this is intentionally not header cardinality.
        (None, true),
        (Some(&[][..]), true),
        (
            Some(
                &[Header {
                    name: b"Content-Type",
                    value: b"text/pear; charset=utf-8",
                }][..],
            ),
            true,
        ),
        (
            Some(
                &[
                    Header {
                        name: b"Content-Type",
                        value: b"text/plum",
                    },
                    Header {
                        name: b"Content-Type",
                        value: b"text/pear",
                    },
                ][..],
            ),
            true,
        ),
    ] {
        let request = headers.map_or_else(
            || Request::new("GET"),
            |h| Request::new("GET").with_response_headers(h),
        );
        let mut tx = rules.transaction(request);
        assert_eq!(
            tx.process_response_headers().unwrap(),
            if expected {
                Outcome::Deny {
                    status: 481,
                    rule_id: 53741,
                }
            } else {
                Outcome::Continue
            }
        );
    }
}

#[test]
fn response_content_type_count_uses_scalar_cardinality_not_header_count() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule &RESPONSE_CONTENT_TYPE \"@eq 0\" \"id:53750,phase:3,deny,status:490\"\n",
            "SecRule &RESPONSE_CONTENT_TYPE \"@eq 2\" \"id:53751,phase:3,deny,status:491\"\n",
            "SecRule &RESPONSE_CONTENT_TYPE \"@eq 1\" \"id:53752,phase:3,deny,status:492\"\n",
        ))
        .unwrap();

    // RESPONSE_CONTENT_TYPE is a scalar slot: an absent or empty host value
    // does not become zero values, and repeated Content-Type fields do not
    // turn it into a multi-value header collection.
    for headers in [
        None,
        Some(&[][..]),
        Some(
            &[Header {
                name: b"Content-Type",
                value: b"text/pear; charset=utf-8",
            }][..],
        ),
        Some(
            &[
                Header {
                    name: b"Content-Type",
                    value: b"text/plum",
                },
                Header {
                    name: b"Content-Type",
                    value: b"text/pear",
                },
            ][..],
        ),
    ] {
        let request = headers.map_or_else(
            || Request::new("GET"),
            |headers| Request::new("GET").with_response_headers(headers),
        );
        let mut tx = rules.transaction(request);
        assert_eq!(
            tx.process_response_headers().unwrap(),
            Outcome::Deny {
                status: 492,
                rule_id: 53752,
            }
        );
    }
}

#[test]
fn response_content_type_count_accepts_plain_text_comparators() {
    let matching = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule &RESPONSE_CONTENT_TYPE \"@streq 1\" \"id:53760,phase:3,deny,status:493\"\n",
        ))
        .unwrap();
    let nonmatching = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule &RESPONSE_CONTENT_TYPE \"@contains pear\" \"id:53761,phase:3,deny,status:494\"\n",
        ))
        .unwrap();

    for request in [
        Request::new("GET"),
        Request::new("GET").with_response_headers(&[]),
        Request::new("GET").with_response_headers(&[Header {
            name: b"Content-Type",
            value: b"application/x-pear; charset=utf-8",
        }]),
        Request::new("GET").with_response_headers(&[
            Header {
                name: b"Content-Type",
                value: b"application/x-plum",
            },
            Header {
                name: b"Content-Type",
                value: b"application/x-pear",
            },
        ]),
    ] {
        let mut tx = matching.transaction(request);
        assert_eq!(
            tx.process_response_headers().unwrap(),
            Outcome::Deny {
                status: 493,
                rule_id: 53760,
            }
        );
    }

    let mut tx = nonmatching.transaction(Request::new("GET").with_response_headers(&[
        Header {
            name: b"Content-Type",
            value: b"application/x-pear",
        },
        Header {
            name: b"Content-Type",
            value: b"application/x-plum",
        },
    ]));
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
}

#[test]
fn response_content_type_count_is_available_early_and_rejects_typed_suffixes() {
    let early = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule &RESPONSE_CONTENT_TYPE \"@streq 1\" \"id:53770,phase:1,pass,nolog,setvar:TX.counted=1\"\n",
            "SecRule TX:counted \"@streq 1\" \"id:53771,phase:3,deny,status:495\"\n",
        ))
        .unwrap();
    let mut tx = early.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 495,
            rule_id: 53771,
        }
    );

    let invalid = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule &RESPONSE_CONTENT_TYPE:fruit \"@eq 1\" \"id:53772,phase:3,pass\"\n",
    ));
    assert!(
        invalid.is_err(),
        "typed suffix must not be silently ignored"
    );
}
