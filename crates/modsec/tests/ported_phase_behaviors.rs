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
fn request_body_policy_effects_are_exposed_after_the_body_phase() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRequestBodyAccess On\n",
            "SecRequestBodyLimit 2\n",
            "SecRequestBodyLimitAction ProcessPartial\n",
        ))
        .unwrap();
    let body = b"abcd";
    let mut tx = rules.transaction(Request::new("POST").with_request_body(body));
    assert!(tx.request_body_decision().is_none());
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    let decision = tx.request_body_decision().unwrap();
    assert_eq!(decision.original_body(), body);
    assert_eq!(decision.inspected_body(), b"ab");
    assert!(decision.inbound_data_error());
    assert!(!decision.rejected());
}

#[test]
fn non_file_limit_caps_urlencoded_but_not_plain_or_other_processors() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRequestBodyLimit 64\nSecRequestBodyNoFilesLimit 4\nSecRequestBodyLimitAction ProcessPartial\n")
        .unwrap();
    let body = b"a=bcdef";
    let mut plain = rules.transaction(Request::new("POST").with_request_body(body));
    plain.process_request_body().unwrap();
    assert_eq!(
        plain.request_body_decision().unwrap().inspected_body(),
        body
    );
    let headers = [modsec::Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut form = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    form.process_request_body().unwrap();
    assert_eq!(
        form.request_body_decision().unwrap().inspected_body(),
        b"a=bc"
    );
    let json = [modsec::Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let json_body = b"abcdef";
    let mut other = rules.transaction(
        Request::new("POST")
            .with_headers(&json)
            .with_request_body(json_body),
    );
    other.process_request_body().unwrap();
    assert_eq!(
        other.request_body_decision().unwrap().inspected_body(),
        json_body
    );
}

#[test]
fn no_files_limit_zero_disables_only_the_additional_cap() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRequestBodyLimit 8\nSecRequestBodyNoFilesLimit 0\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST").with_request_body(b"abcdef"));
    tx.process_request_body().unwrap();
    assert_eq!(
        tx.request_body_decision().unwrap().inspected_body(),
        b"abcdef"
    );
}

#[test]
fn no_files_limit_uses_strict_boundary_and_respects_engine_modes() {
    for (body, over) in [(b"ab".as_slice(), false), (b"abc", false), (b"abcd", true)] {
        let rules = Engine.load("SecRuleEngine On\nSecRequestBodyLimit 9\nSecRequestBodyNoFilesLimit 3\nSecRequestBodyLimitAction ProcessPartial\n").unwrap();
        let headers = [modsec::Header {
            name: b"Content-Type",
            value: b"application/x-www-form-urlencoded",
        }];
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(body),
        );
        tx.process_request_body().unwrap();
        let decision = tx.request_body_decision().unwrap();
        assert_eq!(decision.exceeds_limit(), over);
        assert_eq!(
            decision.inspected_body().len(),
            if over { 3 } else { body.len() }
        );
    }
    for mode in ["On", "DetectionOnly", "Off"] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine {mode}\nSecRequestBodyLimit 9\nSecRequestBodyNoFilesLimit 3\n"
            ))
            .unwrap();
        let headers = [modsec::Header {
            name: b"Content-Type",
            value: b"application/x-www-form-urlencoded",
        }];
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(b"abcd"),
        );
        let outcome = tx.process_request_body().unwrap();
        assert_eq!(outcome, Outcome::Continue);
    }
}

#[test]
fn invalid_no_files_limit_values_fail_loading() {
    for value in ["-1", "nope", "1k"] {
        assert!(
            Engine
                .load(&format!("SecRequestBodyNoFilesLimit {value}\n"))
                .is_err()
        );
    }
}

#[test]
fn request_body_limit_reject_is_a_host_visible_403_in_intervening_mode() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRequestBodyLimit 2\nSecRequestBodyLimitAction Reject\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST").with_request_body(b"abc"));
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::RequestBodyRejected { status: 403 }
    );
    let decision = tx.request_body_decision().unwrap();
    assert!(decision.inbound_data_error());
    assert!(decision.rejected());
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
fn attached_response_header_collection_is_available_before_response_phase() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule &RESPONSE_HEADERS \"@eq 1\" \"id:203,phase:1,deny,status:420\"\n",
            "SecRule RESPONSE_HEADERS:fruit \"@streq apple\" \"id:204,phase:3,deny,status:421\"\n",
        ))
        .unwrap();
    let response = [modsec::Header {
        name: b"Fruit",
        value: b"apple",
    }];
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_response_headers(&response)
            .with_response_protocol(b"HTTP/1.1"),
    );
    // Attached response headers are already available to phase one. Scalar
    // response metadata remains outside the early-phase publication change.
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 420,
            rule_id: 203
        }
    );
    assert_eq!(tx.response_headers(), Some(response.as_slice()));
    assert_eq!(tx.response_protocol(), Some(&b"HTTP/1.1"[..]));
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 421,
            rule_id: 204
        }
    );
}

