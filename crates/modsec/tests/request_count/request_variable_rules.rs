use modsec::{Argument, Engine, Header, Outcome, Request};

fn run(rule: &str, req: Request<'_>) -> Outcome {
    let source = format!("SecRuleEngine On\n{rule}\n");
    let rules = Engine.load(&source).unwrap();
    rules.transaction(req).process_request_headers().unwrap()
}

#[test]
fn borrowed_header_collection_and_keyed_selector_match_duplicates_and_bytes() {
    let headers = [
        Header {
            name: b"X-Test",
            value: b"no",
        },
        Header {
            name: b"x-test",
            value: &[0xff, 0x00],
        },
    ];
    let req = Request::new("GET").with_headers(&headers);
    assert_eq!(
        run(
            r#"SecRule REQUEST_HEADERS "@streq \xff\x00" "id:9,phase:1,deny""#,
            req
        ),
        Outcome::Continue
    );
    let req = Request::new("GET").with_headers(&headers);
    assert_eq!(
        run(
            r#"SecRule REQUEST_HEADERS:X-Test "@streq no" "id:9,phase:1,deny""#,
            req
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 9
        }
    );
}

#[test]
fn missing_key_declines_and_method_remains_supported() {
    let headers = [Header {
        name: b"X",
        value: b"present",
    }];
    assert_eq!(
        run(
            r#"SecRule REQUEST_HEADERS:Missing "@streq present" "id:1,phase:1,deny""#,
            Request::new("POST").with_headers(&headers)
        ),
        Outcome::Continue
    );
    assert_eq!(
        run(
            r#"SecRule REQUEST_METHOD "@streq POST" "id:2,phase:1,deny""#,
            Request::new("POST")
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 2
        }
    );
}

#[test]
fn decoded_path_labels_exclude_query_and_keep_raw_uri_path_distinct() {
    use modsec::RequestVariables;
    let req = Request::with_uri(b"GET", b"/fruit%20basket/apple%20pie?q=x%20y");
    let val = |name: &[u8]| {
        RequestVariables::resolve(&req, name).unwrap()[0]
            .bytes
            .to_vec()
    };
    assert_eq!(val(b"PATH_INFO"), b"/fruit basket/apple pie");
    assert_eq!(val(b"REQUEST_FILENAME"), b"/fruit basket/apple pie");
    assert_eq!(val(b"REQUEST_BASENAME"), b"apple pie");
    assert_eq!(val(b"REQUEST_URI_PATH"), b"/fruit%20basket/apple%20pie");
    assert_eq!(
        val(b"REQUEST_URI_RAW"),
        b"/fruit%20basket/apple%20pie?q=x%20y"
    );
    assert_eq!(
        run(
            r#"SecRule REQUEST_FILENAME "@streq /fruit basket/apple pie" "id:4821,phase:1,deny""#,
            req
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 4821
        }
    );
    assert_eq!(
        run(
            r#"SecRule REQUEST_BASENAME "@streq apple pie" "id:4822,phase:1,deny""#,
            req
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 4822
        }
    );
    assert!(
        RequestVariables::resolve(&Request::with_uri(b"GET", b"/"), b"REQUEST_BASENAME").is_none()
    );
    assert!(
        RequestVariables::resolve(&Request::with_uri(b"GET", b"/fruit/"), b"REQUEST_BASENAME")
            .is_none()
    );
}

#[test]
fn uri_fragment_is_only_in_raw_caller_fields_not_semantic_scalars() {
    use modsec::RequestVariables;
    let raw = b"/menu?fruit=pear#harvest";
    let req = Request::with_uri(b"GET", raw).with_protocol(b"HTTP/1.1");
    let value = |name: &[u8]| {
        RequestVariables::resolve(&req, name).unwrap()[0]
            .bytes
            .to_vec()
    };
    assert_eq!(value(b"REQUEST_URI"), b"/menu?fruit=pear");
    assert_eq!(value(b"REQUEST_URI_RAW"), raw);
    assert_eq!(value(b"REQUEST_URI_PATH"), b"/menu");
    assert_eq!(value(b"REQUEST_FILENAME"), b"/menu");
    assert_eq!(value(b"REQUEST_BASENAME"), b"menu");
    assert_eq!(value(b"QUERY_STRING"), b"fruit=pear");
    assert_eq!(
        value(b"REQUEST_LINE"),
        b"GET /menu?fruit=pear#harvest HTTP/1.1"
    );

    let rules = Engine.load("SecRuleEngine On\nSecAction \"id:14321,phase:1,pass,nolog,setvar:TX.query=%{QUERY_STRING}\"\nSecRule TX:query \"@streq fruit=pear\" \"id:14323,phase:1,deny,status:420\"\n").unwrap();
    let mut tx = rules.transaction(req);
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 420,
            rule_id: 14323
        }
    );
}

