use modsec::{Argument, Engine, Header, Request, TransactionReadError};

#[test]
fn request_scalar_readback_uses_rule_projections_before_and_after_phase_one() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let method = b"GET".to_vec();
    let uri = b"/fruit%20stand?item=pear%20tart".to_vec();
    let protocol = b"HTTP/1.1".to_vec();
    let request = Request::with_uri(&method, &uri).with_protocol(&protocol);
    let mut tx = rules.transaction(request);
    for (selector, expected) in [
        (&b"REQUEST_METHOD"[..], &b"GET"[..]),
        (&b"REQUEST_PROTOCOL"[..], &b"HTTP/1.1"[..]),
        (&b"REQUEST_URI"[..], &b"/fruit stand?item=pear tart"[..]),
        (
            &b"REQUEST_URI_RAW"[..],
            &b"/fruit%20stand?item=pear%20tart"[..],
        ),
        (&b"QUERY_STRING"[..], &b"item=pear%20tart"[..]),
    ] {
        let values = tx.readback(selector).unwrap().unwrap();
        assert_eq!(values.len(), 1);
        assert_eq!(values[0].key, None);
        assert_eq!(values[0].bytes.as_ref(), expected);
    }
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.readback(b"REQUEST_METHOD").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"GET"
    );
    assert_eq!(
        tx.readback(b"QUERY_STRING").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"item=pear%20tart"
    );
}

#[test]
fn request_scalar_readback_matches_rule_visible_values_and_stays_transaction_local() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule REQUEST_URI_RAW \"@streq /fruit%20stand?item=pear%20tart\" \"id:98191,phase:1,pass,log,msg:'fruit-uri'\"\n",
        )
        .unwrap();
    let uri = b"/fruit%20stand?item=pear%20tart".to_vec();
    let mut matching = rules.transaction(Request::with_uri(b"GET", &uri));
    let raw_uri = matching.readback(b"REQUEST_URI_RAW").unwrap().unwrap();
    assert_eq!(raw_uri[0].bytes.as_ref(), uri.as_slice());
    assert!(matches!(raw_uri[0].bytes, std::borrow::Cow::Borrowed(_)));
    matching.process_request_headers().unwrap();
    assert_eq!(matching.messages().len(), 1);
    assert_eq!(matching.messages()[0].message.as_deref(), Some("fruit-uri"));

    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/fruit/other"));
    assert_eq!(
        fresh.readback(b"REQUEST_URI_RAW").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"/fruit/other"
    );
    fresh.process_request_headers().unwrap();
    assert!(fresh.messages().is_empty());
    assert_eq!(matching.messages().len(), 1);
}

#[test]
fn request_scalar_readback_preserves_absent_and_empty_field_semantics() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let absent = rules.transaction(Request::new("GET"));
    assert_eq!(absent.readback(b"REQUEST_PROTOCOL").unwrap(), None);
    assert_eq!(
        absent.readback(b"QUERY_STRING").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b""
    );
    let empty_uri = rules.transaction(Request::with_uri(b"GET", b"?"));
    assert_eq!(
        empty_uri.readback(b"QUERY_STRING").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b""
    );
    let empty_protocol = rules.transaction(Request::new("GET").with_protocol(b""));
    // The engine's REQUEST_PROTOCOL projection formats the supplied version
    // with its ordinary HTTP/ prefix, including an explicitly empty version.
    assert_eq!(
        empty_protocol
            .readback(b"REQUEST_PROTOCOL")
            .unwrap()
            .unwrap()[0]
            .bytes
            .as_ref(),
        b"HTTP/"
    );
    assert!(matches!(
        absent.readback(b"REQUEST_METHOD:wrong"),
        Err(TransactionReadError::UnsupportedSelector(_))
    ));
    assert!(matches!(
        absent.readback(b"REQUEST_HEADER:fruit"),
        Err(TransactionReadError::UnsupportedSelector(_))
    ));
    assert!(matches!(
        absent.readback(b"REQUEST_URI:fruit"),
        Err(TransactionReadError::UnsupportedSelector(_))
    ));
}

