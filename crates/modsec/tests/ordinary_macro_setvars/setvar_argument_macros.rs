use modsec::{Argument, Engine, Header, Outcome, Request};

#[test]
fn ordinary_get_setvars_interleave_actions_for_each_successful_candidate() {
    for (target, uri, expected_first, expected_second) in [
        (
            "ARGS_GET:fruit",
            b"/?fruit=pear&fruit=plum".as_slice(),
            b"plumpear".as_slice(),
            b"plumplumpear".as_slice(),
        ),
        (
            "ARGS_GET:fruit",
            b"/?fruit=plum&fruit=pear".as_slice(),
            b"pearplum".as_slice(),
            b"pearpearplum".as_slice(),
        ),
        (
            "ARGS_GET",
            b"/?fruit=pear&fruit=plum".as_slice(),
            b"pearplum".as_slice(),
            b"pearpearplum".as_slice(),
        ),
        (
            "ARGS_GET",
            b"/?fruit=plum&fruit=pear".as_slice(),
            b"plumpear".as_slice(),
            b"plumplumpear".as_slice(),
        ),
    ] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecRule {target} \"@rx ^(pear|plum)$\" \"id:91320,phase:1,pass,log,msg:'fruit candidate',setvar:TX.first=%{{TX.first}}%{{MATCHED_VAR}},setvar:TX.second=%{{TX.second}}%{{TX.first}}\"\nSecRule TX:first \"@rx .*\" \"id:91321,phase:1,pass,nolog\"\n"
            ))
            .unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.tx_get("first").unwrap(),
            Some(expected_first),
            "{target}"
        );
        assert_eq!(
            tx.tx_get("second").unwrap(),
            Some(expected_second),
            "{target}"
        );
    }
}

#[test]
fn keyed_get_and_post_assignment_macros_feed_later_rules_and_reset_per_transaction() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:91301,phase:1,pass,nolog,setvar:TX.fruit=%{ARGS_GET:fruit},setvar:TX.color=%{ARGS_POST:color}\"\n",
        "SecRule TX:fruit \"@streq plum\" \"id:91302,phase:1,deny,status:419\"\n",
        "SecRule TX:color \"@streq blue\" \"id:91303,phase:1,deny,status:420\"\n",
    )).unwrap();
    let form = [Argument {
        name: b"color",
        value: b"blue",
    }];
    let mut positive = rules.transaction(
        Request::with_uri(b"POST", b"/?fruit=pear&fruit=plum")
            .with_argument_sources(None, Some(&form)),
    );
    assert_eq!(
        positive.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 91302
        }
    );
    assert_eq!(positive.tx_get("fruit").unwrap(), Some(b"plum".as_slice()));
    assert_eq!(positive.tx_get("color").unwrap(), Some(b"blue".as_slice()));

    let mut missing = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(
        missing.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(missing.tx_get("fruit").unwrap(), Some(b"".as_slice()));
    assert_eq!(missing.tx_get("color").unwrap(), Some(b"".as_slice()));
}

#[test]
fn dotted_keyed_get_and_post_assignment_macros_are_source_specific() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:91330,phase:1,pass,log,msg:'projection',logdata:'get=%{ARGS_GET.json.fruit};post=%{ARGS_POST.json.color}',setvar:TX.get=%{ARGS_GET.json.fruit},setvar:TX.post=%{ARGS_POST.json.color}\"\n",
        "SecRule TX:get \"@streq pear\" \"id:91331,phase:1,deny,status:431\"\n",
        "SecRule TX:post \"@streq blue\" \"id:91332,phase:1,deny,status:432\"\n",
    )).unwrap();
    let form = [Argument {
        name: b"json.color",
        value: b"blue",
    }];
    let mut both = rules.transaction(
        Request::with_uri(b"POST", b"/?json.fruit=pear").with_argument_sources(None, Some(&form)),
    );
    assert_eq!(
        both.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 431,
            rule_id: 91331
        }
    );
    assert_eq!(both.tx_get("get").unwrap(), Some(b"pear".as_slice()));
    assert_eq!(both.tx_get("post").unwrap(), Some(b"blue".as_slice()));
    assert_eq!(
        both.messages()[0].logdata.as_deref(),
        Some("get=pear;post=blue")
    );

    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.tx_get("get").unwrap(), Some(b"".as_slice()));
    assert_eq!(fresh.tx_get("post").unwrap(), Some(b"".as_slice()));
}