#[test]
fn uri_fragment_projection_is_fresh_across_matching_transactions_and_later_phase() {
    use modsec::RequestVariables;
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecRequestBodyAccess On\n",
        "SecAction \"id:14331,phase:1,pass,nolog,setvar:TX.uri=%{REQUEST_URI},setvar:TX.query=%{QUERY_STRING},setvar:TX.filename=%{REQUEST_FILENAME},setvar:TX.leaf=%{REQUEST_BASENAME}\"\n",
        "SecRule REQUEST_URI \"@streq /menu?fruit=pear\" \"id:14332,phase:1,pass,log,msg:'uri=%{REQUEST_URI};query=%{QUERY_STRING};file=%{REQUEST_FILENAME};leaf=%{REQUEST_BASENAME}'\"\n",
        "SecRule TX:uri \"@streq /menu?fruit=pear\" \"id:14333,phase:2,deny,status:421\"\n",
    )).unwrap();
    for (target, uri, query) in [
        (
            &b"/menu?fruit=pear#harvest"[..],
            &b"/menu?fruit=pear"[..],
            &b"fruit=pear"[..],
        ),
        (
            &b"/menu?fruit=pear"[..],
            &b"/menu?fruit=pear"[..],
            &b"fruit=pear"[..],
        ),
        (&b"/menu#harvest"[..], &b"/menu"[..], &b""[..]),
        (&b"/menu"[..], &b"/menu"[..], &b""[..]),
    ] {
        let req = Request::with_uri(b"GET", target).with_protocol(b"HTTP/1.1");
        let fields = |name: &[u8]| {
            RequestVariables::resolve(&req, name).unwrap()[0]
                .bytes
                .clone()
        };
        assert_eq!(fields(b"REQUEST_URI"), uri);
        assert_eq!(fields(b"QUERY_STRING"), query);
        assert_eq!(fields(b"REQUEST_FILENAME").as_ref(), b"/menu");
        assert_eq!(fields(b"REQUEST_BASENAME").as_ref(), b"menu");
        assert_eq!(fields(b"REQUEST_URI_RAW"), target);
        assert_eq!(
            fields(b"REQUEST_LINE"),
            [b"GET ".as_slice(), target, b" HTTP/1.1"].concat()
        );
        let mut tx = rules.transaction(req);
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("uri").unwrap(), Some(uri));
        assert_eq!(tx.tx_get("query").unwrap(), Some(query));
        assert_eq!(tx.tx_get("filename").unwrap(), Some(&b"/menu"[..]));
        assert_eq!(tx.tx_get("leaf").unwrap(), Some(&b"menu"[..]));
        if target == b"/menu?fruit=pear#harvest" {
            assert_eq!(
                tx.message_text_bytes(0),
                Some(&b"uri=/menu?fruit=pear;query=fruit=pear;file=/menu;leaf=menu"[..])
            );
        }
        let expected = if uri == b"/menu?fruit=pear" {
            Outcome::Deny {
                status: 421,
                rule_id: 14333,
            }
        } else {
            Outcome::Continue
        };
        assert_eq!(tx.process_request_body().unwrap(), expected);
    }
}

#[test]
fn args_combined_size_is_a_numeric_public_rule_variable() {
    use modsec::Argument;
    let query = [
        Argument {
            name: b"a",
            value: b"xy",
        },
        Argument {
            name: b"a",
            value: b"",
        },
    ];
    let form = [Argument {
        name: b"bc",
        value: b"z",
    }];
    let req = Request::new("POST").with_argument_sources(Some(&query), Some(&form));
    assert_eq!(
        run(
            r#"SecRule ARGS_COMBINED_SIZE "@eq 7" "id:81,phase:1,deny""#,
            req
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 81
        }
    );
    let req = Request::new("POST").with_argument_sources(Some(&query), Some(&form));
    assert_eq!(
        run(
            r#"SecRule ARGS_COMBINED_SIZE "@eq 6" "id:82,phase:1,deny""#,
            req
        ),
        Outcome::Continue
    );
}

#[test]
fn args_combined_size_matches_native_v317_uri_probe_with_host_decoded_arguments() {
    use modsec::Argument;

    // These byte slices model the argument view after host URI decoding; this
    // test does not parse URI text. Native v3.0.17 directly matched the
    // corresponding URI inputs against literal sizes 7, 0, and 3.
    let cases: &[(&[Argument<'_>], Option<u64>)] = &[
        (
            &[
                Argument {
                    name: b"a",
                    value: b"xy",
                },
                Argument {
                    name: b"a",
                    value: b"",
                },
                Argument {
                    name: b"bc",
                    value: b"z",
                },
            ],
            Some(7),
        ),
        (&[], Some(0)),
        (
            &[Argument {
                name: b"a",
                value: b"xy",
            }],
            Some(3),
        ), // /?a=x%79
        (
            &[Argument {
                name: b"a",
                value: b"xy",
            }],
            Some(3),
        ), // /?%61=xy
        (
            &[Argument {
                name: b"x",
                value: b"yz",
            }],
            Some(3),
        ), // /?x=yz
        (
            &[
                Argument {
                    name: b"a",
                    value: b"xy",
                },
                Argument {
                    name: b"a",
                    value: b"",
                },
            ],
            None,
        ), // /?a=xy&a=: not 7, 0, or 3
        (
            &[
                Argument {
                    name: b"a",
                    value: b"xy",
                },
                Argument {
                    name: b"a",
                    value: b"",
                },
                Argument {
                    name: b"bc",
                    value: b"z",
                },
                Argument {
                    name: b"extra",
                    value: b"1",
                },
            ],
            None,
        ), // additional URI argument: not 7, 0, or 3
    ];
    for (index, (arguments, expected_size)) in cases.iter().enumerate() {
        let request = Request::new("GET").with_arguments(arguments);
        for (size, rule_id) in [(7, 101), (0, 102), (3, 103)] {
            let result = run(
                &format!("SecRule ARGS_COMBINED_SIZE \"@eq {size}\" \"id:{rule_id},phase:1,deny\""),
                request,
            );
            let should_match = expected_size.is_some_and(|expected| expected == size);
            assert_eq!(
                result,
                if should_match {
                    Outcome::Deny {
                        status: 403,
                        rule_id,
                    }
                } else {
                    Outcome::Continue
                },
                "case {index}, literal {size}"
            );
        }
    }
}

#[test]
fn args_combined_size_empty_absent_and_transactions_are_isolated() {
    use modsec::Argument;

    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS_COMBINED_SIZE \"@eq 0\" \"id:91,phase:1,deny\"\n",
            "SecRule ARGS_COMBINED_SIZE \"@eq 3\" \"id:92,phase:1,deny\"\n",
        ))
        .unwrap();
    let empty: [Argument<'_>; 0] = [];
    for req in [
        Request::new("GET"),
        Request::new("GET").with_argument_sources(Some(&empty), None),
        Request::new("GET").with_argument_sources(None, Some(&empty)),
    ] {
        assert_eq!(
            rules.transaction(req).process_request_headers().unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id: 91
            }
        );
    }
    let populated = [Argument {
        name: b"x",
        value: b"yz",
    }];
    assert_eq!(
        rules
            .transaction(Request::new("GET").with_arguments(&populated))
            .process_request_headers()
            .unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 92
        }
    );
    assert_eq!(
        rules
            .transaction(Request::new("GET"))
            .process_request_headers()
            .unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 91
        }
    );
}