#[test]
fn args_names_count_is_numeric_in_phases_two_and_five_and_preserves_operator_limits() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule &ARGS_NAMES \"@eq 1\" \"id:98101,phase:2,pass,nolog,setvar:tx.phase2=matched\"\nSecRule &ARGS_NAMES \"@eq 1\" \"id:98102,phase:5,pass,nolog,setvar:tx.phase5=matched\"\n",
        )
        .unwrap();
    let mut matching = rules.transaction(Request::with_uri(b"GET", b"/fruit?fruit=apple"));
    matching.process_request_headers().unwrap();
    matching.process_request_body().unwrap();
    assert_eq!(
        matching.tx_get("phase2").unwrap(),
        Some(b"matched".as_slice())
    );
    matching.process_response_headers().unwrap();
    matching.process_response_body().unwrap();
    matching.process_logging().unwrap();
    assert_eq!(
        matching.tx_get("phase5").unwrap(),
        Some(b"matched".as_slice())
    );

    let mut empty = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    empty.process_request_headers().unwrap();
    empty.process_request_body().unwrap();
    assert_eq!(empty.tx_get("phase2").unwrap(), None);
    empty.process_response_headers().unwrap();
    empty.process_response_body().unwrap();
    empty.process_logging().unwrap();
    assert_eq!(empty.tx_get("phase5").unwrap(), None);

    let exact_name_count = Engine
        .load("SecRuleEngine On\nSecRule &ARGS_NAMES \"@streq 1\" \"id:98103,phase:1,deny\"\n")
        .unwrap();
    let single = [Argument {
        name: b"fruit",
        value: b"pear",
    }];
    assert_eq!(
        exact_name_count
            .transaction(Request::new("GET").with_arguments(&single))
            .process_request_headers()
            .unwrap(),
        modsec::Outcome::Deny {
            status: 403,
            rule_id: 98103
        }
    );
    let repeated = [
        Argument {
            name: b"fruit",
            value: b"pear",
        },
        Argument {
            name: b"fruit",
            value: b"plum",
        },
    ];
    assert_eq!(
        exact_name_count
            .transaction(Request::new("GET").with_arguments(&repeated))
            .process_request_headers()
            .unwrap(),
        modsec::Outcome::Continue
    );
}

#[test]
fn logging_projection_counts_repeated_query_names_without_changing_args_count() {
    let rules = Engine.load("SecRuleEngine On\nSecRule &ARGS_NAMES \"@eq 2\" \"id:98103,phase:2,pass,nolog,setvar:tx.names2=matched\"\nSecRule &ARGS_NAMES \"@eq 2\" \"id:98104,phase:5,pass,nolog,setvar:tx.names5=matched\"\nSecRule &ARGS \"@eq 2\" \"id:98105,phase:5,pass,nolog,setvar:tx.args5=matched\"\n").unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit?fruit=apple&fruit=pear"));
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    assert_eq!(tx.tx_get("names2").unwrap(), Some(b"matched".as_slice()));
    tx.process_response_headers().unwrap();
    tx.process_response_body().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(tx.tx_get("names5").unwrap(), Some(b"matched".as_slice()));
    assert_eq!(tx.tx_get("args5").unwrap(), Some(b"matched".as_slice()));

    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    fresh.process_request_headers().unwrap();
    fresh.process_request_body().unwrap();
    assert_eq!(fresh.tx_get("names2").unwrap(), None);
    fresh.process_response_headers().unwrap();
    fresh.process_response_body().unwrap();
    fresh.process_logging().unwrap();
    assert_eq!(fresh.tx_get("names5").unwrap(), None);
    assert_eq!(fresh.tx_get("args5").unwrap(), None);
}

#[test]
fn shared_logging_query_rules_cover_single_repeated_and_absent_query_inputs() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/ARGS-NAMES-LOG-001.rules"
        ))
        .unwrap();

    fn assert_counts(tx: &modsec::Transaction<'_, '_>, phase: u32, values: (u64, u64, u64)) {
        let (names, args, size) = values;
        let base: u64 = match phase {
            1 => 98200,
            2 => 98212,
            5 => 98224,
            _ => unreachable!(),
        };
        let matched: Vec<_> = tx
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect();
        for (offset, expected) in [(0, names), (4, args)] {
            for count in 0..=3 {
                assert_eq!(
                    matched.contains(&(base + offset + count)),
                    count == expected,
                    "phase {phase}: expected count {expected}, observed {matched:?}"
                );
            }
        }
        for (offset, expected) in [(8, 0), (9, 10), (10, 18), (11, 19)] {
            assert_eq!(
                matched.contains(&(base + offset)),
                expected == size,
                "phase {phase}: expected combined size {size}, observed {matched:?}"
            );
        }
    }

    let cases = [
        ("fruit-0", b"/fruit?fruit=apple".as_slice(), (1, 1, 10)),
        ("fruit-1", b"/fruit".as_slice(), (0, 0, 0)),
        (
            "fruit-2",
            b"/fruit?fruit=apple&fruit=pear".as_slice(),
            (2, 2, 19),
        ),
        (
            "fruit-3",
            b"/fruit?fruit=apple&color=red".as_slice(),
            (2, 2, 18),
        ),
        ("fruit-4", b"/fruit".as_slice(), (0, 0, 0)),
    ];
    for (id, uri, expected) in cases {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
        tx.process_request_headers().unwrap();
        assert_counts(&tx, 1, expected);
        tx.process_request_body().unwrap();
        assert_counts(&tx, 2, expected);
        tx.process_response_headers().unwrap();
        tx.process_response_body().unwrap();
        tx.process_logging().unwrap();
        assert_counts(&tx, 5, expected);
        println!(
            "{id} GET {} phases=1,2,5 counts={expected:?}",
            String::from_utf8_lossy(uri)
        );
    }
}