#[test]
fn keyed_argument_macros_are_case_insensitive_and_preserve_non_utf8_values() {
    let rules = Engine.load("SecRuleEngine On\nSecAction \"id:91304,phase:1,pass,nolog,setvar:TX.value=%{ARGS_GET:FRUIT}\"\n").unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?fruit=%FF"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("value").unwrap(), Some(&[0xff][..]));
}

#[test]
fn combined_keyed_assignment_prefers_form_and_is_available_to_later_predicate() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:91305,phase:1,pass,nolog,setvar:TX.fruit=%{ARGS:fruit}\"\n",
            "SecRule TX:fruit \"@streq green\" \"id:91306,phase:1,deny,status:421\"\n",
        ))
        .unwrap();
    let query = [Argument {
        name: b"fruit",
        value: b"red",
    }];
    let form = [Argument {
        name: b"fruit",
        value: b"green",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/").with_argument_sources(Some(&query), Some(&form)),
    );
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 421,
            rule_id: 91306
        }
    );
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"green".as_slice()));

    // Combined lookup sees source slices directly, even though the legacy flat view is empty.
    let mut absent = rules
        .transaction(Request::with_uri(b"POST", b"/").with_argument_sources(Some(&[]), Some(&[])));
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(absent.tx_get("fruit").unwrap(), Some(b"".as_slice()));

    let mut reused = rules
        .transaction(Request::with_uri(b"POST", b"/").with_argument_sources(Some(&query), None));
    assert_eq!(reused.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(reused.tx_get("fruit").unwrap(), Some(b"red".as_slice()));
}

#[test]
fn retained_logdata_combined_key_matches_form_preferred_reference_and_keeps_json_members() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRequestBodyAccess On\n",
            "SecAction \"id:91309,phase:2,pass,log,msg:'fruit=%{ARGS:fruit}',logdata:'%{ARGS:fruit}',setvar:TX.fruit=%{ARGS:fruit}\"\n",
            "SecAction \"id:91310,phase:5,pass,log,msg:'%{ARGS:fruit};%{ARGS:json.fruit}',logdata:'%{ARGS:fruit};%{ARGS:json.fruit}'\"\n",
        ))
        .unwrap();
    let headers = [modsec::Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    for (query, body, expected) in [
        (b"/?fruit=plum".as_slice(), b"fruit=pear".as_slice(), "pear"),
        (b"/?fruit=pear".as_slice(), b"fruit=plum".as_slice(), "plum"),
        (b"/".as_slice(), b"fruit=pear".as_slice(), "pear"),
        (b"/?fruit=plum".as_slice(), b"".as_slice(), "plum"),
        (b"/".as_slice(), b"other=pear".as_slice(), ""),
        (b"/".as_slice(), b"".as_slice(), ""),
    ] {
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", query)
                .with_headers(&headers)
                .with_request_body(body),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        tx.process_request_body().unwrap();
        assert_eq!(
            tx.messages()[0].message.as_deref(),
            Some(format!("fruit={expected}").as_str())
        );
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some(expected));
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(expected.as_bytes()));
        tx.process_response_headers().unwrap();
        tx.process_response_body().unwrap();
        tx.process_logging().unwrap();
        let later = format!("{expected};");
        assert_eq!(tx.messages()[1].message.as_deref(), Some(later.as_str()));
        assert_eq!(tx.messages()[1].logdata.as_deref(), Some(later.as_str()));
    }
}