#[test]
fn args_combined_size_decoded_bytes_and_malformed_target_classification() {
    use modsec::Argument;

    // The host supplies already-decoded argument bytes. Three UTF-8 bytes for
    // the name plus three for the value produce a combined size of six.
    let arguments = [Argument {
        name: "진".as_bytes(),
        value: "마".as_bytes(),
    }];
    assert_eq!(
        run(
            r#"SecRule ARGS_COMBINED_SIZE "@eq 6" "id:93,phase:1,deny""#,
            Request::new("GET").with_arguments(&arguments)
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 93
        }
    );
    assert!(Engine
        .load("SecRuleEngine On\nSecRule ARGS_COMBINED_SIZE:bad \"@eq 0\" \"id:94,phase:1,deny\"\n")
        .is_err());
}

#[test]
fn request_basename_matches_path_component_without_query_and_is_transaction_local() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_BASENAME \"@streq login.php\" \"id:90,phase:1,deny\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/one/two/login.php?k=v"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 90
        }
    );

    for uri in [b"/one/two/".as_slice(), b"/", b"?only=query", b""] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Continue,
            "{uri:?}"
        );
    }
    let mut tx = rules.transaction(Request::with_uri(
        b"GET",
        b"/elsewhere/file.txt?q=login.php",
    ));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn request_basename_handles_empty_root_extension_and_trailing_separator() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_BASENAME \"@streq archive.tar\" \"id:91,phase:1,deny\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/archive.tar?x=1"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 91
        }
    );
    for uri in [b"archive.tar?x=1".as_slice(), b"/folder/", b"/", b""] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    }
}

#[test]
fn negated_collection_operators_match_any_nonmatching_candidate() {
    for operator in ["!@contains foo", "!@rx foo"] {
        let rule = format!("SecRule REQUEST_HEADERS:X \"{operator}\" \"id:79,phase:1,deny\"");
        let mixed = [
            Header {
                name: b"X",
                value: b"foo",
            },
            Header {
                name: b"X",
                value: b"bar",
            },
        ];
        assert_eq!(
            run(&rule, Request::new("GET").with_headers(&mixed)),
            Outcome::Deny {
                status: 403,
                rule_id: 79
            },
            "one nonmatching candidate satisfies {operator}"
        );

        let all_miss = [
            Header {
                name: b"X",
                value: b"bar",
            },
            Header {
                name: b"X",
                value: b"baz",
            },
        ];
        assert_eq!(
            run(&rule, Request::new("GET").with_headers(&all_miss)),
            Outcome::Deny {
                status: 403,
                rule_id: 79
            },
            "all present candidates satisfy {operator}"
        );
        let all_hit = [
            Header {
                name: b"X",
                value: b"foo",
            },
            Header {
                name: b"X",
                value: b"food",
            },
        ];
        assert_eq!(
            run(&rule, Request::new("GET").with_headers(&all_hit)),
            Outcome::Continue,
            "no candidate satisfies {operator} when every value matches positively"
        );
        assert_eq!(
            run(&rule, Request::new("GET")),
            Outcome::Continue,
            "absence does not satisfy negated operator {operator}"
        );
    }
}

#[test]
fn target_lists_match_either_target_and_reject_unsupported_members() {
    let rule = r#"SecRule REQUEST_METHOD|REQUEST_HEADERS:X "@streq GET" "id:77,phase:1,deny""#;
    assert_eq!(
        run(rule, Request::new("GET")),
        Outcome::Deny {
            status: 403,
            rule_id: 77
        }
    );
    let headers = [Header {
        name: b"X",
        value: b"GET",
    }];
    assert_eq!(
        run(rule, Request::new("POST").with_headers(&headers)),
        Outcome::Deny {
            status: 403,
            rule_id: 77
        }
    );
    assert_eq!(run(rule, Request::new("POST")), Outcome::Continue);
    assert!(Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD|UNKNOWN_SELECTOR \"@streq GET\" \"id:78,phase:1,deny\"\n").is_err());
}

#[test]
fn public_engine_applies_compiled_collection_exclusions() {
    let headers = [
        Header {
            name: b"X-Skip",
            value: b"match",
        },
        Header {
            name: b"X-Keep",
            value: b"match",
        },
        Header {
            name: b"x-keep",
            value: b"match",
        },
    ];
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        r#"SecRule REQUEST_HEADERS|!REQUEST_HEADERS:X-Skip "@streq match" "id:780,phase:1,deny,status:418""#,
        "\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 780
        }
    );

    // A scalar family accepted by the legacy target resolver remains active
    // when the same rule also carries a compiled collection exclusion.
    let mixed = Engine.load(concat!(
        "SecRuleEngine On\n",
        r#"SecRule REQUEST_METHOD|REQUEST_HEADERS|!REQUEST_HEADERS:X-Skip "@streq GET" "id:782,phase:1,deny""#,
        "\n",
    )).unwrap();
    assert_eq!(
        mixed
            .transaction(Request::new("GET").with_headers(&headers))
            .process_request_headers()
            .unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 782
        }
    );

    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        r#"SecRule REQUEST_HEADERS|!REQUEST_HEADERS:/^X-Keep$/ "@streq match" "id:781,phase:1,deny""#,
        "\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 781
        }
    );
}