#[test]
fn logging_projection_preserves_explicit_host_argument_source_precedence() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule &ARGS_NAMES \"@eq 1\" \"id:98110,phase:2,pass,nolog,setvar:tx.p2=matched\"\nSecRule &ARGS_NAMES \"@eq 1\" \"id:98111,phase:5,pass,nolog,setvar:tx.p5=matched\"\n")
        .unwrap();
    // Explicit query arguments supersede the URI query; the URI-only second
    // name must not be merged into the host-provided source.
    let host_query = [Argument {
        name: b"host",
        value: b"yes",
    }];
    let mut explicit = rules.transaction(
        Request::with_uri(b"GET", b"/fruit?uri=ignored")
            .with_argument_sources(Some(&host_query), None),
    );
    explicit.process_request_headers().unwrap();
    explicit.process_request_body().unwrap();
    assert_eq!(explicit.tx_get("p2").unwrap(), Some(b"matched".as_slice()));
    explicit.process_response_headers().unwrap();
    explicit.process_response_body().unwrap();
    explicit.process_logging().unwrap();
    assert_eq!(explicit.tx_get("p5").unwrap(), Some(b"matched".as_slice()));
    assert_eq!(explicit.readback(b"ARGS_GET:uri").unwrap(), Some(vec![]));
    assert_eq!(
        explicit.readback(b"ARGS_GET:host").unwrap().unwrap().len(),
        1
    );

    // The legacy flat source is likewise authoritative, rather than being
    // combined with URI-parsed arguments during a later logging pass.
    let legacy = [Argument {
        name: b"legacy",
        value: b"yes",
    }];
    let mut tx =
        rules.transaction(Request::with_uri(b"GET", b"/fruit?uri=ignored").with_arguments(&legacy));
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    tx.process_response_headers().unwrap();
    tx.process_response_body().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(tx.tx_get("p5").unwrap(), Some(b"matched".as_slice()));
    assert_eq!(tx.readback(b"ARGS:uri").unwrap(), Some(vec![]));
    assert_eq!(tx.readback(b"ARGS:legacy").unwrap().unwrap().len(), 1);
}

#[test]
fn public_readback_preserves_repeated_query_bytes_and_tx_compatibility() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let args = [
        Argument {
            name: b"q",
            value: b"apple",
        },
        Argument {
            name: b"q",
            value: b"banana",
        },
        Argument {
            name: b"Empty",
            value: b"",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    let before = tx.readback(b"ARGS:q").unwrap().unwrap();
    assert_eq!(
        before.iter().map(|v| v.bytes.as_ref()).collect::<Vec<_>>(),
        [b"apple".as_slice(), b"banana"]
    );
    assert_eq!(
        before.iter().map(|v| v.key.unwrap()).collect::<Vec<_>>(),
        [b"q".as_slice(), b"q"]
    );
    assert_eq!(
        tx.readback(b"ARGS:empty").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b""
    );
    assert_eq!(tx.readback(b"ARGS:missing").unwrap(), Some(vec![]));
    assert_eq!(
        tx.readback(b"REQUEST_BODY:key").unwrap_err(),
        TransactionReadError::UnsupportedSelector(b"REQUEST_BODY:key".to_vec())
    );
    tx.tx_set("fruit", b"mango").unwrap();
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"mango".as_slice()));
    assert_eq!(
        tx.readback(b"TX:fruit").unwrap().unwrap()[0].bytes.as_ref(),
        b"mango"
    );
    tx.process_request_headers().unwrap();
    assert_eq!(tx.readback(b"ARGS:q").unwrap().unwrap().len(), 2);
    let fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.readback(b"TX:fruit").unwrap(), None);
}

