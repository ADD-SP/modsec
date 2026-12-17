use modsec::{Engine, EngineConfig, Header, Operator, OperatorError, Outcome, Request};

#[derive(Debug)]
struct ExactAggregate;

impl Operator for ExactAggregate {
    fn evaluate(&self, value: &[u8], _parameter: &[u8]) -> Result<bool, OperatorError> {
        Ok(value == b"Content-Type: text/plain\nX-Fruit: pear\n\n\npear")
    }
}

#[test]
fn full_request_aggregates_header_lines_and_body_only_after_body_phase() {
    let mut config = EngineConfig::new();
    config
        .operators_mut()
        .register("exactbytes", ExactAggregate)
        .unwrap();
    let rules = Engine.load_with_config(concat!(
            "SecRuleEngine On\n",
            "SecRule FULL_REQUEST \"@exactbytes ignored\" \"id:927902,phase:2,deny,status:410\"\n",
        ), &config)
        .unwrap();
    let headers = [
        Header {
            name: b"Content-Type",
            value: b"text/plain",
        },
        Header {
            name: b"X-Fruit",
            value: b"pear",
        },
    ];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/fruit")
            .with_headers(&headers)
            .with_request_body(b"pear"),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 410,
            rule_id: 927902
        }
    );

    // Exact byte comparison rejects the same headers in reverse insertion order.
    let reversed = [headers[1], headers[0]];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/fruit")
            .with_headers(&reversed)
            .with_request_body(b"pear"),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);

    let length_rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule FULL_REQUEST_LENGTH \"@eq 45\" \"id:927901,phase:2,deny,status:410\"\n",
        ))
        .unwrap();
    let mut tx = length_rules.transaction(
        Request::with_uri(b"POST", b"/fruit")
            .with_headers(&headers)
            .with_request_body(b"pear"),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 410,
            rule_id: 927901
        }
    );
}

#[test]
fn full_request_variables_are_not_available_before_body_publication() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule FULL_REQUEST_LENGTH \"@eq 1\" \"id:927903,phase:1,deny,status:411\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let mut tx = rules.transaction(Request::with_uri(b"POST", b"/fruit").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn bodyless_phase_two_publishes_headers_and_keeps_transactions_isolated() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule FULL_REQUEST_LENGTH \"@eq 27\" \"id:927904,phase:2,deny,status:412\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    for _ in 0..2 {
        let mut tx =
            rules.transaction(Request::with_uri(b"POST", b"/fruit").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Deny {
                status: 412,
                rule_id: 927904
            }
        );
    }
}

fn publication_rules() -> modsec::RuleSet {
    let mut source = String::from("SecRuleEngine On\nSecRequestBodyAccess On\n");
    for phase in [1, 2, 5] {
        for (index, name) in ["FULL_REQUEST", "FULL_REQUEST_LENGTH"].iter().enumerate() {
            source.push_str(&format!(
                "SecRule {name} \"@unconditionalMatch\" \"id:{},phase:{phase},pass,log,msg:'{name}',logdata:'direct=%{{MATCHED_VAR}};macro=%{{{name}}}',setvar:TX.saved{index}=%{{{name}}}\"\n",
                259100 + phase * 10 + index
            ));
        }
    }
    Engine.load(&source).unwrap()
}

#[test]
fn preattached_ordinary_body_does_not_publish_aggregate_before_phase_two() {
    let rules = publication_rules();
    for body in [b"rose".as_slice(), b"", b"iris"] {
        let length = body.len().to_string();
        let headers = [
            Header {
                name: b"Content-Type",
                value: b"text/plain",
            },
            Header {
                name: b"Content-Length",
                value: length.as_bytes(),
            },
            Header {
                name: b"X-Garden",
                value: b"rose",
            },
        ];
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/garden?flower=rose&color=red")
                .with_protocol(b"1.0")
                .with_headers(&headers)
                .with_request_body(body),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 2);
        for message in tx.messages() {
            assert_eq!(message.logdata.as_deref(), Some("direct=;macro="));
        }
        assert_eq!(tx.tx_get("saved0").unwrap(), Some(b"".as_slice()));
        assert_eq!(tx.tx_get("saved1").unwrap(), Some(b"".as_slice()));
        let early = tx.messages().to_vec();
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        let aggregate = format!(
            "Content-Type: text/plain\nContent-Length: {length}\nX-Garden: rose\n\n\n{}",
            std::str::from_utf8(body).unwrap()
        );
        let expanded = format!("direct={aggregate};macro={aggregate}");
        let size = aggregate.len().to_string();
        assert_eq!(tx.messages()[2].logdata.as_deref(), Some(expanded.as_str()));
        assert_eq!(
            tx.messages()[3].logdata.as_deref(),
            Some(format!("direct={size};macro={size}").as_str())
        );
        assert_eq!(tx.tx_get("saved0").unwrap(), Some(aggregate.as_bytes()));
        assert_eq!(tx.tx_get("saved1").unwrap(), Some(size.as_bytes()));
        assert_eq!(&tx.messages()[..2], early.as_slice());
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages()[4].logdata, tx.messages()[2].logdata);
        assert_eq!(tx.messages()[5].logdata, tx.messages()[3].logdata);
        assert_eq!(&tx.messages()[..2], early.as_slice());
        assert_eq!(tx.request_body(), Some(body));
    }
}

#[test]
fn bodyless_aggregate_is_retained_in_logging_and_late_body_attachment_is_rejected() {
    let rules = publication_rules();
    for headers in [
        vec![Header {
            name: b"Content-Length",
            value: b"0",
        }],
        vec![],
    ] {
        let mut tx = rules.transaction(
            Request::with_uri(b"GET", b"/garden?flower=iris&color=blue")
                .with_protocol(b"1.1")
                .with_headers(&headers),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some("direct=;macro="));
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        let aggregate = if headers.is_empty() {
            "\n\n"
        } else {
            "Content-Length: 0\n\n\n"
        };
        assert_eq!(tx.tx_get("saved0").unwrap(), Some(aggregate.as_bytes()));
        assert!(tx.set_request_body(b"rose").is_err());
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 6);
        assert_eq!(tx.messages()[4].logdata, tx.messages()[2].logdata);
        assert_eq!(tx.messages()[5].logdata, tx.messages()[3].logdata);
        assert_eq!(tx.tx_get("saved0").unwrap(), Some(aggregate.as_bytes()));
        assert_eq!(tx.request_body(), None);
    }
}