#[test]
fn excluded_scalar_is_not_reintroduced_as_a_positive_mixed_target() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        r#"SecRule REQUEST_METHOD|ARGS|!REQUEST_METHOD "@streq POST" "id:783,phase:1,deny,status:403""#,
        "\n",
    )).unwrap();
    // POST is the only present candidate matching the operator, and it is
    // excluded. The positive ARGS selector remains available independently.
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);

    let arguments = [Argument {
        name: b"q",
        value: b"POST",
    }];
    let mut tx = rules.transaction(Request::new("POST").with_arguments(&arguments));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 783
        }
    );
}

#[test]
fn public_engine_exclusion_only_never_selects_and_mixed_names_preserve_inclusions() {
    let headers = [
        Header {
            name: b"X-Excluded",
            value: b"hit",
        },
        Header {
            name: b"X-Included",
            value: b"hit",
        },
    ];
    let only_excluded = Engine.load(concat!(
        "SecRuleEngine On\n",
        r#"SecRule REQUEST_HEADERS:Missing|!REQUEST_HEADERS:X-Excluded "@streq hit" "id:783,phase:1,deny""#,
        "\n",
    )).unwrap();
    assert_eq!(
        only_excluded
            .transaction(Request::new("GET").with_headers(&headers))
            .process_request_headers()
            .unwrap(),
        Outcome::Continue
    );

    let mixed = Engine.load(concat!(
        "SecRuleEngine On\n",
        r#"SecRule REQUEST_HEADERS:Missing|REQUEST_HEADERS:X-Included|!REQUEST_HEADERS:X-Excluded "@streq hit" "id:784,phase:1,deny""#,
        "\n",
    )).unwrap();
    assert_eq!(
        mixed
            .transaction(Request::new("GET").with_headers(&headers))
            .process_request_headers()
            .unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 784
        }
    );
}

#[test]
fn compiled_exact_names_are_ascii_case_insensitive_and_related_families_fall_back() {
    let headers = [Header {
        name: b"X-Skip",
        value: b"hit",
    }];
    let args = [Argument {
        name: b"q",
        value: b"hit",
    }];

    // Exact positives and exclusions use the same ASCII-insensitive lookup as
    // the established public variable resolver.
    let header_rule = Engine.load(concat!(
        "SecRuleEngine On\n",
        r#"SecRule REQUEST_HEADERS:x-skip|!REQUEST_HEADERS:X-SKIP "@streq hit" "id:785,phase:1,deny""#,
        "\n",
    )).unwrap();
    assert_eq!(
        header_rule
            .transaction(Request::new("GET").with_headers(&headers))
            .process_request_headers()
            .unwrap(),
        Outcome::Continue
    );

    let arg_rule = Engine.load(concat!(
        "SecRuleEngine On\n",
        r#"SecRule ARGS:Q|!ARGS:q|REQUEST_HEADERS|!REQUEST_HEADERS:X-None "@streq hit" "id:786,phase:1,deny""#,
        "\n",
    )).unwrap();
    assert_eq!(
        arg_rule
            .transaction(Request::new("GET").with_arguments(&args))
            .process_request_headers()
            .unwrap(),
        Outcome::Continue
    );

    // Prefix-sharing variable families are not compiled collection selectors;
    // exclusions in another family must not suppress their legacy resolution.
    let args_get = Engine.load(concat!(
        "SecRuleEngine On\n",
        r#"SecRule ARGS_GET|REQUEST_HEADERS|!REQUEST_HEADERS:X-Skip "@streq hit" "id:787,phase:1,deny""#,
        "\n",
    )).unwrap();
    assert_eq!(
        args_get
            .transaction(Request::new("GET").with_argument_sources(Some(&args), None))
            .process_request_headers()
            .unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 787
        }
    );

    let related = Engine.load(concat!(
        "SecRuleEngine On\n",
        r#"SecRule ARGS_POST|ARGS_NAMES|REQUEST_HEADERS_NAMES|REQUEST_HEADERS_COUNT|REQUEST_HEADERS|!REQUEST_HEADERS:X-None "@streq hit" "id:788,phase:1,deny""#,
        "\n",
    )).unwrap();
    let post_args = [Argument {
        name: b"q",
        value: b"hit",
    }];
    assert_eq!(
        related
            .transaction(
                Request::new("POST")
                    .with_argument_sources(None, Some(&post_args))
                    .with_headers(&headers)
            )
            .process_request_headers()
            .unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 788
        }
    );
}

#[test]
fn ipmatch_compiles_and_executes_request_tx_negative_and_cidr_rules() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD|REQUEST_URI \"@ipMatch 192.0.2.0/24,2001:db8::1\" \"id:80,phase:1,deny\"\n",
        "SecRule REQUEST_METHOD \"@streq SET\" \"id:81,phase:1,pass,setvar:tx.client_ip=192.0.2.17\"\n",
        "SecRule TX:client_ip \"@ipMatch 192.0.2.0/24\" \"id:82,phase:1,deny\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"192.0.2.17"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 80
        }
    );
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq SET\" \"id:83,phase:1,pass,setvar:tx.client_ip=203.0.113.8\"\n",
        "SecRule TX:client_ip \"!@ipMatch 192.0.2.0/24\" \"id:84,phase:1,deny\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("SET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 84
        }
    );
    // A missing TX variable must not match either polarity. In particular,
    // negation must not turn absence into a match and trigger an action.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule TX:unset \"@ipMatch 192.0.2.0/24\" \"id:87,phase:1,deny\"\n",
            "SecRule TX:unset \"!@ipMatch 192.0.2.0/24\" \"id:88,phase:1,deny\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(
        Engine
            .load("SecRule REQUEST_METHOD \"@ipMatch 192.0.2.0/33\" \"id:85,phase:1,deny\"\n")
            .is_err()
    );
    assert!(
        Engine
            .load("SecRule REQUEST_METHOD \"@ipMatch @/etc/passwd\" \"id:86,phase:1,deny\"\n")
            .is_err()
    );
}