#[test]
fn macro_resolved_tx_label_is_written_and_read_back() {
    let rules = Engine
        .load("SecRule ARGS_NAMES \"@rx .\" \"id:98192,phase:1,pass,nolog,setvar:tx.%{MATCHED_VAR}=saved\"\nSecRule TX:%{MATCHED_VAR} \"@streq saved\" \"id:98193,phase:1,pass,nolog,setvar:tx.readback=ok\"\n")
        .unwrap();
    let name = b"fruit";
    let args = [Argument { name, value: b"x" }];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"saved".as_slice()));
}

#[test]
fn macro_resolved_tx_label_with_control_byte_is_visible_to_later_rule() {
    let rules = Engine
        .load("SecRule ARGS_NAMES \"@rx .\" \"id:98194,phase:1,pass,nolog,setvar:tx.%{MATCHED_VAR}=saved\"\nSecRule TX \"@contains saved\" \"id:98195,phase:1,pass,nolog,setvar:tx.observed=yes\"\n")
        .unwrap();
    let name = b"label\x01";
    let args = [Argument { name, value: b"x" }];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("observed").unwrap(), Some(b"yes".as_slice()));
    let tx_values = tx.readback(b"TX").unwrap().unwrap();
    assert!(
        tx_values.iter().any(|value| {
            value.key == Some(name.as_slice()) && value.bytes.as_ref() == b"saved"
        })
    );
}

#[test]
fn public_response_header_readback_is_typed_and_tracks_availability() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let headers = [
        Header {
            name: b"X-Fruit",
            value: b"pear",
        },
        Header {
            name: b"X-Fruit",
            value: b"plum",
        },
        Header {
            name: b"X-Empty",
            value: b"",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.readback(b"RESPONSE_HEADERS").unwrap(), None);
    assert_eq!(tx.readback(b"RESPONSE_HEADERS_NAMES").unwrap(), None);
    assert!(matches!(
        tx.readback(b"RESPONSE_COOKIES"),
        Err(TransactionReadError::UnsupportedSelector(_))
    ));
    tx.attach_response_headers(&headers).unwrap();
    let values = tx.readback(b"RESPONSE_HEADERS:x-fruit").unwrap().unwrap();
    assert_eq!(
        values.iter().map(|v| v.bytes.as_ref()).collect::<Vec<_>>(),
        [b"pear".as_slice(), b"plum"]
    );
    assert_eq!(
        values.iter().map(|v| v.key.unwrap()).collect::<Vec<_>>(),
        [b"X-Fruit".as_slice(), b"X-Fruit"]
    );
    assert_eq!(
        tx.readback(b"RESPONSE_HEADERS:X-Empty").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b""
    );
    assert_eq!(
        tx.readback(b"RESPONSE_HEADERS:X-Missing").unwrap().unwrap(),
        []
    );
    let names = tx.readback(b"RESPONSE_HEADERS_NAMES").unwrap().unwrap();
    assert_eq!(
        names.iter().map(|v| v.bytes.as_ref()).collect::<Vec<_>>(),
        [b"X-Fruit".as_slice(), b"X-Fruit", b"X-Empty"]
    );
    tx.process_response_headers().unwrap();
    let fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.readback(b"RESPONSE_HEADERS").unwrap(), None);
}

#[test]
fn public_readback_observes_processed_form_and_header_labels_without_processing() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let headers = [
        Header {
            name: b"Content-Type",
            value: b"application/x-www-form-urlencoded",
        },
        Header {
            name: b"X-Label",
            value: b"alpha",
        },
        Header {
            name: b"X-Label",
            value: b"beta",
        },
    ];
    let body = b"fruit=apple&fruit=banana&blank=";
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    assert_eq!(tx.readback(b"ARGS_POST:fruit").unwrap(), Some(vec![]));
    tx.process_request_body().unwrap();
    let fruit = tx.readback(b"ARGS_POST:fruit").unwrap().unwrap();
    assert_eq!(
        fruit.iter().map(|v| v.bytes.as_ref()).collect::<Vec<_>>(),
        [b"apple".as_slice(), b"banana"]
    );
    assert_eq!(
        tx.readback(b"ARGS_POST:blank").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b""
    );
    assert_eq!(
        tx.readback(b"REQUEST_HEADERS:x-label")
            .unwrap()
            .unwrap()
            .iter()
            .map(|v| v.bytes.as_ref())
            .collect::<Vec<_>>(),
        [b"alpha".as_slice(), b"beta"]
    );
    assert_eq!(tx.readback(b"ARGS_POST:missing").unwrap(), Some(vec![]));
}

