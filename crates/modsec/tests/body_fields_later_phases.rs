use modsec::{Argument, Engine, Header, Outcome, Request};

fn form_request(body: &'static [u8]) -> Request<'static> {
    Request::with_uri(b"POST", b"/submit?fruit=query&keep=query")
        .with_headers(&[Header {
            name: b"Content-Type",
            value: b"application/x-www-form-urlencoded",
        }])
        .with_request_body(body)
}

fn assert_denied_in_phase(
    phase: u8,
    trigger: impl FnOnce(&mut modsec::Transaction<'_, '_>) -> Outcome,
) {
    let source = format!(
        "SecRuleEngine On\nSecRule ARGS_POST:fruit \"@streq pear\" \"id:219801,phase:{phase},deny,status:418\"\n"
    );
    let rules = Engine.load(&source).unwrap();
    let mut tx = rules.transaction(form_request(b"fruit=pear&fruit=plum"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        trigger(&mut tx),
        Outcome::Deny {
            status: 418,
            rule_id: 219801
        }
    );
}

#[test]
fn urlencoded_fields_are_available_after_phase_two_without_losing_query_controls() {
    assert_denied_in_phase(3, |tx| tx.process_response_headers().unwrap());

    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecResponseBodyAccess On\n",
            "SecRule ARGS_POST:fruit \"@streq pear\" \"id:219802,phase:4,deny,status:419\"\n",
        ))
        .unwrap();
    let response_headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/submit?fruit=query&keep=query")
            .with_headers(&[Header {
                name: b"Content-Type",
                value: b"application/x-www-form-urlencoded",
            }])
            .with_request_body(b"fruit=pear&fruit=plum")
            .with_response_headers(&response_headers)
            .with_response_body(b"response"),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_response_body().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 219802
        }
    );

    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_POST:fruit \"@streq pear\" \"id:219803,phase:5,deny,status:420\"\n").unwrap();
    let mut tx = rules.transaction(form_request(b"fruit=pear&fruit=plum"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_logging().unwrap(),
        Outcome::Deny {
            status: 420,
            rule_id: 219803
        }
    );
}

#[test]
fn later_phase_retention_preserves_repeats_order_isolation_and_host_precedence() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS_POST:fruit \"@streq plum\" \"id:219804,phase:3,deny,status:421\"\n",
        ))
        .unwrap();
    let mut first = rules.transaction(form_request(b"fruit=pear&fruit=plum"));
    first.process_request_headers().unwrap();
    first.process_request_body().unwrap();
    assert_eq!(
        first.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 421,
            rule_id: 219804
        }
    );

    let mut second = rules.transaction(form_request(b"fruit=pear"));
    second.process_request_headers().unwrap();
    second.process_request_body().unwrap();
    assert_eq!(
        second.process_response_headers().unwrap(),
        Outcome::Continue
    );

    let supplied = [Argument {
        name: b"fruit",
        value: b"host",
    }];
    let mut host = rules.transaction(
        Request::with_uri(b"POST", b"/submit")
            .with_headers(&[Header {
                name: b"Content-Type",
                value: b"application/x-www-form-urlencoded",
            }])
            .with_argument_sources(None, Some(&supplied))
            .with_request_body(b"fruit=plum"),
    );
    host.process_request_headers().unwrap();
    host.process_request_body().unwrap();
    assert_eq!(host.process_response_headers().unwrap(), Outcome::Continue);
}

#[test]
fn json_fields_are_retained_for_later_phases() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecRequestBodyAccess On\n",
        "SecRule REQUEST_HEADERS:Content-Type \"@contains application/json\" \"id:219806,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\n",
        "SecRule ARGS:json.fruit \"@streq pear\" \"id:219805,phase:3,deny,status:422\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"{\"fruit\":\"pear\"}"),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.request_body_processor(), "JSON");
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 422,
            rule_id: 219805
        }
    );
}

#[test]
fn later_json_projection_remains_combined_only_not_form_membership() {
    for (target, operator, expected) in [
        ("ARGS:json.fruit", "@streq pear", true),
        ("ARGS_POST:json.fruit", "@streq pear", false),
        ("ARGS_POST_COUNT", "@streq 0", true),
        ("ARGS_POST_NAMES", "@streq json.fruit", false),
        ("ARGS_NAMES:json.fruit", "@streq json.fruit", true),
    ] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecRequestBodyAccess On\nSecRule REQUEST_HEADERS:Content-Type \"@contains application/json\" \"id:219807,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\nSecRule {target} \"{operator}\" \"id:219808,phase:3,deny,status:423\"\n"
            ))
            .unwrap();
        let headers = [Header {
            name: b"Content-Type",
            value: b"application/json",
        }];
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/submit?keep=query")
                .with_headers(&headers)
                .with_request_body(b"{\"fruit\":\"pear\"}"),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_response_headers().unwrap(),
            if expected {
                Outcome::Deny {
                    status: 423,
                    rule_id: 219808,
                }
            } else {
                Outcome::Continue
            },
            "target {target}"
        );
    }
}