#[test]
fn ipmatch_named_header_selector_uses_compiled_matcher_for_each_value() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:X-Synthetic-Address \"@ipMatch 192.0.2.0/24\" \"id:901,phase:1,deny\"\n",
    );
    let rules = Engine.load(source).expect("header ipMatch loads");
    for value in [b"192.0.2.44".as_slice(), b"192.0.2.45"] {
        let headers = [Header {
            name: b"X-Synthetic-Address",
            value,
        }];
        assert_eq!(
            rules
                .transaction(Request::new("GET").with_headers(&headers))
                .process_request_headers()
                .unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id: 901
            }
        );
    }
    let miss = [Header {
        name: b"X-Synthetic-Address",
        value: b"198.51.100.8",
    }];
    assert_eq!(
        rules
            .transaction(Request::new("GET").with_headers(&miss))
            .process_request_headers()
            .unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        rules
            .transaction(Request::new("GET"))
            .process_request_headers()
            .unwrap(),
        Outcome::Continue
    );
    let multi = [
        Header {
            name: b"X-Synthetic-Address",
            value: b"198.51.100.8",
        },
        Header {
            name: b"X-Synthetic-Address",
            value: b"192.0.2.45",
        },
    ];
    assert_eq!(
        rules
            .transaction(Request::new("GET").with_headers(&multi))
            .process_request_headers()
            .unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 901
        }
    );
    assert!(Engine.load("SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Synthetic-Address \"@ipMatch 192.0.2.256\" \"id:902,phase:1,deny\"\n").is_err());
}

#[test]
fn uri_query_and_cookie_selectors_execute_via_engine() {
    let headers = [Header {
        name: b"Cookie",
        value: b"sid=abc; empty=",
    }];
    let uri = Request::with_uri(b"GET", b"/path?q=yes");
    assert_eq!(
        run(
            r#"SecRule REQUEST_URI "@streq /path?q=yes" "id:3,phase:1,deny""#,
            uri
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 3
        }
    );
    let query = Request::with_uri(b"GET", b"/path?q=yes");
    assert_eq!(
        run(
            r#"SecRule QUERY_STRING "@streq q=yes" "id:4,phase:1,deny""#,
            query
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 4
        }
    );
    let query_argument = Request::with_uri(b"GET", b"/fruit?label=pear+tree");
    assert_eq!(
        run(
            r#"SecRule ARGS_GET:label "@streq pear tree" "id:7,phase:1,deny""#,
            query_argument
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 7
        }
    );
    let explicit_empty: [modsec::Argument<'_>; 0] = [];
    let host_override =
        Request::with_uri(b"GET", b"/fruit?label=pear").with_arguments(&explicit_empty);
    assert_eq!(
        run(
            r#"SecRule ARGS_GET:label "@streq pear" "id:8,phase:1,deny""#,
            host_override
        ),
        Outcome::Continue
    );
    let cookie = Request::new("GET").with_headers(&headers);
    assert_eq!(
        run(
            r#"SecRule REQUEST_COOKIES:sid "@streq abc" "id:5,phase:1,deny""#,
            cookie
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 5
        }
    );
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRule ARGS: \"@streq x\" \"id:6,phase:1,deny\"\n")
            .is_err()
    );
}

