use modsec::{Engine, Outcome, Request};

#[test]
fn method_rule_runs_only_in_phase_two_and_is_transaction_local() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecResponseBodyAccess On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:20,phase:2,deny,status:409\"\n",
        ))
        .unwrap();
    let body = [0xff, 0x00];
    let mut post = rules.transaction(Request::with_uri(b"POST", b"/x").with_request_body(&body));
    assert_eq!(post.request_body(), Some(&body[..]));
    assert_eq!(post.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        post.process_request_body().unwrap(),
        Outcome::Deny {
            status: 409,
            rule_id: 20
        }
    );
    assert_eq!(post.process_request_body().unwrap(), Outcome::Continue);

    let mut get = rules.transaction(Request::new("GET"));
    assert_eq!(get.process_request_body().unwrap(), Outcome::Continue);
    let mut another_post = rules.transaction(Request::new("POST"));
    assert_eq!(
        another_post.process_request_body().unwrap(),
        Outcome::Deny {
            status: 409,
            rule_id: 20
        }
    );
}

#[test]
fn keyed_response_headers_match_only_in_response_phase_and_are_transaction_local() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESPONSE_HEADERS:fruit \"@streq apple\" \"id:201,phase:3,deny,status:418\"\n",
        ))
        .unwrap();
    let response = [modsec::Header {
        name: b"Fruit",
        value: b"apple",
    }];
    let mut hit = rules.transaction(Request::new("GET").with_response_headers(&response));
    assert_eq!(hit.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        hit.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 201
        }
    );
    let mut absent = rules.transaction(Request::new("GET"));
    assert_eq!(
        absent.process_response_headers().unwrap(),
        Outcome::Continue
    );
    let other = [modsec::Header {
        name: b"Color",
        value: b"apple",
    }];
    let mut unrelated = rules.transaction(Request::new("GET").with_response_headers(&other));
    assert_eq!(
        unrelated.process_response_headers().unwrap(),
        Outcome::Continue
    );
}

#[test]
fn keyed_response_header_empty_duplicate_and_unrelated_values() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESPONSE_HEADERS:fruit \"@streq apple\" \"id:202,phase:3,deny,status:419\"\n",
        ))
        .unwrap();
    let empty = [modsec::Header {
        name: b"Fruit",
        value: b"",
    }];
    let duplicates = [
        modsec::Header {
            name: b"Fruit",
            value: b"pear",
        },
        modsec::Header {
            name: b"fruit",
            value: b"apple",
        },
    ];
    let unrelated_request = [modsec::Header {
        name: b"Fruit",
        value: b"apple",
    }];
    let malformed_name = [modsec::Header {
        name: b"Fruit:",
        value: b"apple",
    }];
    let cases = [
        (
            Request::new("GET").with_response_headers(&empty),
            Outcome::Continue,
        ),
        (
            Request::new("GET").with_response_headers(&duplicates),
            Outcome::Deny {
                status: 419,
                rule_id: 202,
            },
        ),
        (
            Request::new("GET").with_headers(&unrelated_request),
            Outcome::Continue,
        ),
        (
            Request::new("GET").with_response_headers(&malformed_name),
            Outcome::Continue,
        ),
        (
            Request::new("GET").with_response_headers(&[]),
            Outcome::Continue,
        ),
    ];
    for (request, expected) in cases {
        let mut tx = rules.transaction(request);
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_headers().unwrap(), expected);
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    }
}

#[test]
fn unsupported_phase_is_rejected() {
    assert!(
        Engine
            .load(
                "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1,phase:6,deny\"\n"
            )
            .is_err()
    );
}

#[test]
fn skip_and_skip_after_are_local_to_the_selected_phase() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecResponseBodyAccess On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:80,phase:2,skip:1,pass\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:81,phase:2,deny,status:481\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:82,phase:2,skipAfter:done,pass\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:83,phase:2,deny,status:483\"\n",
            "SecMarker done\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:84,phase:2,deny,status:484\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:85,phase:1,deny,status:485\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 484,
            rule_id: 84
        }
    );
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 485,
            rule_id: 85
        }
    );
}

#[test]
fn response_body_access_off_does_not_mask_sticky_phase_failure() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecResponseBodyAccess Off\n",
            "SecAction \"id:900,phase:1,pass,nolog,setvar:TX.gate=x\"\n",
            "SecRule TX:/[/ \"@streq x\" \"id:901,phase:1,deny\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(matches!(
        tx.process_request_headers(),
        Err(modsec::TransactionError::InvalidTxSelector(_))
    ));
    assert!(matches!(
        tx.process_response_body(),
        Err(modsec::TransactionError::State(
            modsec::state::StateError::PreviousExecutionFailed
        ))
    ));
}

#[test]
fn response_and_logging_stages_dispatch_their_own_phases() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecResponseBodyAccess On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:31,phase:3,deny,status:431\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:41,phase:4,deny,status:441\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:51,phase:5,deny,status:451\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_logging().unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 51
        }
    );
    assert_eq!(
        tx.process_response_body().unwrap(),
        Outcome::Deny {
            status: 441,
            rule_id: 41
        }
    );
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 431,
            rule_id: 31
        }
    );
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
}