#[test]
fn form_value_matches_increment_tx_once_per_matching_argument() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule ARGS_POST \"@streq apple\" \"id:98001,phase:2,pass,log,msg:'post-fruit',setvar:TX.post_count=+1\"\nSecRule ARGS \"@streq apple\" \"id:98002,phase:2,pass,log,msg:'all-fruit',setvar:TX.all_count=+1\"\n",
        )
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let body = b"first=apple&second=apple";
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/fruit?")
            .with_headers(&headers)
            .with_request_body(body),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(tx.readback(b"ARGS_GET").unwrap(), Some(vec![]));
    assert_eq!(tx.readback(b"ARGS_POST:missing").unwrap(), Some(vec![]));
    assert_eq!(tx.readback(b"ARGS_POST:first").unwrap(), Some(vec![]));
    tx.process_request_body().unwrap();
    let post = tx.readback(b"ARGS_POST").unwrap().unwrap();
    assert_eq!(post.len(), 2);
    assert_eq!(
        post.iter()
            .map(|item| item.bytes.as_ref())
            .collect::<Vec<_>>(),
        [b"apple".as_slice(), b"apple"]
    );
    let all = tx.readback(b"ARGS").unwrap().unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(tx.tx_get("TX.post_count").unwrap(), Some(b"2".as_slice()));
    assert_eq!(tx.tx_get("TX.all_count").unwrap(), Some(b"2".as_slice()));
    assert_eq!(
        tx.messages()
            .iter()
            .filter(|m| m.message.as_deref() == Some("post-fruit"))
            .count(),
        1
    );
    assert_eq!(
        tx.messages()
            .iter()
            .filter(|m| m.message.as_deref() == Some("all-fruit"))
            .count(),
        1
    );

    let one_body = b"first=apple&second=pear";
    let mut one = rules.transaction(
        Request::with_uri(b"POST", b"/fruit?")
            .with_headers(&headers)
            .with_request_body(one_body),
    );
    one.process_request_headers().unwrap();
    one.process_request_body().unwrap();
    assert_eq!(one.readback(b"ARGS_POST").unwrap().unwrap().len(), 2);
    assert_eq!(one.readback(b"ARGS").unwrap().unwrap().len(), 2);
    assert_eq!(one.tx_get("TX.post_count").unwrap(), Some(b"1".as_slice()));
    assert_eq!(one.tx_get("TX.all_count").unwrap(), Some(b"1".as_slice()));
    assert_eq!(
        one.messages()
            .iter()
            .filter(|m| m.message.as_deref() == Some("post-fruit"))
            .count(),
        1
    );
    assert_eq!(
        one.messages()
            .iter()
            .filter(|m| m.message.as_deref() == Some("all-fruit"))
            .count(),
        1
    );

    let mut none = rules.transaction(
        Request::with_uri(b"POST", b"/fruit?")
            .with_headers(&headers)
            .with_request_body(b"first=pear&second=plum"),
    );
    none.process_request_headers().unwrap();
    none.process_request_body().unwrap();
    assert_eq!(none.readback(b"ARGS_POST").unwrap().unwrap().len(), 2);
    assert_eq!(none.readback(b"ARGS").unwrap().unwrap().len(), 2);
    assert_eq!(none.tx_get("TX.post_count").unwrap(), None);
    assert_eq!(none.tx_get("TX.all_count").unwrap(), None);
    assert!(none.messages().is_empty());
}

#[test]
fn readback_exposes_phase_one_parsed_query_source_without_parsing_implicitly() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/x?q=apple&q=&q=pear&empty"));
    assert_eq!(tx.readback(b"ARGS_GET:q").unwrap(), None);
    tx.process_request_headers().unwrap();
    let values = tx.readback(b"ARGS_GET:q").unwrap().unwrap();
    assert_eq!(
        values
            .iter()
            .map(|value| value.bytes.as_ref())
            .collect::<Vec<_>>(),
        [b"pear".as_slice(), b"", b"apple"]
    );
    assert_eq!(
        tx.readback(b"ARGS:empty").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b""
    );
    assert_eq!(tx.readback(b"ARGS_GET:missing").unwrap(), Some(vec![]));

    let absent = rules.transaction(Request::with_uri(b"GET", b"/x"));
    assert_eq!(absent.readback(b"ARGS_GET").unwrap(), None);
    let mut present_empty = rules.transaction(Request::with_uri(b"GET", b"/x?"));
    present_empty.process_request_headers().unwrap();
    assert_eq!(present_empty.readback(b"ARGS_GET").unwrap(), Some(vec![]));
}