#[test]
fn query_string_scalar_is_initialized_without_delimiter_and_keeps_boundaries() {
    for (id, uri) in [(7101, b"/fruit".as_slice()), (7102, b"/fruit?")] {
        assert_eq!(
            run(
                &format!(r#"SecRule QUERY_STRING "@rx ^$" "id:{id},phase:1,deny"#),
                Request::with_uri(b"GET", uri)
            ),
            Outcome::Deny {
                status: 403,
                rule_id: id
            }
        );
        assert_eq!(
            run(
                &format!(r#"SecRule QUERY_STRING "@eq 0" "id:{id},phase:1,deny,t:length"#),
                Request::with_uri(b"GET", uri)
            ),
            Outcome::Deny {
                status: 403,
                rule_id: id
            }
        );
    }
    assert_eq!(
        run(
            r#"SecRule QUERY_STRING "@streq label=pear" "id:7103,phase:1,deny""#,
            Request::with_uri(b"GET", b"/fruit?label=pear")
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 7103
        }
    );
    // A missing dictionary member remains absent, not an empty scalar.
    assert_eq!(
        run(
            r#"SecRule ARGS_GET:missing "@rx ^$" "id:7104,phase:1,deny""#,
            Request::with_uri(b"GET", b"/fruit?label=pear")
        ),
        Outcome::Continue
    );
}

#[test]
fn request_uri_is_decoded_and_retains_query_while_raw_is_borrowed() {
    type UriCase<'a> = (&'a [u8], &'a [u8], &'a [u8], &'a [u8]);
    let cases: &[UriCase<'_>] = &[
        (
            b"/raw/%2f?x=1+2",
            b"/raw//?x=1+2",
            b"x=1+2",
            b"/raw/%2f?x=1+2",
        ),
        (b"/Case?Q=Yes", b"/Case?Q=Yes", b"Q=Yes", b"/Case?Q=Yes"),
        (b"/no-query", b"/no-query", b"", b"/no-query"),
        (b"?", b"?", b"", b"?"),
        (b"/p?x=%2f+z", b"/p?x=/+z", b"x=%2f+z", b"/p?x=%2f+z"),
    ];
    for &(raw, decoded, query, raw_target) in cases {
        assert_eq!(
            Request::with_uri(b"GET", raw).uri(),
            raw,
            "request input remains borrowed and unchanged"
        );
        assert_eq!(
            run(
                &format!(
                    r#"SecRule REQUEST_URI "{} {}" "id:31,phase:1,deny""#,
                    if decoded.is_empty() { "@rx" } else { "@streq" },
                    if decoded.is_empty() {
                        "^$".to_owned()
                    } else {
                        String::from_utf8_lossy(decoded).into_owned()
                    }
                ),
                Request::with_uri(b"GET", raw),
            ),
            Outcome::Deny {
                status: 403,
                rule_id: 31
            },
            "REQUEST_URI decoding/query for {raw:?}"
        );
        assert_eq!(
            run(
                &format!(
                    r#"SecRule REQUEST_URI_RAW "{} {}" "id:32,phase:1,deny""#,
                    if raw_target.is_empty() {
                        "@rx"
                    } else {
                        "@streq"
                    },
                    if raw_target.is_empty() {
                        "^$".to_owned()
                    } else {
                        String::from_utf8_lossy(raw_target).into_owned()
                    }
                ),
                Request::with_uri(b"GET", raw),
            ),
            Outcome::Deny {
                status: 403,
                rule_id: 32
            },
            "REQUEST_URI_RAW retains {raw:?}"
        );
        if raw.contains(&b'?') {
            assert_eq!(
                run(
                    &format!(
                        r#"SecRule QUERY_STRING "{} {}" "id:33,phase:1,deny""#,
                        if query.is_empty() { "@rx" } else { "@streq" },
                        if query.is_empty() {
                            "^$".to_owned()
                        } else {
                            String::from_utf8_lossy(query).into_owned()
                        }
                    ),
                    Request::with_uri(b"GET", raw),
                ),
                Outcome::Deny {
                    status: 403,
                    rule_id: 33
                },
                "query bytes for {raw:?}"
            );
        }
    }
}

#[test]
fn cookie_collections_named_duplicates_empty_values_and_absence_execute() {
    let headers = [
        Header {
            name: b"Cookie",
            value: b"color=blue; fruit=pear; color=; color=green",
        },
        Header {
            name: b"cookie",
            value: b"fruit=apple",
        },
    ];
    let req = Request::new("GET").with_headers(&headers);
    assert_eq!(
        run(
            r#"SecRule REQUEST_COOKIES:color "@streq green" "id:31,phase:1,deny""#,
            req
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 31
        }
    );
    // Native v3.0.17 control: dictionary keyed-value lookup is ASCII-case-insensitive,
    // while REQUEST_COOKIES_NAMES returns original spelling for value matching.
    assert_eq!(
        run(
            r#"SecRule REQUEST_COOKIES:color "@streq blue" "id:36,phase:1,deny""#,
            Request::new("GET").with_headers(&[Header {
                name: b"Cookie",
                value: b"Color=blue"
            }])
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 36
        }
    );
    assert_eq!(
        run(
            r#"SecRule REQUEST_COOKIES_NAMES "@streq color" "id:37,phase:1,deny""#,
            Request::new("GET").with_headers(&[Header {
                name: b"Cookie",
                value: b"Color=blue"
            }])
        ),
        Outcome::Continue
    );
    assert_eq!(
        run(
            r#"SecRule REQUEST_COOKIES_NAMES "@streq fruit" "id:32,phase:1,deny""#,
            Request::new("GET").with_headers(&headers)
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 32
        }
    );
    assert_eq!(
        run(
            r#"SecRule REQUEST_COOKIES_COUNT "@streq 5" "id:33,phase:1,deny""#,
            Request::new("GET").with_headers(&headers)
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 33
        }
    );
    assert_eq!(
        run(
            r#"SecRule REQUEST_COOKIES:missing "@streq pear" "id:34,phase:1,deny""#,
            Request::new("GET").with_headers(&headers)
        ),
        Outcome::Continue
    );
    assert_eq!(
        run(
            r#"SecRule REQUEST_COOKIES:color "@rx ^$" "id:35,phase:1,deny""#,
            Request::new("GET").with_headers(&headers)
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 35
        }
    );
}

#[test]
fn numeric_request_header_collection_compares_each_candidate_in_order() {
    let rule = r#"SecRule REQUEST_HEADERS:X-Fruit-Count "@gt 9" "id:916,phase:1,deny""#;
    let headers = [Header {
        name: b"X-Fruit-Count",
        value: b"4",
    }];
    assert_eq!(
        run(rule, Request::new("GET").with_headers(&headers)),
        Outcome::Continue
    );
    let headers = [
        Header {
            name: b"X-Fruit-Count",
            value: b"4",
        },
        Header {
            name: b"X-Fruit-Count",
            value: b"10",
        },
    ];
    assert_eq!(
        run(rule, Request::new("GET").with_headers(&headers)),
        Outcome::Deny {
            status: 403,
            rule_id: 916
        }
    );
    assert_eq!(run(rule, Request::new("GET")), Outcome::Continue);
    let boundary = [Header {
        name: b"X-Fruit-Count",
        value: b"9",
    }];
    assert_eq!(
        run(rule, Request::new("GET").with_headers(&boundary)),
        Outcome::Continue
    );
    let malformed =
        r#"SecRule REQUEST_HEADERS:X-Fruit-Count "@gt not-a-number" "id:917,phase:1,deny""#;
    assert_eq!(
        run(malformed, Request::new("GET").with_headers(&headers)),
        Outcome::Deny {
            status: 403,
            rule_id: 917
        }
    );
}

#[test]
fn keyed_response_header_numeric_predicate_is_response_phase_only() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:918,phase:3,pass,nolog,setvar:TX.limit=3\"\n",
        "SecRule RESPONSE_HEADERS:X-Fruit-Count \"@gt %{TX.limit}\" \"id:919,phase:3,deny,status:419,t:length\"\n",
    )).unwrap();
    for (value, expected) in [(b"pear".as_slice(), true), (b"fig", false), (b"", false)] {
        let response = [Header {
            name: b"X-Fruit-Count",
            value,
        }];
        let mut tx = rules.transaction(Request::new("GET").with_response_headers(&response));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_response_headers().unwrap(),
            if expected {
                Outcome::Deny {
                    status: 419,
                    rule_id: 919,
                }
            } else {
                Outcome::Continue
            }
        );
    }
    let mut missing = rules.transaction(Request::new("GET"));
    assert_eq!(
        missing.process_response_headers().unwrap(),
        Outcome::Continue
    );
    let response = [Header {
        name: b"X-Fruit-Count",
        value: b"0",
    }];
    let mut zero = rules.transaction(Request::new("GET").with_response_headers(&response));
    assert_eq!(zero.process_response_headers().unwrap(), Outcome::Continue);
}