#[test]
fn response_body_access_defaults_off_and_explicit_off_preserves_phase_five() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:61,phase:4,deny,status:461\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:62,phase:5,deny,status:462\"\n",
    );
    let body = [0xff, 0];
    let headers = [modsec::Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let rules = Engine.load(source).unwrap();
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_response_headers(&headers)
            .with_response_body(&body),
    );
    assert_eq!(tx.response_body(), Some(&body[..]));
    assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_logging().unwrap(),
        Outcome::Deny {
            status: 462,
            rule_id: 62
        }
    );

    let rules = Engine
        .load(&format!("SecResponseBodyAccess Off\n{source}"))
        .unwrap();
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_response_headers(&headers)
            .with_response_body(&body),
    );
    assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_logging().unwrap(),
        Outcome::Deny {
            status: 462,
            rule_id: 62
        }
    );
}

#[test]
fn response_body_access_on_enables_phase_four() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecResponseBodyAccess On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:63,phase:4,deny,status:463\"\n",
        ))
        .unwrap();
    let body = [0];
    let headers = [modsec::Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_response_headers(&headers)
            .with_response_body(&body),
    );
    assert_eq!(
        tx.process_response_body().unwrap(),
        Outcome::Deny {
            status: 463,
            rule_id: 63
        }
    );
}

#[test]
fn response_mime_type_allow_list_selects_phase_four_content_type() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeTypesClear\n",
            "SecResponseBodyMimeType \"application/json text/plain\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:64,phase:4,deny,status:464\"\n",
        ))
        .unwrap();
    let body = b"{}";
    let json_headers = [modsec::Header {
        name: b"Content-Type",
        value: b"application/json; charset=utf-8",
    }];
    let mut json = rules.transaction(
        Request::new("GET")
            .with_response_headers(&json_headers)
            .with_response_body(body),
    );
    assert_eq!(
        json.process_response_body().unwrap(),
        Outcome::Deny {
            status: 464,
            rule_id: 64
        }
    );

    let plain_headers = [modsec::Header {
        name: b"Content-Type",
        value: b"text/html",
    }];
    let mut plain = rules.transaction(
        Request::new("GET")
            .with_response_headers(&plain_headers)
            .with_response_body(body),
    );
    assert_eq!(plain.process_response_body().unwrap(), Outcome::Continue);
}

#[test]
fn unquoted_mime_list_and_clear_directive_dispatch_phase_four() {
    let prefix = "SecRuleEngine On\nSecResponseBodyAccess On\n";
    let rule = "SecRule REQUEST_METHOD \"@streq GET\" \"id:65,phase:4,deny,status:465\"\n";
    let body = b"body";
    let headers = [modsec::Header {
        name: b"Content-Type",
        value: b"application/json",
    }];

    let rules = Engine
        .load(&format!(
            "{prefix}SecResponseBodyMimeType application/json text/plain\n{rule}"
        ))
        .unwrap();
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_response_headers(&headers)
            .with_response_body(body),
    );
    assert_eq!(
        tx.process_response_body().unwrap(),
        Outcome::Deny {
            status: 465,
            rule_id: 65
        }
    );

    let rules = Engine.load(&format!("{prefix}SecResponseBodyMimeType application/json text/plain\nSecResponseBodyMimeTypesClear\n{rule}")).unwrap();
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_response_headers(&headers)
            .with_response_body(body),
    );
    assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
}

#[test]
fn separate_response_mime_directives_accumulate_until_explicit_clear() {
    let prefix = concat!(
        "SecRuleEngine On\nSecResponseBodyAccess On\n",
        "SecResponseBodyMimeTypesClear\n",
        "SecResponseBodyMimeType application/json\n",
        "SecResponseBodyMimeType text/plain\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:66,phase:4,deny,status:466\"\n",
    );
    let rules = Engine.load(prefix).unwrap();
    let body = b"body";
    for content_type in [b"application/json".as_slice(), b"text/plain"] {
        let headers = [modsec::Header {
            name: b"Content-Type",
            value: content_type,
        }];
        let mut tx = rules.transaction(
            Request::new("GET")
                .with_response_headers(&headers)
                .with_response_body(body),
        );
        assert_eq!(
            tx.process_response_body().unwrap(),
            Outcome::Deny {
                status: 466,
                rule_id: 66
            }
        );
    }
}

#[test]
fn response_status_and_borrowed_body_are_operands_in_their_gated_phases() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeTypesClear\n",
            "SecResponseBodyMimeType application/json\n",
            "SecRule RESPONSE_STATUS \"@streq 201\" \"id:70,phase:5,deny,status:470\"\n",
            "SecRule RESPONSE_BODY \"@streq payload\" \"id:71,phase:4,deny,status:471\"\n",
        ))
        .unwrap();
    let content_type = [modsec::Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let body = String::from("payload");
    let mut matching = rules.transaction(
        Request::new("GET")
            .with_response_status(201)
            .with_response_headers(&content_type)
            .with_response_body(body.as_bytes()),
    );
    assert_eq!(
        matching.process_response_body().unwrap(),
        Outcome::Deny {
            status: 471,
            rule_id: 71
        }
    );
    assert_eq!(
        matching.process_logging().unwrap(),
        Outcome::Deny {
            status: 470,
            rule_id: 70
        }
    );
    assert_eq!(matching.response_body().unwrap().as_ptr(), body.as_ptr());

    let mut mismatch = rules.transaction(
        Request::new("GET")
            .with_response_status(202)
            .with_response_headers(&content_type)
            .with_response_body(b"different"),
    );
    assert_eq!(mismatch.process_response_body().unwrap(), Outcome::Continue);
    assert_eq!(mismatch.process_logging().unwrap(), Outcome::Continue);

    let other_type = [modsec::Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let mut mime_blocked = rules.transaction(
        Request::new("GET")
            .with_response_headers(&other_type)
            .with_response_body(b"payload"),
    );
    assert_eq!(
        mime_blocked.process_response_body().unwrap(),
        Outcome::Continue
    );
}
