use modsec::{Engine, Outcome, Request};

fn outcome(starter: &str, members: &str, defaults: &str) -> Outcome {
    let source = format!(
        "SecRuleEngine On\n{defaults}SecRule REQUEST_METHOD \"@streq GET\" \"id:9701,phase:1,{starter},chain\"\n{members}"
    );
    let rules = Engine.load(&source).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap()
}

#[test]
fn fully_matched_status_only_member_contributes_437() {
    assert_eq!(
        outcome(
            "deny",
            "SecRule REQUEST_METHOD \"@streq GET\" \"status:437\"\n",
            ""
        ),
        Outcome::Deny {
            status: 437,
            rule_id: 9701
        }
    );
}

#[test]
fn unmatched_status_only_member_has_no_effect() {
    assert_eq!(
        outcome(
            "deny",
            "SecRule REQUEST_METHOD \"@streq POST\" \"status:437\"\n",
            ""
        ),
        Outcome::Continue
    );
}

#[test]
fn status_ordering_defaults_and_boundaries() {
    let cases = [
        (
            "matched",
            include_str!("../../../../verification/chain-member-status/matched.conf"),
            437,
        ),
        (
            "member-miss",
            include_str!("../../../../verification/chain-member-status/member-miss.conf"),
            200,
        ),
        (
            "starter-miss",
            include_str!("../../../../verification/chain-member-status/starter-miss.conf"),
            200,
        ),
        (
            "starter-wins",
            include_str!("../../../../verification/chain-member-status/starter-wins.conf"),
            451,
        ),
        (
            "nearest-ancestor-wins",
            include_str!("../../../../verification/chain-member-status/nearest-ancestor-wins.conf"),
            438,
        ),
        (
            "empty-interior",
            include_str!("../../../../verification/chain-member-status/empty-interior.conf"),
            437,
        ),
        (
            "failed-suffix",
            include_str!("../../../../verification/chain-member-status/failed-suffix.conf"),
            200,
        ),
        (
            "pass-does-not-deny",
            include_str!("../../../../verification/chain-member-status/pass-does-not-deny.conf"),
            200,
        ),
        (
            "no-member-status",
            include_str!("../../../../verification/chain-member-status/no-member-status.conf"),
            403,
        ),
        (
            "status-200",
            include_str!("../../../../verification/chain-member-status/status-200.conf"),
            403,
        ),
        (
            "status-100",
            include_str!("../../../../verification/chain-member-status/status-100.conf"),
            100,
        ),
        (
            "status-599",
            include_str!("../../../../verification/chain-member-status/status-599.conf"),
            599,
        ),
        (
            "default-without-status",
            include_str!(
                "../../../../verification/chain-member-status/default-without-status.conf"
            ),
            437,
        ),
        (
            "default-status-wins",
            include_str!("../../../../verification/chain-member-status/default-status-wins.conf"),
            409,
        ),
        (
            "explicit-starter-beats-default",
            include_str!(
                "../../../../verification/chain-member-status/explicit-starter-beats-default.conf"
            ),
            451,
        ),
        (
            "block-default-deny",
            include_str!("../../../../verification/chain-member-status/block-default-deny.conf"),
            437,
        ),
    ];
    for (name, source, status) in cases {
        let rules = Engine.load(source).unwrap();
        for _ in 0..2 {
            let mut tx = rules.transaction(Request::new("GET"));
            let expected = if status == 200 {
                Outcome::Continue
            } else {
                Outcome::Deny {
                    status,
                    rule_id: 9701,
                }
            };
            let actual = tx.process_request_headers().unwrap();
            assert_eq!(actual, expected, "{name}");
            println!("{name}: {actual:?}");
        }
    }
}

#[test]
fn invalid_continuation_status_and_disruption_remain_errors() {
    for action in ["status:99", "status:600", "status:bad", "deny,status:437"] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:9701,phase:1,deny,chain\"\nSecRule REQUEST_METHOD \"@streq GET\" \"{action}\"\n"
        );
        assert!(Engine.load(&source).is_err(), "{action}");
    }
}

#[test]
fn original_2423_first_three_status_observations() {
    use modsec::Header;
    let sources = [
        include_str!("../../../../verification/chain-member-status/original-1.conf"),
        include_str!("../../../../verification/chain-member-status/original-2.conf"),
        include_str!("../../../../verification/chain-member-status/original-3.conf"),
    ];
    let headers = [
        Header {
            name: b"Host",
            value: b"localhost",
        },
        Header {
            name: b"Content-Length",
            value: b"0",
        },
        Header {
            name: b"Transfer-Encoding",
            value: b"deflate",
        },
    ];
    for source in sources {
        let rules = Engine.load(source).unwrap();
        let mut tx =
            rules.transaction(Request::with_uri(b"GET", b"/match-this").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Deny {
                status: 437,
                rule_id: 1
            }
        );
    }
}

#[test]
fn unsuccessful_chain_status_does_not_rewrite_a_later_deny() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:9701,phase:1,deny,chain\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"status:437\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:9702,phase:1,deny\"\n"
    );
    let rules = Engine.load(source).unwrap();
    for method in ["GET", "POST", "GET"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            if method == "GET" {
                Outcome::Deny {
                    status: 403,
                    rule_id: 9702,
                }
            } else {
                Outcome::Continue
            }
        );
    }
}

#[test]
fn issue_2423_tx_regex_sees_header_names_set_by_chain_starter() {
    use modsec::Header;
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS_NAMES \"^.*$\" \"phase:2,setvar:'tx.header_name_%{TX.0}=%{TX.0}',deny,t:lowercase,capture,id:500065,chain\"\n",
        "SecRule TX:/^header_name_/ \"@within /name1/restricted/name3/\" \"status:437\"\n"
    );
    let headers = [
        Header {
            name: b"Host",
            value: b"localhost",
        },
        Header {
            name: b"Restricted",
            value: b"attack",
        },
        Header {
            name: b"Other",
            value: b"Value",
        },
        Header {
            name: b"Content-Length",
            value: b"0",
        },
    ];
    let rules = Engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 437,
            rule_id: 500065
        }
    );
}