#[test]
fn unsupported_variable_and_operator_are_errors() {
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRule UNKNOWN_SELECTOR \"@streq /\" \"id:1,phase:1,deny\"\n")
            .is_err()
    );
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRule REQUEST_HEADERS \"@gt 1\" \"id:1,phase:1,deny\"\n")
            .is_err()
    );
    assert!(
        Engine
            .load("SecRule REQUEST_COOKIES:fruit \"@gt 1\" \"id:1,phase:1,deny\"\n")
            .is_err(),
        "numeric predicates must remain unsupported for request cookies"
    );
}

#[test]
fn phrase_operator_matches_selected_headers_and_applies_negation() {
    let matching = [
        Header {
            name: b"X-Test",
            value: b"ordinary",
        },
        Header {
            name: b"X-Test",
            value: b"the malicious phrase",
        },
    ];
    let rule = r#"SecRule REQUEST_HEADERS:X-Test "@pm malicious phrase" "id:79,phase:1,deny""#;
    assert_eq!(
        run(rule, Request::new("GET").with_headers(&matching)),
        Outcome::Deny {
            status: 403,
            rule_id: 79
        }
    );

    let clean = [Header {
        name: b"X-Test",
        value: b"ordinary",
    }];
    let negated = r#"SecRule REQUEST_HEADERS:X-Test "!@pm malicious phrase" "id:80,phase:1,deny""#;
    assert_eq!(
        run(negated, Request::new("GET").with_headers(&clean)),
        Outcome::Deny {
            status: 403,
            rule_id: 80
        }
    );
    assert_eq!(
        run(negated, Request::new("GET").with_headers(&matching)),
        Outcome::Continue
    );
}

#[test]
fn validation_operator_runs_over_collection_candidates_and_negation() {
    let invalid = [Header {
        name: b"X-Fruit-Label",
        value: &[0xff],
    }];
    let valid = [Header {
        name: b"X-Fruit-Label",
        value: b"apple",
    }];
    assert_eq!(
        run(
            r#"SecRule REQUEST_HEADERS:X-Fruit-Label "@validateUtf8Encoding" "id:901,phase:1,deny""#,
            Request::new("GET").with_headers(&invalid)
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 901
        }
    );
    assert_eq!(
        run(
            r#"SecRule REQUEST_HEADERS:X-Fruit-Label "!@validateUtf8Encoding" "id:902,phase:1,deny""#,
            Request::new("GET").with_headers(&valid)
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 902
        }
    );
    assert_eq!(
        run(
            r#"SecRule REQUEST_HEADERS:X-Fruit-Label "@validateUtf8Encoding" "id:903,phase:1,deny""#,
            Request::new("GET").with_headers(&valid)
        ),
        Outcome::Continue
    );
    assert_eq!(
        run(
            r#"SecRule REQUEST_HEADERS:X-Fruit-Label "@validateUtf8Encoding" "id:904,phase:1,deny""#,
            Request::new("GET")
        ),
        Outcome::Continue
    );
    let multiple = [
        Header {
            name: b"X-Fruit-Label",
            value: b"pear",
        },
        Header {
            name: b"X-Fruit-Label",
            value: &[0xff],
        },
    ];
    assert_eq!(
        run(
            r#"SecRule REQUEST_HEADERS:X-Fruit-Label "@validateUtf8Encoding" "id:905,phase:1,deny""#,
            Request::new("GET").with_headers(&multiple)
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 905
        }
    );
    let source = "SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit-Label \"@notAnOperator\" \"id:906,phase:1,deny\"\n";
    assert!(Engine.load(source).is_err());
}

#[test]
fn source_specific_argument_targets_with_named_exclusion_select_values() {
    let query = [
        Argument {
            name: b"fruit",
            value: b"pear",
        },
        Argument {
            name: b"fruit",
            value: b"apple",
        },
        Argument {
            name: b"color",
            value: b"green",
        },
    ];
    let form = [
        Argument {
            name: b"fruit",
            value: b"pear",
        },
        Argument {
            name: b"fruit",
            value: b"apple",
        },
        Argument {
            name: b"color",
            value: b"green",
        },
    ];
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule ARGS_GET|!ARGS_GET:color \"@streq pear\" \"id:8701,phase:1,pass,log,msg:'query retained fruit'\"\n",
        "SecRule ARGS_GET|!ARGS_GET:color \"@streq green\" \"id:8702,phase:1,pass,log,msg:'query must not select form'\"\n",
    )).unwrap();
    let mut tx =
        rules.transaction(Request::new("GET").with_argument_sources(Some(&query), Some(&form)));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 8701);

    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule ARGS_POST|!ARGS_POST:color \"@streq pear\" \"id:8703,phase:2,pass,log,msg:'form retained fruit'\"\n",
        "SecRule ARGS_POST|!ARGS_POST:color \"@streq query-only\" \"id:8704,phase:2,pass,log,msg:'post absent control'\"\n",
    )).unwrap();
    let mut tx =
        rules.transaction(Request::new("POST").with_argument_sources(Some(&query), Some(&form)));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    // Native v3.0.17 does not expose ordinary ARGS_POST during phase 1.
    assert!(tx.messages().is_empty());
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 8703);
}