#[test]
fn argument_name_readback_projects_effective_sources_without_parsing_or_losing_duplicates() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let mut query = rules.transaction(Request::with_uri(
        b"GET",
        b"/x?fruit=pear&berry=lime&fruit=plum&empty=",
    ));
    assert_eq!(query.readback(b"ARGS_GET_NAMES").unwrap(), None);
    query.process_request_headers().unwrap();
    let names = query.readback(b"ARGS_GET_NAMES").unwrap().unwrap();
    assert_eq!(
        names.iter().map(|v| v.bytes.as_ref()).collect::<Vec<_>>(),
        [b"fruit".as_slice(), b"fruit", b"berry", b"empty"]
    );
    let named = query.readback(b"ARGS_GET_NAMES:fruit").unwrap().unwrap();
    assert_eq!(named.len(), 2);
    assert!(named.iter().all(|v| v.bytes.as_ref() == b"fruit"));
    assert_eq!(query.readback(b"ARGS_NAMES:missing").unwrap(), Some(vec![]));
    assert!(
        query.readback(b"ARGS_GET_NAMES:fruit").unwrap().unwrap()[0]
            .key
            .is_none()
    );

    let supplied = [
        Argument {
            name: b"HostCase",
            value: b"a",
        },
        Argument {
            name: b"HostCase",
            value: b"b",
        },
    ];
    let mut explicit =
        rules.transaction(Request::new("GET").with_argument_sources(Some(&supplied), None));
    explicit.process_request_headers().unwrap();
    assert_eq!(
        explicit.readback(b"ARGS_GET_NAMES").unwrap().unwrap().len(),
        2
    );
    assert!(
        explicit
            .readback(b"ARGS_GET_NAMES:hostcase")
            .unwrap()
            .unwrap()
            .iter()
            .all(|v| v.bytes.as_ref() == b"HostCase")
    );

    let no_query = rules.transaction(Request::with_uri(b"GET", b"/x"));
    assert_eq!(no_query.readback(b"ARGS_GET_NAMES").unwrap(), None);
    assert_eq!(no_query.readback(b"ARGS_NAMES").unwrap(), None);
    assert_eq!(
        query
            .readback(b"ARGS_GET_NAMES:fruit")
            .unwrap()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn argument_name_readback_tracks_retained_rule_state_and_explicit_form_source() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule ARGS_POST_NAMES:fruit \"@streq fruit\" \"id:217500,phase:2,pass,setvar:tx.fruit_seen=pear\"\n")
        .unwrap();
    let forms = [Argument {
        name: b"fruit",
        value: b"plum",
    }];
    let mut tx = rules.transaction(Request::new("POST").with_argument_sources(None, Some(&forms)));
    assert_eq!(
        tx.readback(b"ARGS_POST_NAMES:fruit").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"fruit"
    );
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    assert_eq!(tx.tx_get("fruit_seen").unwrap(), Some(&b"pear"[..]));
    assert_eq!(
        tx.readback(b"ARGS_POST_NAMES:fruit").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"fruit"
    );
    let fresh = rules.transaction(Request::new("POST"));
    assert_eq!(fresh.tx_get("fruit_seen").unwrap(), None);
    assert_eq!(fresh.readback(b"ARGS_POST_NAMES").unwrap(), Some(vec![]));
    assert!(matches!(
        fresh.readback(b"NOT_A_SELECTOR"),
        Err(modsec::TransactionReadError::UnsupportedSelector(_))
    ));
}