#[test]
fn response_protocol_is_a_phase_three_rule_variable_and_transaction_local() {
    assert!(Engine
        .load("SecRuleEngine On\nSecRule RESPONSE_PROTOCOL[ \"@streq HTTP/1.1\" \"id:208,phase:3,deny\"\n")
        .is_err());
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESPONSE_PROTOCOL \"@streq HTTP/1.1\" \"id:205,phase:3,deny,status:422\"\n",
            "SecRule RESPONSE_PROTOCOL \"@streq HTTP/2\" \"id:206,phase:3,deny,status:423\"\n",
            "SecRule RESPONSE_PROTOCOL \"@streq HTTP/1.1\" \"id:207,phase:1,deny,status:424\"\n",
        ))
        .unwrap();
    let mut first = rules.transaction(Request::new("GET").with_response_protocol(b"HTTP/1.1"));
    assert_eq!(first.response_protocol(), Some(&b"HTTP/1.1"[..]));
    assert_eq!(first.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        first.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 422,
            rule_id: 205
        }
    );

    let mut second = rules.transaction(Request::new("GET").with_response_protocol(b"HTTP/2"));
    assert_eq!(
        second.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 423,
            rule_id: 206
        }
    );
    let mut absent = rules.transaction(Request::new("GET"));
    assert_eq!(
        absent.process_response_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(absent.response_protocol(), None);
}