#[test]
fn aggregate_args_readback_includes_authoritative_host_form_even_when_empty() {
    use modsec::RequestVariables;
    let query = [Argument {
        name: b"fruit",
        value: b"pear",
    }];
    let form = [
        Argument {
            name: b"fruit",
            value: b"apple",
        },
        Argument {
            name: b"fruit",
            value: b"plum",
        },
    ];
    let request = Request::with_uri(b"POST", b"/fruit?fruit=pear")
        .with_argument_sources(Some(&query), Some(&form));
    let values = RequestVariables::resolve(&request, b"ARGS:fruit").unwrap();
    assert_eq!(
        values.iter().map(|v| v.bytes.as_ref()).collect::<Vec<_>>(),
        [b"pear".as_slice(), b"apple", b"plum"]
    );

    let empty: [Argument<'_>; 0] = [];
    let request = Request::with_uri(b"POST", b"/fruit?fruit=pear")
        .with_argument_sources(Some(&query), Some(&empty));
    assert_eq!(
        RequestVariables::resolve(&request, b"ARGS:fruit")
            .unwrap()
            .len(),
        1
    );
    assert!(
        RequestVariables::resolve(&request, b"ARGS_POST")
            .unwrap()
            .is_empty()
    );
}

#[test]
fn generated_json_members_flow_through_phase_two_tx_and_later_phase_five_readers() {
    let body = br#"{"fruit":"pear"}"#;
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let request = Request::with_uri(b"POST", b"/fruit?noise=blue")
        .with_headers(&headers)
        .with_request_body(body);
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecRequestBodyAccess On\nSecAction \"id:14470,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\n",
        "SecRule ARGS:json.fruit \"@streq pear\" \"id:14471,phase:2,pass,log,setvar:TX.fruit=%{ARGS:json.fruit},msg:'phase2=%{ARGS:json.fruit}'\"\n",
        "SecRule ARGS_NAMES:json.fruit \"@streq json.fruit\" \"id:14473,phase:2,pass,log,msg:'generated name'\"\n",
        "SecRule ARGS_COUNT \"@eq 2\" \"id:14474,phase:2,pass,log,msg:'combined count'\"\n",
        "SecRule ARGS_GET:json.fruit \"@streq pear\" \"id:14475,phase:2,pass,log,msg:'source-specific control'\"\n",
        "SecAction \"id:14476,phase:2,pass,log,msg:'source macro control',logdata:'get=<%{ARGS_GET.json.fruit}>;post=<%{ARGS_POST.json.fruit}>'\"\n",
        "SecRule TX:fruit \"@streq pear\" \"id:14472,phase:5,pass,log,msg:'phase5=%{TX.fruit}'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(request);
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [14471, 14473, 14474, 14476]
    );
    assert_eq!(tx.messages()[3].logdata.as_deref(), Some("get=<>;post=<>"));
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(&b"pear"[..]));
    assert_eq!(tx.message_text_bytes(0), Some(&b"phase2=pear"[..]));
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.message_text_bytes(4), Some(&b"phase5=pear"[..]));
}

#[test]
fn modsec_build_is_a_case_insensitive_read_only_scalar() {
    use modsec::RequestVariables;
    let request = Request::new("GET");
    for spelling in [b"MODSEC_BUILD".as_slice(), b"modsec_build", b"ModSec_Build"] {
        let values = RequestVariables::resolve(&request, spelling).expect("registered scalar");
        assert_eq!(values.len(), 1);
        assert_eq!(values[0].bytes.as_ref(), b"030017100");
        assert_eq!(values[0].key, None);
    }
    assert!(RequestVariables::resolve(&request, b"MODSEC_BUILD:fruit").is_none());
    assert!(RequestVariables::resolve(&request, b"MODSEC_BUILD_COUNT").is_none());
    assert_eq!(
        run(
            r#"SecRule modsec_build "@streq 030017100" "id:241301,phase:1,pass""#,
            request
        ),
        Outcome::Continue
    );
    assert_eq!(
        run(
            r#"SecRule &MODSEC_BUILD "@eq 1" "id:241304,phase:1,pass""#,
            Request::new("GET")
        ),
        Outcome::Continue
    );
    assert_eq!(
        run(
            r#"SecRule MODSEC_BUILD "@streq 030017100" "id:241305,phase:1,pass,t:trim,t:lowercase""#,
            Request::new("GET")
        ),
        Outcome::Continue
    );
    let err = Engine
        .load("SecRule MODSEC_BUILD_COUNT \"@eq 1\" \"id:241302,phase:1,pass\"\n")
        .unwrap_err();
    assert_eq!(err.kind(), modsec::LoadErrorKind::Unsupported);
    assert!(Engine
        .load("SecRule MODSEC_BUILD \"@streq x\" \"id:241306,phase:1,pass,msg:'%{MODSEC_BUILD.pear}'\"\n")
        .is_err());
}

#[test]
fn modsec_build_value_is_available_to_runtime_logdata_macro() {
    let rules = Engine.load(
        "SecRuleEngine On\nSecAction \"id:241303,phase:1,pass,log,msg:'build',logdata:'%{MODSEC_BUILD}'\"\n"
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    let outcome = tx.process_request_headers().unwrap();
    assert_eq!(outcome, Outcome::Continue);
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("030017100"));

    let rules = Engine
        .load("SecRuleEngine On\nSecRule modsec_build \"@streq 030017100\" \"id:241307,phase:1,pass,logdata:'%{MATCHED_VAR_NAME}'\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("MODSEC_BUILD"));
}