#[test]
fn bare_query_readback_groups_repeated_keys_at_first_occurrence() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let uri = b"/x?fruit=pear&berry=lime&fruit=plum&apple=kiwi&berry=lemon";
    let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
    tx.process_request_headers().unwrap();
    let members = tx.readback(b"ARGS_GET").unwrap().unwrap();
    let actual: Vec<_> = members
        .iter()
        .map(|member| (member.key.unwrap(), member.bytes.as_ref()))
        .collect();
    assert_eq!(
        actual,
        [
            (b"fruit".as_slice(), b"pear".as_slice()),
            (b"fruit", b"plum"),
            (b"berry", b"lime"),
            (b"berry", b"lemon"),
            (b"apple", b"kiwi"),
        ]
    );
    let selected = tx.readback(b"ARGS_GET:fruit").unwrap().unwrap();
    assert_eq!(
        selected
            .iter()
            .map(|member| member.bytes.as_ref())
            .collect::<Vec<_>>(),
        [b"plum".as_slice(), b"pear"]
    );
    let mut swapped = rules.transaction(Request::with_uri(
        b"GET",
        b"/x?berry=lime&fruit=pear&apple=kiwi&fruit=plum",
    ));
    swapped.process_request_headers().unwrap();
    let swapped = swapped.readback(b"ARGS_GET").unwrap().unwrap();
    assert_eq!(
        swapped
            .iter()
            .map(|member| member.key.unwrap())
            .collect::<Vec<_>>(),
        [b"berry".as_slice(), b"fruit", b"fruit", b"apple"]
    );
}

#[test]
fn keyed_query_readback_reverses_only_selected_members() {
    let rules = Engine.load("").unwrap();
    let mut tx = rules.transaction(Request::with_uri(
        b"GET",
        b"/x?fruit=pear&berry=lime&fruit=plum",
    ));
    tx.process_request_headers().unwrap();
    let values = |name: &[u8], tx: &mut modsec::Transaction<'_, '_>| {
        tx.readback(name)
            .unwrap()
            .unwrap()
            .into_iter()
            .map(|value| value.bytes.into_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        values(b"ARGS_GET:fruit", &mut tx),
        [b"plum".to_vec(), b"pear".to_vec()]
    );
    assert_eq!(
        values(b"ARGS_GET", &mut tx),
        [b"pear".to_vec(), b"plum".to_vec(), b"lime".to_vec()]
    );

    let mut swapped = rules.transaction(Request::with_uri(
        b"GET",
        b"/x?fruit=plum&berry=lime&fruit=pear",
    ));
    swapped.process_request_headers().unwrap();
    assert_eq!(
        values(b"ARGS_GET:fruit", &mut swapped),
        [b"pear".to_vec(), b"plum".to_vec()]
    );
    assert_eq!(values(b"ARGS_GET:berry", &mut swapped), [b"lime".to_vec()]);
    assert!(values(b"ARGS_GET:missing", &mut swapped).is_empty());
    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/x?fruit=apple"));
    fresh.process_request_headers().unwrap();
    assert_eq!(values(b"ARGS_GET:fruit", &mut fresh), [b"apple".to_vec()]);
}

#[test]
fn readback_keeps_explicit_query_source_precedence_after_phase_one() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let supplied = [Argument {
        name: b"q",
        value: b"host",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/x?q=uri").with_argument_sources(Some(&supplied), None),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.readback(b"ARGS_GET:q").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"host"
    );
}

#[test]
fn aggregate_readback_composes_explicit_query_and_empty_form_once() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let query = [
        Argument {
            name: b"fruit",
            value: b"pear",
        },
        Argument {
            name: b"berry",
            value: b"lime",
        },
    ];
    let form: [Argument; 0] = [];
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/x?ignored=uri")
            .with_headers(&headers)
            .with_argument_sources(Some(&query), Some(&form)),
    );
    let read = |tx: &mut modsec::Transaction<'_, '_>| {
        tx.readback(b"ARGS")
            .unwrap()
            .unwrap()
            .iter()
            .map(|v| (v.key.unwrap().to_vec(), v.bytes.to_vec()))
            .collect::<Vec<_>>()
    };
    let expected = [
        (b"fruit".to_vec(), b"pear".to_vec()),
        (b"berry".to_vec(), b"lime".to_vec()),
    ];
    assert_eq!(read(&mut tx), expected);
    assert_eq!(read(&mut tx), expected);
    assert_eq!(
        tx.readback(b"ARGS_NAMES")
            .unwrap()
            .unwrap()
            .iter()
            .map(|v| v.bytes.to_vec())
            .collect::<Vec<_>>(),
        [b"fruit".to_vec(), b"berry".to_vec()]
    );
}