#[test]
fn retained_logdata_combined_json_key_precedes_colliding_query_key() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecRequestBodyAccess On\n",
        "SecAction \"id:91311,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\n",
        "SecAction \"id:91312,phase:2,pass,log,msg:'%{ARGS:json.label}',logdata:'%{ARGS:json.label}',setvar:TX.saved=%{ARGS:json.label}\"\n",
        "SecAction \"id:91313,phase:2,pass,log,msg:'%{ARGS:json.label};%{TX.saved}',logdata:'%{ARGS:json.label};%{TX.saved}'\"\n",
        "SecAction \"id:91314,phase:5,pass,log,msg:'%{ARGS:json.label};%{TX.saved}',logdata:'%{ARGS:json.label};%{TX.saved}'\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    for (uri, body, expected) in [
        (
            b"/grocer?json.label=quince".as_slice(),
            br#"{"label":"medlar"}"#.as_slice(),
            "medlar",
        ),
        (
            b"/grocer?json.label=medlar".as_slice(),
            br#"{"label":"quince"}"#.as_slice(),
            "quince",
        ),
        (
            b"/grocer?json.label=quince".as_slice(),
            br#"{"other":"medlar"}"#.as_slice(),
            "quince",
        ),
        (
            b"/grocer".as_slice(),
            br#"{"label":"medlar"}"#.as_slice(),
            "medlar",
        ),
    ] {
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", uri)
                .with_headers(&headers)
                .with_request_body(body),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        let phase2_ids = tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>();
        assert_eq!(phase2_ids, [91312, 91313]);
        assert_eq!(tx.messages()[0].message.as_deref(), Some(expected));
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some(expected));
        assert_eq!(
            tx.messages()[1].message.as_deref(),
            Some(format!("{expected};{expected}").as_str())
        );
        assert_eq!(
            tx.messages()[1].logdata.as_deref(),
            Some(format!("{expected};{expected}").as_str())
        );
        assert_eq!(tx.tx_get("saved").unwrap(), Some(expected.as_bytes()));
        tx.process_response_headers().unwrap();
        tx.process_response_body().unwrap();
        tx.process_logging().unwrap();
        assert_eq!(
            tx.messages()[2].logdata.as_deref(),
            Some(format!("{expected};{expected}").as_str())
        );
    }
}

#[test]
fn combined_argument_size_scalar_assignment_is_byte_count_and_transaction_local() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:91307,phase:1,pass,nolog,setvar:TX.size=%{ARGS_COMBINED_SIZE}\"\n",
            "SecRule TX:size \"@streq 10.000000\" \"id:91308,phase:1,deny,status:422\"\n",
        ))
        .unwrap();
    let args = [
        Argument {
            name: b"fruit",
            value: b"pear",
        },
        Argument {
            name: b"x",
            value: b"",
        },
    ];
    let mut tx =
        rules.transaction(Request::with_uri(b"GET", b"/").with_argument_sources(Some(&args), None));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 422,
            rule_id: 91308
        }
    );
    assert_eq!(tx.tx_get("size").unwrap(), Some(b"10.000000".as_slice()));

    let mut empty = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(empty.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(empty.tx_get("size").unwrap(), Some(b"".as_slice()));
}

// Model the host's URL-encoded query/form parsing at the public Request boundary.
// The engine accepts already-parsed argument slices; this intentionally exercises
// parsed public inputs rather than replacing the lower-level slice regression above.
fn parse_urlencoded(input: &[u8]) -> Vec<Argument<'_>> {
    input
        .split(|byte| *byte == b'&')
        .filter(|field| !field.is_empty())
        .map(|field| {
            let split = field
                .iter()
                .position(|byte| *byte == b'=')
                .unwrap_or(field.len());
            Argument {
                name: &field[..split],
                value: field.get(split + 1..).unwrap_or_default(),
            }
        })
        .collect()
}