#[test]
fn late_response_protocol_matches_preload_and_rejects_duplicates_or_closed_phase() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESPONSE_PROTOCOL \"@streq HTTP/1.1\" \"id:250,phase:3,deny,status:422\"\n",
            "SecRule RESPONSE_PROTOCOL \"@streq HTTP/2\" \"id:251,phase:3,deny,status:423\"\n",
        ))
        .unwrap();
    let mut late = rules.transaction(Request::new("GET"));
    late.process_request_headers().unwrap();
    let protocol = b"HTTP/1.1";
    late.attach_response_protocol(protocol).unwrap();
    assert_eq!(late.response_protocol(), Some(&protocol[..]));
    assert_eq!(
        late.attach_response_protocol(b"HTTP/2"),
        Err(modsec::ResponseAttachmentError::AlreadyAttached)
    );
    assert_eq!(
        late.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 422,
            rule_id: 250
        }
    );
    assert_eq!(
        late.attach_response_protocol(b"HTTP/2"),
        Err(modsec::ResponseAttachmentError::PhaseAlreadyProcessed)
    );

    let mut preload = rules.transaction(Request::new("GET").with_response_protocol(protocol));
    preload.process_request_headers().unwrap();
    assert_eq!(
        preload.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 422,
            rule_id: 250
        }
    );

    let mut empty = rules.transaction(Request::new("GET"));
    empty.attach_response_protocol(b"").unwrap();
    assert_eq!(empty.response_protocol(), Some(&b""[..]));
    assert_eq!(empty.process_response_headers().unwrap(), Outcome::Continue);
    let mut omitted = rules.transaction(Request::new("GET"));
    assert_eq!(omitted.response_protocol(), None);
    assert_eq!(omitted.attach_response_protocol(b""), Ok(()));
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
            "SecRuleEngine On\nSecResponseBodyAccess On\n",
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
fn response_mime_allow_list_normalizes_observed_type_not_configured_labels() {
    // v3.0.17 lowercases the observed media type before looking it up in the
    // configured set; configured labels themselves are not case-folded.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecResponseBodyAccess On\n",
            "SecResponseBodyMimeType text/plain\n",
            "SecRule RESPONSE_BODY \"@streq fruit\" \"id:6401,phase:4,deny,status:464\"\n",
        ))
        .unwrap();
    for (content_type, expected) in [
        (Some(b"text/plain".as_slice()), true),
        (Some(b"TEXT/PLAIN; charset=utf-8".as_slice()), true),
        (Some(b"application/json".as_slice()), false),
        (None, false),
    ] {
        let headers = content_type.map(|value| {
            [modsec::Header {
                name: b"Content-Type",
                value,
            }]
        });
        let request = headers.as_ref().map_or_else(
            || Request::new("GET").with_response_body(b"fruit"),
            |headers| {
                Request::new("GET")
                    .with_response_headers(headers)
                    .with_response_body(b"fruit")
            },
        );
        let mut tx = rules.transaction(request);
        assert_eq!(tx.response_body(), Some(&b"fruit"[..]));
        assert_eq!(
            tx.process_response_body().unwrap(),
            if expected {
                Outcome::Deny {
                    status: 464,
                    rule_id: 6401,
                }
            } else {
                Outcome::Continue
            }
        );
        assert_eq!(tx.response_body(), Some(&b"fruit"[..]));
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        // A fresh transaction does not inherit the previous phase-4 marker.
        let mut fresh = rules.transaction(Request::new("GET").with_response_body(b"fruit"));
        assert_eq!(fresh.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(fresh.process_logging().unwrap(), Outcome::Continue);
    }
    let mixed_config = Engine
        .load(concat!(
            "SecRuleEngine On\nSecResponseBodyAccess On\n",
            "SecResponseBodyMimeType TEXT/PLAIN\n",
            "SecRule RESPONSE_BODY \"@streq fruit\" \"id:6403,phase:4,deny,status:465\"\n",
        ))
        .unwrap();
    let headers = [modsec::Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let mut tx = mixed_config.transaction(
        Request::new("GET")
            .with_response_headers(&headers)
            .with_response_body(b"fruit"),
    );
    assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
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
fn response_mime_clear_is_sticky_and_disables_phase_four_body_processing() {
    let prefix = concat!(
        "SecRuleEngine On\nSecResponseBodyAccess On\n",
        "SecResponseBodyMimeType application/json\n",
        "SecResponseBodyMimeTypesClear\n",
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
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
    }
}

#[test]
fn response_status_and_borrowed_body_are_operands_in_their_gated_phases() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecResponseBodyAccess On\n",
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

#[test]
fn late_attached_response_is_consumed_by_response_phases_and_can_move_between_scoped_threads() {
    use modsec::{Header, ResponseAttachmentError};

    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecResponseBodyAccess On\n",
            "SecRule RESPONSE_BODY \"@streq late-payload\" \"id:7001,phase:4,deny,status:474\"\n",
            "SecRule RESPONSE_STATUS \"@streq 203\" \"id:7002,phase:5,deny,status:475\"\n",
        ))
        .unwrap();
    let request = Request::new("GET");
    let body = b"late-payload";
    let headers = [Header {
        name: b"X-Trace",
        value: b"borrowed",
    }];
    let mut tx = rules.transaction(request);
    tx.process_request_headers().unwrap();
    tx.attach_response_headers(&headers).unwrap();
    assert_eq!(tx.response_headers().unwrap().as_ptr(), headers.as_ptr());
    tx.attach_response_status(203).unwrap();
    tx.process_response_headers().unwrap();
    tx.attach_response_body(body).unwrap();
    assert_eq!(tx.response_body().unwrap().as_ptr(), body.as_ptr());

    // Move the already-populated transaction into a scoped thread. The borrowed
    // response slices remain alive in this enclosing scope until the join.
    std::thread::scope(|scope| {
        scope
            .spawn(move || {
                assert_eq!(
                    tx.process_response_body().unwrap(),
                    Outcome::Deny {
                        status: 474,
                        rule_id: 7001
                    }
                );
                assert_eq!(
                    tx.process_logging().unwrap(),
                    Outcome::Deny {
                        status: 475,
                        rule_id: 7002
                    }
                );
                assert_eq!(
                    tx.attach_response_body(body),
                    Err(ResponseAttachmentError::PhaseAlreadyProcessed)
                );
            })
            .join()
            .unwrap();
    });
}