#[test]
fn whole_tx_readback_projects_all_assigned_labels_as_normalized_keyed_bytes() {
    let rules = Engine.load("SecRuleEngine On\nSecAction \"id:181801,phase:1,pass,nolog,setvar:TX.Fruit=apple\"\nSecAction \"id:181802,phase:2,pass,nolog,setvar:TX.fruit=pear\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.readback(b"TX").unwrap(), Some(vec![]));
    tx.tx_set("blank", b"").unwrap();
    tx.tx_set("Mixed", &[0xff, 0, b'x']).unwrap();
    tx.tx_set("mixed", b"new").unwrap();
    tx.process_request_headers().unwrap();
    let all = tx.readback(b"tX").unwrap().unwrap();
    assert_eq!(
        all.iter().map(|v| v.key.unwrap()).collect::<Vec<_>>(),
        [b"blank".as_slice(), b"fruit", b"mixed"]
    );
    assert_eq!(
        all.iter().map(|v| v.bytes.as_ref()).collect::<Vec<_>>(),
        [b"".as_slice(), b"apple", b"new"]
    );
    assert_eq!(tx.tx_get("MIXED").unwrap(), Some(b"new".as_slice()));
    tx.process_request_body().unwrap();
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"pear".as_slice()));
    let after_later_phase = tx.readback(b"TX").unwrap().unwrap();
    assert_eq!(
        after_later_phase
            .iter()
            .find(|value| value.key == Some(b"fruit".as_slice()))
            .unwrap()
            .bytes
            .as_ref(),
        b"pear"
    );
    assert_eq!(
        tx.readback(b"TX:FRUIT").unwrap().unwrap()[0].bytes.as_ref(),
        b"pear"
    );
    let fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.readback(b"TX").unwrap(), Some(vec![]));
}

#[test]
fn named_form_candidate_capture_drives_ordered_tx_effects_once_per_match() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule ARGS_POST:fruit \"@rx ^(.*)$\" \"id:224501,phase:2,pass,log,capture,setvar:TX.last=%{TX.1},setvar:TX.count=+1\"\n",
        )
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"fruit=GUAVA&fruit=APRICOT"),
    );
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    assert_eq!(tx.tx_get("TX.count").unwrap(), Some(b"2".as_slice()));
    assert_eq!(tx.tx_get("TX.last").unwrap(), Some(b"GUAVA".as_slice()));
    assert_eq!(tx.messages().len(), 1);

    let mut absent = rules.transaction(Request::new("POST"));
    absent.process_request_headers().unwrap();
    absent.process_request_body().unwrap();
    assert_eq!(absent.tx_get("TX.count").unwrap(), None);
    assert!(absent.messages().is_empty());
}

#[test]
fn named_form_capture_replays_each_success_across_empty_member_before_count() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRequestBodyAccess On\nSecAction \"id:224510,phase:2,pass,nolog,setvar:TX.labels=seed\"\nSecRule ARGS_POST:crate_red \"@rx ^(APRICOT|GUAVA)$\" \"id:224511,phase:2,pass,log,capture,msg:'exact-capture',setvar:TX.labels=%{TX.labels}-%{TX.1}\"\nSecRule &ARGS_POST:/^crate_/ \"@eq 3\" \"id:224512,phase:2,pass,log,msg:'count-after-capture',setvar:TX.count=%{MATCHED_VAR},setvar:TX.name=%{MATCHED_VAR_NAME}\"\nSecRule TX:labels \"@rx .+\" \"id:224513,phase:5,pass,log,msg:'later-witness',setvar:TX.later=%{TX.labels}|%{TX.0}|%{TX.1}|%{TX.count}|%{TX.name}\"\n",
        )
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"crate_red=APRICOT&crate_red=&crate_red=GUAVA"),
    );
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    assert_eq!(
        tx.tx_get("TX.labels").unwrap(),
        Some(b"seed-GUAVA-APRICOT".as_slice())
    );
    assert_eq!(tx.tx_get("TX.count").unwrap(), Some(b"3".as_slice()));
    assert_eq!(
        tx.tx_get("TX.name").unwrap(),
        Some(b"ARGS_POST:regex(^crate_)".as_slice())
    );
    tx.process_logging().unwrap();
    assert_eq!(
        tx.tx_get("TX.later").unwrap(),
        Some(b"seed-GUAVA-APRICOT|APRICOT|APRICOT|3|ARGS_POST:regex(^crate_)".as_slice())
    );
    assert_eq!(tx.messages().len(), 3);

    let mut absent = rules.transaction(Request::new("POST"));
    absent.process_request_headers().unwrap();
    absent.process_request_body().unwrap();
    assert_eq!(
        absent.tx_get("TX.labels").unwrap(),
        Some(b"seed".as_slice())
    );
    assert_eq!(absent.tx_get("TX.count").unwrap(), None);
    assert!(absent.messages().is_empty());
}