#[test]
fn combined_size_rhs_is_observed_across_ordered_request_phases() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRequestBodyAccess On\n",
            "SecAction \"id:91313,phase:1,pass,nolog,setvar:TX.phase1=%{ARGS_COMBINED_SIZE}\"\n",
            "SecAction \"id:91314,phase:2,pass,nolog,setvar:TX.phase2=%{ARGS_COMBINED_SIZE}\"\n",
        ))
        .unwrap();
    let headers = [modsec::Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    // Query arguments are present for phase 1; form arguments are parsed from
    // the borrowed body only when request-body processing runs, as in native.
    let request = Request::with_uri(b"POST", b"/order?fruit=pear")
        .with_headers(&headers)
        .with_request_body(b"x=");
    let mut tx = rules.transaction(request);
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let phase1 = tx.tx_get("phase1").unwrap().unwrap().to_vec();
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    let phase2 = tx.tx_get("phase2").unwrap().unwrap().to_vec();
    assert_eq!(phase1, b"9.000000");
    assert_eq!(phase2, b"10.000000");
}

#[test]
fn combined_size_matched_macro_text_reaches_phase_two_consumers() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/ARGS-COMBINED-SIZE-MATCHED-001.conf"
        ))
        .unwrap();
    for (uri, body) in [
        (b"/fruit".as_slice(), b"".as_slice()),
        (b"/fruit?".as_slice(), b"".as_slice()),
        (b"/fruit?=".as_slice(), b"".as_slice()),
        (b"/fruit?fruit=pear".as_slice(), b"".as_slice()),
        (b"/fruit".as_slice(), b"fruit=pear".as_slice()),
    ] {
        let headers = [
            modsec::Header {
                name: b"Content-Type",
                value: b"application/x-www-form-urlencoded",
            },
            modsec::Header {
                name: b"Content-Length",
                value: if body.is_empty() { b"0" } else { b"10" },
            },
        ];
        let request = Request::with_uri(b"POST", uri)
            .with_headers(&headers)
            .with_request_body(body);
        let mut tx = rules.transaction(request);
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);

        let messages = tx.messages();
        let observed_ids: Vec<_> = messages.iter().map(|message| message.rule_id).collect();
        let expected_ids: &[u64] = match (uri, body) {
            (b"/fruit", b"") | (b"/fruit?", b"") => &[933600, 933605],
            (b"/fruit?=", b"") => &[933600, 933605],
            _ => &[933600, 933601, 933602, 933603, 933606, 933607],
        };
        assert_eq!(observed_ids, expected_ids);
        for id in [
            933600, 933601, 933602, 933603, 933605, 933606, 933607, 933611,
        ] {
            if !observed_ids.contains(&id) {
                continue;
            }
            let message = messages
                .iter()
                .find(|message| message.rule_id == id)
                .unwrap();
            assert_eq!(
                message.logdata.as_deref(),
                Some(match id {
                    933600 if expected_ids.contains(&933601) => "size=9.000000",
                    933600 if uri == b"/fruit?=" => "size=0.000000",
                    933600 => "size=",
                    933605 => "",
                    _ => "9.000000",
                }),
                "rule {id}"
            );
        }
    }
}