#[test]
fn borrowed_response_body_is_hidden_before_phase_four_and_after_ineligible_phase_four() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecResponseBodyAccess On\n",
            "SecRule RESPONSE_BODY \"@streq fruit\" \"id:720,phase:1,deny,status:420\"\n",
            "SecRule RESPONSE_BODY \"@streq fruit\" \"id:721,phase:3,deny,status:421\"\n",
            "SecRule RESPONSE_BODY \"@streq fruit\" \"id:722,phase:4,deny,status:422\"\n",
            "SecRule RESPONSE_BODY \"@streq fruit\" \"id:723,phase:5,deny,status:423\"\n",
        ))
        .unwrap();
    let headers = [modsec::Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let body = b"fruit";
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_response_headers(&headers)
            .with_response_body(body),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_response_body().unwrap(),
        Outcome::Deny {
            status: 422,
            rule_id: 722
        }
    );
    assert_eq!(
        tx.process_logging().unwrap(),
        Outcome::Deny {
            status: 423,
            rule_id: 723
        }
    );

    let disabled = Engine
        .load(concat!(
            "SecRuleEngine On\nSecResponseBodyAccess Off\n",
            "SecRule RESPONSE_BODY \"@streq fruit\" \"id:724,phase:5,deny,status:424\"\n",
        ))
        .unwrap();
    let mut tx = disabled.transaction(Request::new("GET").with_response_body(body));
    assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
}

#[test]
fn configured_body_access_off_suppresses_inspection_but_limit_rejects() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRequestBodyAccess Off\n",
            "SecRequestBodyLimit 1\n",
            "SecRequestBodyLimitAction Reject\n",
        ))
        .unwrap();
    let body = b"oversized";
    let mut tx = rules.transaction(Request::new("POST").with_request_body(body));
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::RequestBodyRejected { status: 403 }
    );
    let decision = tx.request_body_decision().unwrap();
    assert_eq!(decision.original_body(), body);
    assert!(decision.inspected_body().is_empty());
    assert!(!decision.inspection_enabled());
    assert!(decision.exceeds_limit());
    assert!(decision.inbound_data_error());
    assert!(decision.rejected());
}

#[test]
fn configured_zero_and_exact_limits_are_unbounded_and_inclusive() {
    for (limit, body, over) in [
        ("0", b"long".as_slice(), false),
        ("3", b"abc", false),
        ("3", b"abcd", true),
    ] {
        let config = format!(
            "SecRuleEngine On\nSecRequestBodyLimit {limit}\nSecRequestBodyLimitAction ProcessPartial\n"
        );
        let rules = Engine.load(&config).unwrap();
        let mut tx = rules.transaction(Request::new("POST").with_request_body(body));
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        let decision = tx.request_body_decision().unwrap();
        assert_eq!(decision.exceeds_limit(), over);
        assert_eq!(decision.inbound_data_error(), over);
        assert_eq!(
            decision.inspected_body(),
            if over { b"abc".as_slice() } else { body }
        );
    }
}

#[test]
fn detection_only_reject_policy_records_error_without_host_rejection() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine DetectionOnly\n",
            "SecRequestBodyLimit 2\n",
            "SecRequestBodyLimitAction Reject\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST").with_request_body(b"abc"));
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    let decision = tx.request_body_decision().unwrap();
    assert!(decision.exceeds_limit());
    assert!(decision.inbound_data_error());
    assert!(!decision.rejected());
    assert!(decision.inspected_body().is_empty());
}

#[test]
fn invalid_request_body_configuration_is_rejected_during_load() {
    for config in [
        "SecRequestBodyAccess Maybe\n",
        "SecRequestBodyLimit nope\n",
        "SecRequestBodyLimitAction Ignore\n",
    ] {
        assert!(Engine.load(config).is_err(), "accepted {config:?}");
    }
}

#[test]
fn phase_two_rules_can_match_the_inspected_plain_request_body() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRequestBodyLimit 6\nSecRequestBodyLimitAction ProcessPartial\nSecRule REQUEST_BODY \"@contains needle\" \"id:9991,phase:2,deny,status:418\"\n")
        .unwrap();
    let body = b"needle-hidden";
    let mut tx = rules.transaction(Request::new("POST").with_request_body(body));
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 9991
        }
    );
    let mut tx = rules.transaction(Request::new("POST").with_request_body(b"xxxxxxneedle"));
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
}

#[test]
fn response_process_partial_retains_only_the_inspected_prefix_for_logging() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecResponseBodyAccess On\n",
            "SecResponseBodyLimit 5\nSecResponseBodyLimitAction ProcessPartial\n",
            "SecRule RESPONSE_BODY ",
            "\"@streq apple\" ",
            "\"id:729,phase:5,deny,status:429\"\n",
        ))
        .unwrap();
    let body = b"apple-pie";
    let headers = [modsec::Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_response_headers(&headers)
            .with_response_body(body),
    );
    assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_logging().unwrap(),
        Outcome::Deny {
            status: 429,
            rule_id: 729
        }
    );
    assert_eq!(tx.response_body().unwrap(), body);
}