#[test]
fn parsed_query_and_form_sources_set_numeric_rhs_and_match_later_tx_predicates() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:91309,phase:1,pass,nolog,setvar:TX.size=%{ARGS_COMBINED_SIZE}\"\n",
            "SecRule TX:size \"@streq 9.000000\" \"id:91310,phase:1,deny,status:423\"\n",
            "SecRule TX:size \"@streq 10.000000\" \"id:91311,phase:1,deny,status:424\"\n",
            "SecRule TX:size \"@streq 5.000000\" \"id:91312,phase:1,deny,status:425\"\n",
        ))
        .unwrap();
    let query = parse_urlencoded(b"fruit=pear");
    let form = parse_urlencoded(b"x=");
    let mut both = rules.transaction(
        Request::with_uri(b"POST", b"/?fruit=pear&ignored=query")
            .with_argument_sources(Some(&query), Some(&form)),
    );
    assert_eq!(
        both.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 424,
            rule_id: 91311
        }
    );
    assert_eq!(both.tx_get("size").unwrap(), Some(b"10.000000".as_slice()));

    let only_query = parse_urlencoded(b"fruit=pear");
    let mut query_tx = rules.transaction(
        Request::with_uri(b"GET", b"/?fruit=pear").with_argument_sources(Some(&only_query), None),
    );
    assert_eq!(
        query_tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 423,
            rule_id: 91310
        }
    );
    assert_eq!(
        query_tx.tx_get("size").unwrap(),
        Some(b"9.000000".as_slice())
    );

    let empty_value = parse_urlencoded(b"fruit=");
    let mut empty_tx = rules.transaction(
        Request::with_uri(b"GET", b"/?fruit=").with_argument_sources(Some(&empty_value), None),
    );
    assert_eq!(
        empty_tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 425,
            rule_id: 91312
        }
    );
    assert_eq!(
        empty_tx.tx_get("size").unwrap(),
        Some(b"5.000000".as_slice())
    );

    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.tx_get("size").unwrap(), Some(b"".as_slice()));
}

#[test]
fn explicit_host_form_source_wins_over_raw_urlencoded_body_through_phase_two() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS_POST:fruit \"@streq host\" \"id:91320,phase:2,deny,status:423\"\n",
            "SecRule ARGS_POST:fruit \"@streq raw\" \"id:91321,phase:2,deny,status:424\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let host = [Argument {
        name: b"fruit",
        value: b"host",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/")
            .with_headers(&headers)
            .with_request_body(b"fruit=raw")
            .with_argument_sources(None, Some(&host)),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 423,
            rule_id: 91320
        }
    );
    assert_eq!(
        tx.readback(b"ARGS_POST:fruit").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"host"
    );

    let empty: [Argument<'_>; 0] = [];
    let mut explicitly_empty = rules.transaction(
        Request::with_uri(b"POST", b"/")
            .with_headers(&headers)
            .with_request_body(b"fruit=raw")
            .with_argument_sources(None, Some(&empty)),
    );
    assert_eq!(
        explicitly_empty.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        explicitly_empty.process_request_body().unwrap(),
        Outcome::Continue
    );
}

#[test]
fn automatic_query_and_explicit_host_form_aggregate_readback_survives_phases_and_transactions() {
    use modsec::TransactionReadError;

    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let host = [
        Argument {
            name: b"fruit",
            value: b"apple",
        },
        Argument {
            name: b"fruit",
            value: b"plum",
        },
    ];
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule ARGS:fruit \"@streq pear\" \"id:91330,phase:2,pass,log,msg:'query'\"\n",
        "SecRule ARGS:fruit \"@streq apple\" \"id:91331,phase:2,pass,log,msg:'host'\"\n",
        "SecRule ARGS:fruit \"@streq plum\" \"id:91332,phase:2,pass,log,msg:'host duplicate'\"\n",
        "SecRule ARGS \"@contains plum\" \"id:91335,phase:2,pass,log,msg:'aggregate host'\"\n",
        "SecAction \"id:91333,phase:2,pass,nolog,setvar:TX.phase2=%{ARGS:fruit}\"\n",
        "SecRule TX:phase2 \"@streq plum\" \"id:91334,phase:5,pass,log,msg:'phase5'\"\n",
        "SecRule ARGS:fruit \"@streq plum\" \"id:91336,phase:5,pass,log,msg:'phase5 host'\"\n",
        "SecRule ARGS \"@contains plum\" \"id:91337,phase:5,pass,log,msg:'phase5 aggregate host'\"\n",
    )).unwrap();

    for _ in 0..2 {
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/fruit?fruit=pear&fruit=lemon")
                .with_headers(&headers)
                .with_request_body(b"fruit=raw")
                .with_argument_sources(None, Some(&host)),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        let phase2_ids = tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>();
        assert_eq!(phase2_ids, [91330, 91331, 91332, 91335]);
        for selector in [
            b"ARGS".as_slice(),
            b"ARGS:fruit",
            b"ARGS_GET:fruit",
            b"ARGS_POST:fruit",
        ] {
            assert!(tx.readback(selector).unwrap().is_some());
        }
        let values = tx.readback(b"ARGS:fruit").unwrap().unwrap();
        assert_eq!(
            values.iter().map(|v| v.bytes.as_ref()).collect::<Vec<_>>(),
            [b"pear".as_slice(), b"lemon", b"apple", b"plum"]
        );
        tx.process_response_headers().unwrap();
        tx.process_response_body().unwrap();
        tx.process_logging().unwrap();
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            [91330, 91331, 91332, 91335, 91334, 91336, 91337]
        );
        assert!(matches!(
            tx.readback(b"NOT_A_SELECTOR"),
            Err(TransactionReadError::UnsupportedSelector(_))
        ));
    }

    let empty: [Argument<'_>; 0] = [];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/fruit?fruit=pear")
            .with_headers(&headers)
            .with_request_body(b"fruit=raw")
            .with_argument_sources(None, Some(&empty)),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.readback(b"ARGS:fruit").unwrap().unwrap().len(), 1);
    assert_eq!(tx.readback(b"ARGS_POST:fruit").unwrap(), Some(vec![]));
}

#[test]
fn combined_size_zero_assignment_has_a_framed_public_value_and_later_control() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:91315,phase:1,pass,nolog,setvar:TX.size=%{ARGS_COMBINED_SIZE}\"\n",
            "SecRule TX:size \"@streq 0\" \"id:91316,phase:1,deny,status:426\"\n",
            "SecRule TX:size \"@streq 0\" \"id:91320,phase:1,pass,nolog,setvar:TX.zero_label=phase1_zero\"\n",
        ))
        .unwrap();

    // Native RHS expansion yields an empty scalar for effective size zero.
    let mut no_args = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(
        no_args.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(no_args.tx_get("size").unwrap(), Some(b"".as_slice()));
    assert_eq!(no_args.tx_get("zero_label").unwrap(), None);

    // A present empty-name/empty-value argument also expands to an empty
    // scalar. `Some(empty)` distinguishes it from a missing TX assignment.
    let empty = [Argument {
        name: b"",
        value: b"",
    }];
    let mut zero_arg = rules
        .transaction(Request::with_uri(b"GET", b"/").with_argument_sources(Some(&empty), None));
    assert_eq!(
        zero_arg.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(zero_arg.tx_get("size").unwrap(), Some(b"".as_slice()));
    assert_eq!(zero_arg.tx_get("zero_label").unwrap(), None);
}

#[test]
fn combined_size_rhs_uses_framed_nonzero_labels_for_assignment_predicates() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:91317,phase:1,pass,nolog,setvar:TX.size=%{ARGS_COMBINED_SIZE}\"\n",
            "SecRule TX:size \"@streq 9.000000\" \"id:91318,phase:1,pass,nolog,setvar:TX.size_label=phase1_nine\"\n",
            "SecRule TX:size \"@streq 10.000000\" \"id:91319,phase:1,pass,nolog,setvar:TX.size_label=phase1_ten\"\n",
        ))
        .unwrap();
    let args = [Argument {
        name: b"fruit",
        value: b"pear",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/?fruit=pear").with_argument_sources(Some(&args), None),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("size").unwrap(), Some(b"9.000000".as_slice()));
    assert_eq!(
        tx.tx_get("size_label").unwrap(),
        Some(b"phase1_nine".as_slice())
    );

    let form = [Argument {
        name: b"x",
        value: b"",
    }];
    let mut with_form = rules.transaction(
        Request::with_uri(b"POST", b"/?json.fruit=pear")
            .with_argument_sources(Some(&args), Some(&form)),
    );
    assert_eq!(
        with_form.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        with_form.tx_get("size").unwrap(),
        Some(b"10.000000".as_slice())
    );
    assert_eq!(
        with_form.tx_get("size_label").unwrap(),
        Some(b"phase1_ten".as_slice())
    );
}
