use modsec::{Argument, Engine, Header, LoadErrorKind, Outcome, Request};

#[test]
fn multipart_line_ending_flags_are_rule_visible_and_transaction_local() {
    let rules = Engine.load("SecRuleEngine On\nSecRule MULTIPART_LF_LINE \"@streq 1\" \"id:319601,phase:2,pass,nolog,setvar:TX.lf=%{MATCHED_VAR}\"\nSecRule MULTIPART_CRLF_LF_LINES \"@streq 1\" \"id:319602,phase:2,pass,nolog,setvar:TX.mixed=%{MATCHED_VAR}\"\nSecRule MULTIPART_STRICT_ERROR \"@streq 1\" \"id:319603,phase:2,pass,nolog,setvar:TX.strict=%{MATCHED_VAR}\"\nSecRule MULTIPART_STRICT_ERROR \"@streq 0\" \"id:319604,phase:2,pass,nolog,setvar:TX.strict=%{MATCHED_VAR}\"\n").unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=b",
    }];
    for (body, lf, mixed) in [
        (
            &b"--b\r\nContent-Disposition: form-data; name=\"x\"\r\n\r\nx\r\n--b--\r\n"[..],
            None,
            None,
        ),
        (
            &b"--b\nContent-Disposition: form-data; name=\"x\"\n\nx\n--b--\n"[..],
            Some(b"1".as_slice()),
            None,
        ),
        (
            &b"--b\r\nContent-Disposition: form-data; name=\"x\"\n\nx\n--b--\r\n"[..],
            Some(b"1".as_slice()),
            Some(b"1".as_slice()),
        ),
    ] {
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/")
                .with_headers(&headers)
                .with_request_body(body),
        );
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        assert_eq!(
            tx.readback(b"TX:lf")
                .unwrap()
                .unwrap_or_default()
                .first()
                .map(|v| v.bytes.as_ref()),
            lf
        );
        assert_eq!(
            tx.readback(b"TX:mixed")
                .unwrap()
                .unwrap_or_default()
                .first()
                .map(|v| v.bytes.as_ref()),
            mixed
        );
        assert_eq!(
            tx.readback(b"TX:strict")
                .unwrap()
                .unwrap_or_default()
                .first()
                .map(|v| v.bytes.as_ref()),
            Some(if lf.is_some() {
                b"1".as_slice()
            } else {
                b"0".as_slice()
            })
        );
    }
}

#[test]
fn unqualified_argument_selectors_preserve_member_identity() {
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS \"@streq apple\" \"id:220001,phase:1,pass,nolog,setvar:TX.arg=%{MATCHED_VAR_NAME}\"\nSecRule TX:arg \"@streq ARGS:fruit\" \"id:220002,phase:1,deny,status:403\"\nSecRule ARGS_NAMES \"@streq fruit\" \"id:220003,phase:1,pass,nolog,setvar:TX.arg_name=%{MATCHED_VAR_NAME}\"\nSecRule TX:arg_name \"@streq ARGS_NAMES:fruit\" \"id:220004,phase:1,deny,status:403\"\nSecRule ARGS:fruit \"@streq apple\" \"id:220005,phase:1,pass,nolog,setvar:TX.keyed=%{MATCHED_VAR_NAME}\"\nSecRule TX:keyed \"@streq ARGS:fruit\" \"id:220006,phase:1,deny,status:403\"\n").unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?fruit=apple"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 220002
        }
    );
}

#[test]
fn ordinary_argument_match_names_keep_member_keys_across_sources_and_phases() {
    let rules = Engine.load("SecRuleEngine On\nSecParseXmlIntoArgs OnlyArgs\nSecAction \"id:220010,phase:1,pass,nolog,ctl:requestBodyProcessor=XML\"\nSecRule ARGS \"@streq apple\" \"id:220011,phase:2,pass,nolog,setvar:TX.arg2=%{MATCHED_VAR_NAME}\"\nSecRule ARGS_NAMES \"@streq xml.root.fruit\" \"id:220012,phase:2,pass,nolog,setvar:TX.name2=%{MATCHED_VAR_NAME}\"\nSecRule ARGS \"@streq apple\" \"id:220013,phase:3,pass,nolog,setvar:TX.arg3=%{MATCHED_VAR_NAME}\"\nSecRule ARGS_NAMES \"@streq xml.root.fruit\" \"id:220014,phase:3,pass,nolog,setvar:TX.name3=%{MATCHED_VAR_NAME}\"\nSecRule ARGS \"@streq apple\" \"id:220015,phase:5,pass,nolog,setvar:TX.arg5=%{MATCHED_VAR_NAME}\"\nSecRule ARGS_NAMES \"@streq xml.root.fruit\" \"id:220016,phase:5,pass,nolog,setvar:TX.name5=%{MATCHED_VAR_NAME}\"\nSecRule ARGS:xml.root.fruit \"@streq apple\" \"id:220017,phase:5,pass,nolog,setvar:TX.keyed=%{MATCHED_VAR_NAME}\"\n").unwrap();
    for body in [
        &b"<root><fruit>apple</fruit></root>"[..],
        &b"<root><fruit>pear</fruit></root>"[..],
    ] {
        let mut tx =
            rules.transaction(Request::with_uri(b"POST", b"/fruit").with_request_body(body));
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        tx.process_response_headers().unwrap();
        tx.process_response_body().unwrap();
        tx.process_logging().unwrap();
        let expected = if body.windows(5).any(|window| window == b"apple") {
            Some(b"ARGS:xml.root.fruit".as_slice())
        } else {
            None
        };
        for key in [
            b"TX:arg2".as_slice(),
            b"TX:name2",
            b"TX:arg3",
            b"TX:name3",
            b"TX:arg5",
            b"TX:name5",
            b"TX:keyed",
        ] {
            let values = tx.readback(key).unwrap().unwrap_or_default();
            let expected = if key.starts_with(b"TX:name") {
                Some(&b"ARGS_NAMES:xml.root.fruit"[..])
            } else {
                expected
            };
            assert_eq!(
                values.first().map(|value| value.bytes.as_ref()),
                expected,
                "{key:?} body={body:?}"
            );
        }
    }
}

#[test]
fn ordinary_args_identity_is_also_keyed_for_query_and_form_sources() {
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS \"@streq apple\" \"id:220020,phase:1,pass,nolog,setvar:TX.value=%{MATCHED_VAR_NAME}\"\nSecRule ARGS_NAMES \"@streq fruit\" \"id:220021,phase:1,pass,nolog,setvar:TX.name=%{MATCHED_VAR_NAME}\"\nSecRule ARGS \"@streq apple\" \"id:220022,phase:2,pass,nolog,setvar:TX.form_value=%{MATCHED_VAR_NAME}\"\n").unwrap();
    let mut query = rules.transaction(Request::with_uri(b"GET", b"/?fruit=apple"));
    query.process_request_headers().unwrap();
    assert_eq!(
        query.readback(b"TX:value").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"ARGS:fruit"
    );
    assert_eq!(
        query.readback(b"TX:name").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"ARGS_NAMES:fruit"
    );

    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut form = rules.transaction(
        Request::with_uri(b"POST", b"/")
            .with_headers(&headers)
            .with_request_body(b"fruit=apple"),
    );
    form.process_request_headers().unwrap();
    form.process_request_body().unwrap();
    assert_eq!(
        form.readback(b"TX:form_value").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"ARGS:fruit"
    );
}

#[test]
fn request_fields_borrow_bytes_and_preserve_duplicates() {
    let uri = b"/p%2Fq?x=1&x=2";
    let headers = [
        Header {
            name: b"X-A",
            value: b"\xff",
        },
        Header {
            name: b"X-A",
            value: b"two",
        },
    ];
    let args = [
        Argument {
            name: b"x",
            value: b"1",
        },
        Argument {
            name: b"x",
            value: b"2",
        },
    ];
    let request = Request::with_uri(b"GET", uri)
        .with_headers(&headers)
        .with_arguments(&args);
    assert_eq!(request.uri(), &uri[..]);
    assert_eq!(request.uri_path(), Some(&b"/p%2Fq"[..]));
    assert_eq!(request.uri_query(), Some(&b"x=1&x=2"[..]));
    assert_eq!(request.headers(), &headers);
    assert_eq!(request.arguments(), &args);
}

#[test]
fn keyed_argument_name_targets_select_names_from_query_and_form() {
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_GET_NAMES:color \"@streq color\" \"id:209970,phase:1,deny,status:403\"\nSecRule ARGS_POST_NAMES:fruit \"@streq fruit\" \"id:209971,phase:2,deny,status:403\"\n").unwrap();
    let mut query = rules.transaction(Request::with_uri(b"GET", b"/?color=blue&color=red"));
    assert_eq!(
        query.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209970
        }
    );

    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut form = rules.transaction(
        Request::with_uri(b"POST", b"/")
            .with_headers(&headers)
            .with_request_body(b"fruit=pear&fruit=apple"),
    );
    assert_eq!(form.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        form.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209971
        }
    );
}

#[test]
fn bare_query_and_form_name_targets_keep_field_identity() {
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_GET_NAMES \"@streq fruit\" \"id:209980,phase:1,pass,nolog,setvar:TX.get=%{MATCHED_VAR_NAME}\"\nSecRule TX:get \"@streq ARGS_GET_NAMES:fruit\" \"id:209981,phase:1,pass,nolog,setvar:TX.get_seen=yes\"\nSecRule ARGS_POST_NAMES \"@streq fruit\" \"id:209982,phase:2,pass,nolog,setvar:TX.post=%{MATCHED_VAR_NAME}\"\nSecRule TX:post \"@streq ARGS_POST_NAMES:fruit\" \"id:209983,phase:2,deny,status:403\"\n").unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/?fruit=pear")
            .with_headers(&headers)
            .with_request_body(b"fruit=apple"),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.readback(b"TX:get").unwrap().unwrap()[0].bytes.as_ref(),
        b"ARGS_GET_NAMES:fruit"
    );
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209983
        }
    );
}

#[test]
fn lowercase_on_bare_query_name_keeps_original_name_identity() {
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_GET_NAMES \"@streq kumquat\" \"id:209984,phase:1,pass,log,t:lowercase,msg:'name',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR};%{TX.name}',setvar:TX.name=%{MATCHED_VAR_NAME}\"\nSecRule TX:name \"@streq ARGS_GET_NAMES:Kumquat\" \"id:209985,phase:1,deny,status:403\"\n").unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?Kumquat=KUMQUAT"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209985
        }
    );
    assert_eq!(
        tx.readback(b"TX:name").unwrap().unwrap()[0].bytes.as_ref(),
        b"ARGS_GET_NAMES:Kumquat"
    );
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("ARGS_GET_NAMES:Kumquat=kumquat;ARGS_GET_NAMES:Kumquat")
    );
}

#[test]
fn lowercase_equal_bare_names_retain_last_identity_for_logdata_and_later_tx() {
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_GET_NAMES \"@streq kumquat\" \"id:209986,phase:1,pass,log,t:lowercase,msg:'fruit',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:TX.name=%{MATCHED_VAR_NAME}\"\nSecRule TX:name \"@streq ARGS_GET_NAMES:KUMQUAT\" \"id:209987,phase:1,deny,status:403\"\n").unwrap();
    let mut tx = rules.transaction(Request::with_uri(
        b"GET",
        b"/?Kumquat=KUMQUAT&KUMQUAT=KUMQUAT",
    ));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209987
        }
    );
    assert_eq!(
        tx.readback(b"TX:name").unwrap().unwrap()[0].bytes.as_ref(),
        b"ARGS_GET_NAMES:KUMQUAT"
    );
    let messages = tx.messages();
    assert!(
        messages.iter().any(|message| {
            message.logdata.as_deref() == Some("ARGS_GET_NAMES:KUMQUAT=kumquat")
        })
    );
}

#[test]
fn keyed_argument_name_target_omission_and_invalid_selector_controls() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule ARGS_GET_NAMES:color \"@streq color\" \"id:209972,phase:1,deny,status:403\"\n")
        .unwrap();
    // Explicit borrowed query arguments exercise the same public transaction path
    // without relying on URI parsing to manufacture the view.
    let query = [
        Argument {
            name: b"other",
            value: b"color",
        },
        Argument {
            name: b"color",
            value: b"blue",
        },
        Argument {
            name: b"color",
            value: b"red",
        },
    ];
    let mut tx = rules
        .transaction(Request::with_uri(b"GET", b"/").with_argument_sources(Some(&query), None));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209972,
        }
    );

    let absent: [Argument<'_>; 0] = [];
    let mut omitted = rules
        .transaction(Request::with_uri(b"GET", b"/").with_argument_sources(Some(&absent), None));
    assert_eq!(
        omitted.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert!(Engine
        .load("SecRuleEngine On\nSecRule ARGS_GET_NAMES: \"@streq color\" \"id:209973,phase:1,deny,status:403\"\n")
        .is_err());
}

#[test]
fn body_processor_default_is_urlencoded_only_and_transaction_local() {
    let rules = modsec::Engine
        .load("SecRuleEngine On\nSecRule ARGS:fruit \"@streq pear\" \"id:209901,phase:2,deny,status:403\"\n")
        .unwrap();
    let form_headers = [Header {
        name: b"Content-Type",
        value: b"Application/X-Www-Form-Urlencoded; charset=utf-8",
    }];
    let json_headers = [Header {
        name: b"content-type",
        value: b"application/json",
    }];
    let form = rules.transaction(Request::new("POST").with_headers(&form_headers));
    let json = rules.transaction(Request::new("POST").with_headers(&json_headers));
    assert_eq!(form.request_body_processor(), "URLENCODED");
    assert_eq!(json.request_body_processor(), "");
}

#[test]
fn uri_query_survives_phase_one_into_combined_form_arguments() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS_GET:fruit \"@streq query\" \"id:209903,phase:1,pass,nolog\"\n",
            "SecRule ARGS_POST:color \"@streq green\" \"id:209904,phase:2,pass,nolog\"\n",
            "SecRule ARGS \"@contains query\" \"id:209905,phase:2,deny,status:403\"\n",
            "SecRule ARGS:color \"@streq green\" \"id:209906,phase:2,deny,status:403\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    for _ in 0..2 {
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/?fruit=query&keep=query")
                .with_headers(&headers)
                .with_request_body(b"color=green"),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id: 209905
            }
        );
    }
    let mut omitted = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"color=form"),
    );
    omitted.process_request_headers().unwrap();
    // The original omitted-query expectation used `ARGS "@contains query"` and
    // expected a deny. That premise is invalid: no source contains `query` here.
    // Keep the exact control input (`color=form`) and assert ordinary ARGS does
    // not invent the absent URI argument.
    assert_eq!(omitted.process_request_body().unwrap(), Outcome::Continue);

    let host_query = [Argument {
        name: b"fruit",
        value: b"host",
    }];
    let override_rules = Engine
        .load("SecRuleEngine On\nSecRule ARGS \"@contains host\" \"id:209907,phase:2,deny,status:403\"\n")
        .unwrap();
    let mut overridden = override_rules.transaction(
        Request::with_uri(b"POST", b"/?fruit=query")
            .with_headers(&headers)
            .with_argument_sources(Some(&host_query), None)
            .with_request_body(b"fruit=form"),
    );
    overridden.process_request_headers().unwrap();
    assert_eq!(
        overridden.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209907
        }
    );
}

#[test]
fn uri_query_is_retained_by_phase_two_without_body_arguments() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS_GET:fruit \"@streq pear\" \"id:209920,phase:1,pass,nolog\"\n",
            "SecRule ARGS:fruit \"@streq pear\" \"id:209921,phase:2,deny,status:403\"\n",
        ))
        .unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/labels?fruit=pear"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id: 209921,
            }
        );
    }
    let mut empty = rules.transaction(Request::new("GET"));
    assert_eq!(empty.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(empty.process_request_body().unwrap(), Outcome::Continue);
}

#[test]
fn uri_query_remains_visible_in_response_phases_after_form_processing() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS_GET:color \"@streq amberf\" \"id:209908,phase:3,deny,status:416\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    for _ in 0..2 {
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/?color=amberf")
                .with_headers(&headers)
                .with_request_body(b"color=neutral"),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_response_headers().unwrap(),
            Outcome::Deny {
                status: 416,
                rule_id: 209908
            }
        );
    }
}

#[test]
fn multipart_text_fields_are_parsed_in_phase_two_and_exposed_as_args() {
    let rules = modsec::Engine.load(
        "SecRuleEngine On\nSecRule ARGS:fruit \"@streq pear\" \"id:209902,phase:2,deny,status:403\"\n",
    ).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=\"fruit-boundary\"",
    }];
    let body = b"--fruit-boundary\r\nContent-Disposition: form-data; name=\"fruit\"\r\nX-Color: yellow\r\nX-Color: \xff\r\n\r\npear\r\n--fruit-boundary\r\nContent-Disposition: form-data; name=\"color\"\r\n\r\ngreen\r\n--fruit-boundary--\r\n";
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    assert_eq!(tx.request_body_processor(), "MULTIPART");
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 403,
            rule_id: 209902
        }
    );
    let fields = tx.request_body_arguments().unwrap();
    assert_eq!(fields.len(), 2);
    assert_eq!(fields[0].value.as_bytes(), b"pear");
    assert_eq!(
        tx.request_body_argument_part_headers(0),
        Some(
            b"Content-Disposition: form-data; name=\"fruit\"\r\nX-Color: yellow\r\nX-Color: \xff"
                .as_slice()
        )
    );
    assert_eq!(
        tx.request_body_argument_part_headers(1),
        Some(b"Content-Disposition: form-data; name=\"color\"".as_slice())
    );
    assert!(matches!(
        fields[0].value,
        modsec::ArgumentBytes::Borrowed(_)
    ));
}

#[test]
fn multipart_file_sizes_keep_label_occurrence_and_zero_distinct_from_absent() {
    let rules = Engine.load("SecRuleEngine On\nSecRule FILES_SIZES:fruit \"@eq 4\" \"id:209950,phase:2,deny,status:403\"\n").unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=fruit",
    }];
    let body = b"--fruit\r\nContent-Disposition: form-data; name=\"fruit\"; filename=\"a.txt\"\r\nContent-Type: text/plain\r\n\r\napple\r\n--fruit\r\nContent-Disposition: form-data; name=\"fruit\"; filename=\"b.txt\"\r\nContent-Type: text/plain\r\n\r\npear\r\n--fruit\r\nContent-Disposition: form-data; name=\"empty\"; filename=\"c.txt\"\r\nContent-Type: text/plain\r\n\r\n\r\n--fruit--\r\n";
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209950
        }
    );
    let bare_rules = Engine.load("SecRuleEngine On\nSecRule FILES_SIZES \"@eq 5\" \"id:209952,phase:2,deny,status:403\"\n").unwrap();
    let mut bare = bare_rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    bare.process_request_headers().unwrap();
    assert_eq!(
        bare.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209952
        }
    );
    let zero_rules = Engine.load("SecRuleEngine On\nSecRule FILES_SIZES:empty \"@eq 0\" \"id:209951,phase:2,deny,status:403\"\n").unwrap();
    let zero_body = b"--fruit\r\nContent-Disposition: form-data; name=\"empty\"; filename=\"c.txt\"\r\nContent-Type: text/plain\r\n\r\n\r\n--fruit--\r\n";
    let mut zero = zero_rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(zero_body),
    );
    zero.process_request_headers().unwrap();
    assert_eq!(
        zero.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209951
        }
    );
    let mut absent = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"--fruit--\r\n"),
    );
    absent.process_request_headers().unwrap();
    assert_eq!(absent.process_request_body().unwrap(), Outcome::Continue);
}

#[test]
fn multipart_quoted_boundary_sets_supported_strict_error_fact() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule MULTIPART_STRICT_ERROR \"@streq 1\" \"id:209950,phase:2,deny,status:403\"\n",
        "SecRule MULTIPART_BOUNDARY_QUOTED \"@streq 1\" \"id:209951,phase:2,deny,status:403\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=\"b\"",
    }];
    let body = b"--b\r\nContent-Disposition: form-data; name=\"fruit\"\r\n\r\napple\r\n--b--\r\n";
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209950
        }
    );
}

#[test]
fn multipart_whitespace_before_boundary_sets_strict_error_not_quoted_fact() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule MULTIPART_BOUNDARY_WHITESPACE \"@streq 1\" \"id:209955,phase:2,deny,status:403\"\n",
            "SecRule MULTIPART_STRICT_ERROR \"@streq 1\" \"id:209954,phase:2,deny,status:403\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary= 0000",
    }];
    let body = b"--0000\r\nContent-Disposition: form-data; name=\"x\"\r\n\r\ny\r\n--0000--\r\n";
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209955
        }
    );
    let mut quoted = rules.transaction(
        Request::new("POST")
            .with_headers(&[Header {
                name: b"Content-Type",
                value: b"multipart/form-data; boundary=0000",
            }])
            .with_request_body(body),
    );
    quoted.process_request_headers().unwrap();
    assert_eq!(quoted.process_request_body().unwrap(), Outcome::Continue);

    let mut quoted_boundary = rules.transaction(
        Request::new("POST")
            .with_headers(&[Header {
                name: b"Content-Type",
                value: b"multipart/form-data; boundary=\"0000\"",
            }])
            .with_request_body(body),
    );
    quoted_boundary.process_request_headers().unwrap();
    assert_eq!(
        quoted_boundary.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209954
        }
    );
}

#[test]
fn multipart_invalid_quoting_is_independent_of_strict_error_and_boundary_quoting() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule MULTIPART_INVALID_QUOTING \"@streq 1\" \"id:209960,phase:2,deny,status:403\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=b",
    }];
    let invalid = b"--b\r\nContent-Disposition: form-data; name=\"f\"; filename=\"bad\"name\"\r\n\r\nx\r\n--b--\r\n";
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(invalid),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209960
        }
    );

    let valid =
        b"--b\r\nContent-Disposition: form-data; name=\"f\"; filename=\"ok\"\r\n\r\nx\r\n--b--\r\n";
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(valid),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
}

#[test]
fn multipart_single_quote_filename_does_not_panic_and_sets_invalid_quoting() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule MULTIPART_INVALID_QUOTING \"@streq 1\" \"id:209961,phase:2,deny,status:403\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=b",
    }];
    let body =
        b"--b\r\nContent-Disposition: form-data; name=\"f\"; filename=\"\r\n\r\nx\r\n--b--\r\n";
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209961
        }
    );
}

#[test]
fn multipart_status_is_derived_per_transaction_and_malformed_body_completes() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule MULTIPART_STRICT_ERROR \"@streq 0\" \"id:209952,phase:2,deny,status:403\"\n",
        ))
        .unwrap();
    let unquoted_headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=b",
    }];
    let quoted_headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=\"b\"",
    }];
    let body = b"--b\r\nContent-Disposition: form-data; name=\"fruit\"\r\n\r\napple\r\n--b--\r\n";

    let mut plain = rules.transaction(
        Request::new("POST")
            .with_headers(&unquoted_headers)
            .with_request_body(body),
    );
    plain.process_request_headers().unwrap();
    assert_eq!(
        plain.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209952
        }
    );

    let mut quoted = rules.transaction(
        Request::new("POST")
            .with_headers(&quoted_headers)
            .with_request_body(body),
    );
    quoted.process_request_headers().unwrap();
    assert_eq!(quoted.process_request_body().unwrap(), Outcome::Continue);

    let mut malformed = rules.transaction(
        Request::new("POST")
            .with_headers(&unquoted_headers)
            .with_request_body(b"not multipart"),
    );
    malformed.process_request_headers().unwrap();
    assert_eq!(
        malformed.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209952
        }
    );
}

#[test]
fn multipart_field_limit_keeps_first_field_and_completes_phase_two() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS:first \"@streq yes\" \"id:220031,phase:2,deny,status:403\"\n",
        ))
        .unwrap();
    for boundary in [
        b"multipart/form-data; boundary=b".as_slice(),
        b"multipart/form-data; boundary=\"b\"",
    ] {
        let headers = [Header {
            name: b"Content-Type",
            value: boundary,
        }];
        for count in [1, 10_000, 10_001] {
            let mut body = String::from(
                "--b\r\nContent-Disposition: form-data; name=\"first\"\r\n\r\nyes\r\n",
            );
            for _ in 1..count {
                body.push_str(
                    "--b\r\nContent-Disposition: form-data; name=\"other\"\r\n\r\nordinary\r\n",
                );
            }
            body.push_str("--b--\r\n");
            let mut tx = rules.transaction(
                Request::new("POST")
                    .with_headers(&headers)
                    .with_request_body(body.as_bytes()),
            );
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.process_request_body().unwrap(),
                Outcome::Deny {
                    status: 403,
                    rule_id: 220031
                },
                "count={count}, boundary={boundary:?}"
            );
            let fields = tx.readback(b"ARGS:first").unwrap().unwrap();
            assert_eq!(fields.len(), 1);
            assert_eq!(fields[0].bytes.as_ref(), b"yes");
        }
    }
}

#[test]
fn unmatched_boundary_defaults_to_zero_for_ordinary_requests_and_isolation_holds() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule MULTIPART_UNMATCHED_BOUNDARY \"@eq 0\" \"id:209954,phase:2,deny,status:403\"\n",
        ))
        .unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("POST"));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id: 209954,
            }
        );
    }
    let mut control = rules.transaction(Request::new("POST"));
    control.process_request_headers().unwrap();
    assert_eq!(
        control.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209954
        }
    );
}

#[test]
fn repeated_benign_text_fields_are_available_to_keyed_multipart_rule() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule &MULTIPART_PART_HEADERS:fruit \"@eq 4\" \"id:209955,phase:2,deny,status:403\"\n")
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=b",
    }];
    let body = b"--b\r\nContent-Disposition: form-data; name=\"fruit\"\r\nX-Label: first\r\n\r\napple\r\n--b\r\nContent-Disposition: form-data; name=\"fruit\"\r\nX-Label: second\r\n\r\npear\r\n--b--\r\n";
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209955,
        }
    );
}

#[test]
fn multipart_status_is_retained_for_later_phase_rules() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule MULTIPART_STRICT_ERROR \"@streq 1\" \"id:209953,phase:3,deny,status:403\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=\"b\"",
    }];
    let body = b"--b\r\nContent-Disposition: form-data; name=\"fruit\"\r\n\r\napple\r\n--b--\r\n";
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209953,
        }
    );
}

#[test]
fn files_combined_size_counts_only_uploaded_file_payload_bytes_per_transaction() {
    let rules = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule FILES_COMBINED_SIZE \"@eq 70\" \"id:209940,phase:2,deny,status:403\"\n"
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=b",
    }];
    // The uploaded payloads match the benign v3.0.17
    // variable-FILES_COMBINED_SIZE regression case (33 + 37 bytes).
    let body = b"--b\r\nContent-Disposition: form-data; name=\"file\"; filename=\"ordinary.txt\"\r\nContent-Type: text/plain\r\n\r\nThis is a very small test file..\r\n--b\r\nContent-Disposition: form-data; name=\"file\"; filename=\"ordinary.txt\"\r\nContent-Type: text/plain\r\n\r\nThis is another very small test file..\r\n--b--\r\n";
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 403,
            rule_id: 209940
        }
    );

    let text_body =
        b"--b\r\nContent-Disposition: form-data; name=\"field\"\r\n\r\nabc\r\n--b--\r\n";
    let mut next = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(text_body),
    );
    next.process_request_headers().unwrap();
    assert_eq!(
        next.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );

    let mut malformed = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"not multipart"),
    );
    malformed.process_request_headers().unwrap();
    assert_eq!(
        malformed.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
}

#[test]
fn multipart_header_keyed_counts_are_evaluated_by_public_rules() {
    let rules = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule &MULTIPART_PART_HEADERS:a \"@eq 2\" \"id:209920,phase:2,deny,status:403\"\n"
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=b",
    }];
    let body = b"--b\r\nContent-Disposition: form-data; name=\"a\"\r\nX-Color: red\r\nX-Color: blue\r\n\r\none\r\n--b\r\nContent-Disposition: form-data; name=\"b\"\r\nX-Other: green\r\n\r\ntwo\r\n--b--\r\n";
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 403,
            rule_id: 209920
        }
    );

    let missing_rules = modsec::Engine.load(
        "SecRuleEngine On\nSecRule &MULTIPART_PART_HEADERS:missing \"@eq 0\" \"id:209921,phase:2,deny,status:403\"\n"
    ).unwrap();
    let mut missing = missing_rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    missing.process_request_headers().unwrap();
    assert_eq!(
        missing.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 403,
            rule_id: 209921
        }
    );
    assert!(
        modsec::Engine
            .load(
                "SecRule &MULTIPART_PART_HEADERS: \"@eq 0\" \"id:209922,phase:2,deny,status:403\"\n"
            )
            .is_err()
    );
}

#[test]
fn multipart_keyed_count_includes_disposition_and_all_distinct_header_names() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule &MULTIPART_PART_HEADERS:plum \"@eq 3\" \"id:209931,phase:2,deny,status:403\"\n")
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=b",
    }];
    let body = b"--b\r\nContent-Disposition: form-data; name=\"plum\"\r\nX-One: one\r\nX-Two: two\r\n\r\nvalue\r\n--b--\r\n";
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209931
        }
    );
}

#[test]
fn multipart_header_keyed_count_is_absent_before_body_and_in_fresh_transactions() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule &MULTIPART_PART_HEADERS:a \"@eq 2\" \"id:209929,phase:2,deny,status:403\"\n")
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=b",
    }];
    let body = b"--b\r\nContent-Disposition: form-data; name=\"a\"\r\nX-Tag: text\r\n\r\nvalue\r\n--b--\r\n";

    let mut first = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    assert_eq!(first.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        first.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209929
        }
    );

    let mut fresh = rules.transaction(Request::new("POST").with_headers(&headers));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.process_request_body().unwrap(), Outcome::Continue);
}

#[test]
fn multipart_header_keyed_count_is_zero_for_nonmultipart_body() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule &MULTIPART_PART_HEADERS:a \"@eq 0\" \"id:209930,phase:2,deny,status:403\"\n")
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"ordinary text"),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209930
        }
    );
}

#[test]
fn multipart_part_header_selector_uses_field_key_not_raw_header_name() {
    let request_headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=b",
    }];
    let body = b"--b\r\nContent-Disposition: form-data; name=\"fruit\"\r\nX-Label: persimmon\r\nX-Note: ripe\r\nX-Label: quince\r\n\r\none\r\n--b\r\nContent-Disposition: form-data; name=\"shade\"\r\nX-Label: amber\r\n\r\ntwo\r\n--b--\r\n";
    let probe = |selector: &str, operator: &str, id: u32| {
        modsec::Engine
            .load(&format!(
                "SecRuleEngine On\nSecRule {selector} \"{operator}\" \"id:{id},phase:2,deny,status:418\"\n"
            ))
            .unwrap()
    };
    let run = |selector: &str, operator: &str, id: u32| {
        let rules = probe(selector, operator, id);
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&request_headers)
                .with_request_body(body),
        );
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap()
    };
    assert_eq!(
        run(
            "MULTIPART_PART_HEADERS:fruit",
            "@streq X-Label: persimmon",
            209923
        ),
        modsec::Outcome::Deny {
            status: 418,
            rule_id: 209923
        }
    );
    // v3.0.17's keyed selector exposes the first occurrence of a repeated header name.
    assert_ne!(
        run(
            "MULTIPART_PART_HEADERS:fruit",
            "@streq X-Label: quince",
            209924
        ),
        modsec::Outcome::Deny {
            status: 418,
            rule_id: 209924
        }
    );
    assert_eq!(
        run(
            "MULTIPART_PART_HEADERS:shade",
            "@streq X-Label: amber",
            209925
        ),
        modsec::Outcome::Deny {
            status: 418,
            rule_id: 209925
        }
    );
    assert_eq!(
        run("&MULTIPART_PART_HEADERS:fruit", "@eq 3", 209927),
        modsec::Outcome::Deny {
            status: 418,
            rule_id: 209927
        }
    );
    assert_ne!(
        run("MULTIPART_PART_HEADERS:X-Label", "@streq persimmon", 209926),
        modsec::Outcome::Deny {
            status: 418,
            rule_id: 209926
        }
    );
}

#[test]
fn multipart_part_headers_expose_native_serialized_header_lines() {
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=b",
    }];
    let body = b"--b\r\nContent-Disposition: form-data; name=\"parm1\"\r\nContent-Type: image/jpeg\r\n\r\n1\r\n--b\r\nContent-Disposition: form-data; name=\"parm2\"\r\n\r\n2\r\n--b--\r\n";
    for (selector, pattern, should_deny, id) in [
        (
            "MULTIPART_PART_HEADERS",
            "content-type:.*jpeg",
            true,
            209956,
        ),
        (
            "MULTIPART_PART_HEADERS:parm1",
            "content-type:.*jpeg",
            true,
            209957,
        ),
        (
            "MULTIPART_PART_HEADERS:parm2",
            "content-type:.*jpeg",
            false,
            209958,
        ),
    ] {
        let rules = Engine.load(&format!(
            "SecRuleEngine On\nSecRule {selector} \"@rx {pattern}\" \"id:{id},phase:2,deny,status:403,t:lowercase\"\n"
        )).unwrap();
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(body),
        );
        tx.process_request_headers().unwrap();
        let out = tx.process_request_body().unwrap();
        assert_eq!(
            matches!(out, Outcome::Deny { .. }),
            should_deny,
            "{selector}"
        );
    }
}

#[test]
fn multipart_rejects_malformed_quoted_boundary() {
    let rules = modsec::Engine.load("SecRuleEngine On\n").unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=\"fruit-boundary",
    }];
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"--fruit-boundary--\r\n"),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
}

#[test]
fn json_body_arguments_are_extracted_and_errors_are_observable() {
    let rules = modsec::Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:209900,phase:1,pass,ctl:requestBodyProcessor=JSON\"\nSecRule ARGS:json.fruit \"@streq pear\" \"id:209901,phase:2,deny,status:403\"\n")
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let body = br#"{"fruit":"pear","color":"green","count":2}"#;
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 403,
            rule_id: 209901
        }
    );
    let args = tx.request_body_arguments().unwrap();
    assert_eq!(
        args.iter()
            .map(|a| (a.name.as_bytes(), a.value.as_bytes()))
            .collect::<Vec<_>>(),
        vec![
            (b"json.fruit".as_slice(), b"pear".as_slice()),
            (b"json.color", b"green"),
            (b"json.count", b"2")
        ]
    );

    let malformed = b"{bad";
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(malformed),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert!(tx.request_body_error());
    assert!(tx.request_body_error_message().is_some());
}

#[test]
fn json_projection_keeps_query_origin_and_does_not_promote_json_to_post() {
    let uri = b"/?fruit=query&soil=earth";
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let body = br#"{"fruit":"body","color":"green"}"#;
    // Check every projection in an independent transaction: a terminating
    // match must not hide the following assertion.
    for (target, operator, matched) in [
        ("ARGS:fruit", "@streq query", true),
        ("ARGS:json.fruit", "@streq body", true),
        ("ARGS:json.color", "@streq green", true),
        ("ARGS_GET:fruit", "@streq query", true),
        ("ARGS_GET:soil", "@streq earth", true),
        ("ARGS_GET:json.fruit", "@streq body", false),
        ("ARGS_POST:fruit", "@streq body", false),
        ("ARGS_POST:json.fruit", "@streq body", false),
        ("ARGS_POST_COUNT", "@eq 0", true),
        ("ARGS_COUNT", "@eq 4", true),
        ("ARGS_GET_COUNT", "@eq 2", true),
        ("ARGS_GET:missing", "@rx .+", false),
    ] {
        let rules = modsec::Engine.load(&format!(
            "SecRuleEngine On\nSecRequestBodyAccess On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:209980,phase:1,pass,ctl:requestBodyProcessor=JSON\"\nSecRule {target} \"{operator}\" \"id:209981,phase:2,deny,status:401\"\n"
        )).unwrap();
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", uri)
                .with_headers(&headers)
                .with_request_body(body),
        );
        assert_eq!(
            tx.process_request_headers().unwrap(),
            modsec::Outcome::Continue
        );
        assert_eq!(
            tx.process_request_body().unwrap(),
            if matched {
                modsec::Outcome::Deny {
                    status: 401,
                    rule_id: 209981,
                }
            } else {
                modsec::Outcome::Continue
            },
            "{target} {operator}"
        );
    }

    // The same origins remain projected in a later phase after body parsing.
    let rules = modsec::Engine.load(concat!(
        "SecRuleEngine On\nSecRequestBodyAccess On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:209980,phase:1,pass,ctl:requestBodyProcessor=JSON\"\n",
        "SecRule ARGS:json.fruit \"@streq body\" \"id:209983,phase:5,deny,status:403\"\n",
    )).unwrap();
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", uri)
            .with_headers(&headers)
            .with_request_body(body),
    );
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        tx.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        tx.process_response_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        tx.process_response_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        tx.process_logging().unwrap(),
        modsec::Outcome::Deny {
            status: 403,
            rule_id: 209983
        }
    );

    // Query arguments are visible before body processing; an empty value is
    // still an argument, whereas a missing name has no keyed value.
    let rules = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\nSecRequestBodyAccess On\n",
            "SecRule ARGS_GET:empty \"@rx ^$\" \"id:209984,phase:1,deny,status:404\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/?empty=")
            .with_headers(&headers)
            .with_request_body(b"{}"),
    );
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Deny {
            status: 404,
            rule_id: 209984
        }
    );
}

#[test]
fn reqbody_error_rule_observes_selected_json_failure_in_phase_two() {
    let rules = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:209910,phase:1,pass,ctl:requestBodyProcessor=JSON\"\n",
            "SecRule REQBODY_ERROR \"!@eq 0\" \"id:209911,phase:2,deny,status:400\"\n",
        ))
        .unwrap();
    let mut bad = rules.transaction(Request::new("POST").with_request_body(b"abcdef"));
    bad.process_request_headers().unwrap();
    assert_eq!(
        bad.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 400,
            rule_id: 209911
        }
    );
    assert!(bad.request_body_error_message().is_some());
    let mut good =
        rules.transaction(Request::new("POST").with_request_body(br#"{"fruit":"pear"}"#));
    good.process_request_headers().unwrap();
    assert_eq!(
        good.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert!(!good.request_body_error());
    assert!(good.request_body_error_message().is_none());
}

#[test]
fn reqbody_error_stays_clear_without_accessible_body() {
    let rules = modsec::Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRequestBodyAccess Off\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:209912,phase:1,pass,ctl:requestBodyProcessor=JSON\"\n",
        "SecRule REQBODY_ERROR \"!@eq 0\" \"id:209913,phase:2,deny,status:400\"\n",
    )).unwrap();
    let mut no_body = rules.transaction(Request::new("POST"));
    assert!(!no_body.request_body_error());
    no_body.process_request_headers().unwrap();
    assert_eq!(
        no_body.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert!(!no_body.request_body_error());
    let mut disabled = rules.transaction(Request::new("POST").with_request_body(b"abcdef"));
    assert!(!disabled.request_body_error());
    disabled.process_request_headers().unwrap();
    assert_eq!(
        disabled.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert!(!disabled.request_body_error());
}

#[test]
fn json_depth_limit_directive_controls_the_request_processor() {
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let body = br#"{"fruit":"pear"}"#;
    let run = |config: &str| {
        let rules = modsec::Engine
            .load(&format!(
                "{config}SecAction \"id:209902,phase:1,pass,ctl:requestBodyProcessor=JSON\"\n"
            ))
            .unwrap();
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(body),
        );
        tx.process_request_headers().unwrap();
        let outcome = tx.process_request_body()?;
        Ok::<_, modsec::TransactionError>((outcome, tx.request_body_error()))
    };
    assert_eq!(
        run("SecRuleEngine On\nSecRequestBodyJsonDepthLimit 0\n").unwrap(),
        (modsec::Outcome::Continue, true)
    );
    assert_eq!(
        run("SecRuleEngine On\nSecRequestBodyJsonDepthLimit 4\n").unwrap(),
        (modsec::Outcome::Continue, false)
    );
    assert!(
        modsec::Engine
            .load("SecRequestBodyJsonDepthLimit nope\n")
            .is_err()
    );
}

#[test]
fn json_depth_limit_bounds_nested_object_fields() {
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let run = |limit: usize, body: &'static [u8]| {
        let rules = modsec::Engine.load(&format!(
            "SecRuleEngine On\nSecRequestBodyJsonDepthLimit {limit}\nSecAction \"id:209905,phase:1,pass,ctl:requestBodyProcessor=JSON\"\nSecRule REQBODY_ERROR \"!@eq 0\" \"id:209906,phase:2,deny,status:421\"\n"
        )).unwrap();
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(body),
        );
        tx.process_request_headers().unwrap();
        let outcome = tx.process_request_body()?;
        let args = tx.request_body_arguments().map(|args| {
            args.iter()
                .map(|a| (a.name.as_bytes().to_vec(), a.value.as_bytes().to_vec()))
                .collect::<Vec<_>>()
        });
        Ok::<_, modsec::TransactionError>((outcome, tx.request_body_error(), args))
    };
    assert_eq!(
        run(2, br#"{"grove":{"plum":"ripe"}}"#).unwrap(),
        (
            modsec::Outcome::Continue,
            false,
            Some(vec![(b"json.grove.plum".to_vec(), b"ripe".to_vec())])
        )
    );
    assert_eq!(
        run(1, br#"{"grove":{"plum":"ripe"}}"#).unwrap(),
        (
            modsec::Outcome::Deny {
                status: 421,
                rule_id: 209906
            },
            true,
            None
        )
    );
}

#[test]
fn nested_json_objects_expose_native_argument_paths_per_request() {
    let rules = modsec::Engine
        .load(
            r#"SecRuleEngine On
SecAction "id:209903,phase:1,pass,ctl:requestBodyProcessor=JSON"
SecRule ARGS:json.orchard.plum "@streq yellow" "id:209904,phase:2,deny,status:403"
SecRule REQBODY_ERROR "!@eq 0" "id:209905,phase:2,deny,status:421"
"#,
        )
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    macro_rules! make {
        ($body:expr) => {{
            let mut tx = rules.transaction(
                Request::new("POST")
                    .with_headers(&headers)
                    .with_request_body($body),
            );
            tx.process_request_headers().unwrap();
            tx
        }};
    }
    let mut tx = make!(br#"{"orchard":{"plum":"yellow","empty":""},"bare":null,"count":3}"#);
    assert_eq!(
        tx.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 403,
            rule_id: 209904
        }
    );
    let args = tx.request_body_arguments().unwrap();
    assert_eq!(
        args.iter()
            .map(|a| (a.name.as_bytes(), a.value.as_bytes()))
            .collect::<Vec<_>>(),
        vec![
            (b"json.orchard.plum".as_slice(), b"yellow".as_slice()),
            (b"json.orchard.empty", b""),
            (b"json.bare", b""),
            (b"json.count", b"3")
        ]
    );
    let mut independent = make!(br#"{"orchard":{"plum":"purple"}}"#);
    assert_eq!(
        independent.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        independent.request_body_arguments().unwrap()[0]
            .value
            .as_bytes(),
        b"purple"
    );
    let mut malformed = make!(br#"{"orchard":{"plum":}}"#);
    assert_eq!(
        malformed.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 421,
            rule_id: 209905
        }
    );
    assert!(malformed.request_body_error());
    assert!(malformed.request_body_error_message().is_some());
    assert!(malformed.request_body_arguments().is_none());
    let mut array = make!(br#"{"orchard":["apple",17,2.50,1e2,true,false,null,"",{"label":"pear"},["plum"]],"empty":[]}"#);
    assert_eq!(
        array.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert!(!array.request_body_error());
    let array_args = array.request_body_arguments().unwrap();
    assert_eq!(
        array_args
            .iter()
            .map(|a| (a.name.as_bytes(), a.value.as_bytes()))
            .collect::<Vec<_>>(),
        vec![
            (b"json.orchard.array_0".as_slice(), b"apple".as_slice()),
            (b"json.orchard.array_1", b"17"),
            (b"json.orchard.array_2", b"2.50"),
            (b"json.orchard.array_3", b"1e2"),
            (b"json.orchard.array_4", b"true"),
            (b"json.orchard.array_5", b"false"),
            (b"json.orchard.array_6", b""),
            (b"json.orchard.array_7", b""),
            (b"json.orchard.array_8.label", b"pear"),
            (b"json.orchard.array_9.array_0", b"plum"),
        ]
    );
    assert!(
        !array_args
            .iter()
            .any(|a| a.name.as_bytes() == b"json.empty")
    );
}

#[test]
fn root_json_array_labels_are_available_to_later_phase_rules() {
    let rules = modsec::Engine
        .load(
            r#"SecRuleEngine On
SecAction "id:998101,phase:1,pass,ctl:requestBodyProcessor=JSON"
SecRule ARGS:json.array_0.label "@streq apple" "id:998102,phase:2,deny,status:403"
"#,
        )
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(br#"[{"label":"apple"},["pear"],"plum",{"label":"lime"}]"#),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 403,
            rule_id: 998102
        }
    );
    assert_eq!(
        tx.request_body_arguments()
            .unwrap()
            .iter()
            .map(|a| (a.name.as_bytes(), a.value.as_bytes()))
            .collect::<Vec<_>>(),
        vec![
            (b"json.array_0.label".as_slice(), b"apple".as_slice()),
            (b"json.array_1.array_0", b"pear"),
            (b"json.array_2", b"plum"),
            (b"json.array_3.label", b"lime"),
        ]
    );
}

#[test]
fn phase_two_parses_and_exposes_urlencoded_body_per_transaction() {
    let rules = modsec::Engine.load("SecRuleEngine On\n").unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let body = b"x=one+two&x=%FF&empty=";
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    assert!(tx.request_body_arguments().is_none());
    tx.process_request_body().unwrap();
    let args = tx.request_body_arguments().unwrap();
    assert_eq!(args.len(), 3);
    assert_eq!(args[0].name.as_bytes(), b"x");
    assert_eq!(args[0].value.as_bytes(), b"one two");
    assert_eq!(args[1].value.as_bytes(), b"\xff");
    assert_eq!(args[2].name.as_bytes(), b"empty");
    assert_eq!(args[2].value.as_bytes(), b"");
    assert!(
        args.iter()
            .enumerate()
            .all(|(index, _)| { tx.request_body_argument_part_headers(index).is_none() })
    );

    let mut no_body = rules.transaction(Request::new("POST").with_headers(&headers));
    no_body.process_request_body().unwrap();
    assert!(no_body.request_body_arguments().is_none());
    assert!(tx.request_body_arguments().is_some());
}

#[test]
fn phase_two_urlencoded_arguments_are_visible_to_rules() {
    let rules = modsec::Engine
        .load("SecRuleEngine On\nSecRule ARGS:fruit \"@streq pear\" \"id:7210,phase:2,deny,status:403\"\n")
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"fruit=pear"),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 403,
            rule_id: 7210
        }
    );
}

#[test]
fn low_no_files_urlencoded_limit_is_transaction_local_and_prevents_phase_two_match() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRequestBodyAccess On\n",
            "SecRequestBodyLimit 100\n",
            "SecRequestBodyLimitAction Reject\n",
            "SecRequestBodyNoFilesLimit 4\n",
            "SecRule ARGS:fruit \"@streq pear\" \"id:98110,phase:2,deny,status:418\"\n",
        ))
        .unwrap();
    let headers = [
        Header {
            name: b"Content-Type",
            value: b"application/x-www-form-urlencoded",
        },
        Header {
            name: b"Content-Length",
            value: b"10",
        },
    ];
    for _ in 0..2 {
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(b"fruit=pear"),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert!(tx.messages().is_empty());
        assert!(tx.request_body_decision().unwrap().exceeds_limit());
    }
}

#[test]
fn no_files_limit_exposes_processor_error_to_phase_two_rule() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRequestBodyAccess On\n",
            "SecRequestBodyLimit 100\n",
            "SecRequestBodyNoFilesLimit 9\n",
            "SecRule REQBODY_ERROR \"@streq 1\" \"id:98111,phase:2,deny,status:409\"\n",
            "SecRule ARGS:fruit \"@streq pear\" \"id:98112,phase:2,deny,status:418\"\n",
        ))
        .unwrap();
    let headers = [
        Header {
            name: b"Content-Type",
            value: b"application/x-www-form-urlencoded",
        },
        Header {
            name: b"Content-Length",
            value: b"10",
        },
    ];
    for _ in 0..2 {
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(b"fruit=pear"),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Deny {
                status: 409,
                rule_id: 98111
            }
        );
        assert!(tx.request_body_error());
        assert_eq!(tx.messages().last().map(|m| m.rule_id), Some(98111));
    }
}

#[test]
fn compiled_body_selectors_match_only_in_body_phase_and_are_transaction_local() {
    let rules = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_BODY \"@contains fruit\" \"id:7110,phase:2,deny,status:418\"\n",
            "SecRule REQUEST_BODY_LENGTH \"@eq 0\" \"id:7111,phase:2,deny,status:419\"\n",
        ))
        .unwrap();
    let mut body = rules.transaction(Request::new("POST").with_request_body(b"fruit"));
    assert_eq!(
        body.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        body.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 418,
            rule_id: 7110
        }
    );
    let mut empty = rules.transaction(Request::new("POST").with_request_body(b""));
    assert_eq!(
        empty.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 419,
            rule_id: 7111
        }
    );
    let mut absent = rules.transaction(Request::new("POST"));
    assert_eq!(
        absent.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 419,
            rule_id: 7111
        }
    );
}

#[test]
fn request_body_length_is_empty_in_phase_one_and_matches_body_in_phase_two() {
    let rules = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_BODY_LENGTH \"@eq 0\" \"id:7115,phase:1,deny,status:430\"\n",
            "SecRule REQUEST_BODY_LENGTH \"@eq 4\" \"id:7116,phase:2,deny,status:431\"\n",
        ))
        .unwrap();
    // Native v3.0.17 publishes an empty phase-1 scalar even if the host has
    // preattached body bytes. The numeric operator still treats it as zero.
    // Keep phase-one and phase-two observations independent: phase one preempts phase two.
    let mut phase_one = rules.transaction(Request::new("POST").with_request_body(b"pear"));
    assert_eq!(
        phase_one.process_request_headers().unwrap(),
        modsec::Outcome::Deny {
            status: 430,
            rule_id: 7115,
        }
    );

    let phase_two_rules = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_BODY_LENGTH \"@eq 4\" \"id:7117,phase:2,deny,status:432\"\n",
        ))
        .unwrap();
    let mut phase_two =
        phase_two_rules.transaction(Request::new("POST").with_request_body(b"pear"));
    assert_eq!(
        phase_two.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 432,
            rule_id: 7117,
        }
    );
}

#[test]
fn request_body_length_phase_one_does_not_publish_preattached_body_length() {
    let rules = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_BODY_LENGTH \"@eq 4\" \"id:7118,phase:1,deny,status:433\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST").with_request_body(b"pear"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
}

#[test]
fn concurrent_phase_two_body_lengths_keep_outcomes_transaction_local() {
    let rules = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_BODY_LENGTH \"@eq 4\" \"id:7112,phase:2,deny,status:420\"\n",
            "SecRule REQUEST_BODY_LENGTH \"@eq 6\" \"id:7113,phase:2,deny,status:421\"\n",
        ))
        .unwrap();
    std::thread::scope(|scope| {
        let rules = &rules;
        let short = scope.spawn(move || {
            rules
                .transaction(Request::new("POST").with_request_body(b"pear"))
                .process_request_body()
                .unwrap()
        });
        let long = scope.spawn(move || {
            rules
                .transaction(Request::new("POST").with_request_body(b"papaya"))
                .process_request_body()
                .unwrap()
        });
        let other = scope.spawn(move || {
            rules
                .transaction(Request::new("POST").with_request_body(b"melon"))
                .process_request_body()
                .unwrap()
        });
        assert_eq!(
            short.join().unwrap(),
            modsec::Outcome::Deny {
                status: 420,
                rule_id: 7112
            }
        );
        assert_eq!(
            long.join().unwrap(),
            modsec::Outcome::Deny {
                status: 421,
                rule_id: 7113
            }
        );
        assert_eq!(other.join().unwrap(), modsec::Outcome::Continue);
    });
}

#[test]
fn misspelled_request_body_length_selector_is_rejected() {
    let error = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_BODY_LENGHT \"@eq 4\" \"id:7114,phase:2,deny\"\n",
        ))
        .expect_err("a misspelled selector must not be silently accepted");
    assert!(error.to_string().contains("unsupported variable"));
}

#[test]
fn phase_one_ctl_selects_urlencoded_processor_for_later_phase_two_only() {
    let rules = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7101,phase:1,pass,ctl:requestBodyProcessor=URLENCODED\"\n",
            "SecRule REQBODY_PROCESSOR \"@streq URLENCODED\" \"id:7103,phase:2,deny,status:418\"\n",
        ))
        .unwrap();
    let body = b"key=value";
    let mut first = rules.transaction(Request::new("POST").with_request_body(body));
    assert_eq!(first.request_body_processor(), "");
    first.process_request_headers().unwrap();
    assert_eq!(first.request_body_processor(), "URLENCODED");
    assert_eq!(
        first.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 418,
            rule_id: 7103
        }
    );
    assert_eq!(
        first.request_body_arguments().unwrap()[0].value.as_bytes(),
        b"value"
    );
    let argument_rule = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7120,phase:1,pass,ctl:requestBodyProcessor=URLENCODED\"\n",
            "SecRule ARGS:fruit \"@streq pear\" \"id:7121,phase:2,deny,status:422\"\n",
        ))
        .unwrap();
    let mut fruit =
        argument_rule.transaction(Request::new("POST").with_request_body(b"fruit=pear"));
    fruit.process_request_headers().unwrap();
    assert_eq!(
        fruit.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 422,
            rule_id: 7121
        }
    );

    let mut isolated = rules.transaction(Request::new("GET").with_request_body(body));
    isolated.process_request_headers().unwrap();
    assert_eq!(isolated.request_body_processor(), "");
    isolated.process_request_body().unwrap();
    assert!(isolated.request_body_arguments().is_none());
}

#[test]
fn unsupported_request_body_processor_is_a_load_error() {
    let error = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7102,phase:1,pass,ctl:requestBodyProcessor=YAML\"\n",
        ))
        .expect_err("unsupported processors must not be accepted inertly");
    assert!(
        error
            .to_string()
            .contains("unsupported request body processor")
    );
}

#[test]
fn phase_one_ctl_selects_json_processor_but_json_mime_alone_does_not() {
    let rules = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7106,phase:1,pass,ctl:requestBodyProcessor=JSON\"\n",
        ))
        .unwrap();
    let headers = [modsec::Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let body = br#"{"fruit":"pear"}"#;
    let mut selected = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    assert_eq!(selected.request_body_processor(), "");
    selected.process_request_headers().unwrap();
    assert_eq!(selected.request_body_processor(), "JSON");
    selected.process_request_body().unwrap();
    assert_eq!(
        selected.request_body_arguments().unwrap()[0]
            .value
            .as_bytes(),
        b"pear"
    );

    let mut implicit = rules.transaction(
        Request::new("GET")
            .with_headers(&headers)
            .with_request_body(b"abcdef"),
    );
    implicit.process_request_headers().unwrap();
    assert_eq!(implicit.request_body_processor(), "");
    implicit.process_request_body().unwrap();
    assert!(implicit.request_body_arguments().is_none());
}

#[test]
fn secaction_processor_control_applies_to_the_transaction() {
    let rules = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:7104,phase:1,pass,ctl:requestBodyProcessor=URLENCODED\"\n",
            "SecRule REQBODY_PROCESSOR \"@streq URLENCODED\" \"id:7105,phase:2,deny,status:419\"\n",
        ))
        .unwrap();
    let mut transaction = rules.transaction(Request::new("POST").with_request_body(b"a=b"));
    transaction.process_request_headers().unwrap();
    assert_eq!(transaction.request_body_processor(), "URLENCODED");
    assert_eq!(
        transaction.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 419,
            rule_id: 7105
        }
    );
}

#[test]
fn connection_metadata_round_trips_borrowed_and_moves_with_transaction() {
    let rules = modsec::Engine.load("SecRuleEngine On").unwrap();
    let remote = [0xff, 0, b'1'];
    let remote_port = *b"443";
    let server = *b"127.0.0.1";
    let server_port = *b"8443";
    let id = [b'i', 0, b'd'];
    let request = Request::with_uri(b"GET", b"/")
        .with_remote_addr(&remote)
        .with_remote_port(&remote_port)
        .with_server_addr(&server)
        .with_server_port(&server_port)
        .with_unique_id(&id);
    let tx = rules.transaction(request);
    assert_eq!(tx.remote_addr(), Some(remote.as_slice()));
    assert_eq!(tx.remote_addr().unwrap().as_ptr(), remote.as_ptr());
    assert_eq!(tx.remote_port(), Some(remote_port.as_slice()));
    assert_eq!(tx.server_addr(), Some(server.as_slice()));
    assert_eq!(tx.server_port(), Some(server_port.as_slice()));
    assert_eq!(tx.unique_id(), Some(id.as_slice()));
    let other = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(other.remote_addr(), None);
    assert_eq!(other.unique_id(), None);
    std::thread::scope(|scope| {
        scope
            .spawn(move || {
                assert_eq!(tx.remote_addr(), Some(&[0xff, 0, b'1'][..]));
                assert_eq!(tx.unique_id(), Some(&[b'i', 0, b'd'][..]));
            })
            .join()
            .unwrap();
    });
}

#[test]
fn request_uri_without_query_and_empty_query_are_distinct() {
    assert_eq!(Request::with_uri(b"GET", b"/path").uri_query(), None);
    assert_eq!(
        Request::with_uri(b"GET", b"/path?").uri_query(),
        Some(&b""[..])
    );
}

#[test]
fn request_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<Request<'static>>();
}

#[test]
fn query_and_form_sources_preserve_order_duplicates_and_empty_presence() {
    use modsec::{Argument, ArgumentView};
    let query = [
        Argument {
            name: b"x",
            value: b"query",
        },
        Argument {
            name: b"dup",
            value: b"q",
        },
    ];
    let form = [
        Argument {
            name: b"dup",
            value: b"f",
        },
        Argument {
            name: b"empty",
            value: b"",
        },
    ];
    let request =
        Request::with_uri(b"POST", b"/?x=query").with_argument_sources(Some(&query), Some(&form));
    assert_eq!(request.query_arguments(), Some(query.as_slice()));
    assert_eq!(request.form_arguments(), Some(form.as_slice()));
    // A flat slice cannot hold two separately borrowed sources: the legacy accessor
    // must not silently drop the form source. The source-aware view contains both.
    assert!(request.arguments().is_empty());
    assert_eq!(
        request.argument_view(),
        ArgumentView::Combined {
            query: &query,
            form: &form
        }
    );

    let empty = Request::with_uri(b"GET", b"/").with_argument_sources(Some(&[]), None);
    assert_eq!(empty.query_arguments(), Some(&[][..]));
    assert_eq!(empty.form_arguments(), None);
    let absent = Request::with_uri(b"GET", b"/");
    assert_eq!(absent.query_arguments(), None);
    assert_eq!(absent.form_arguments(), None);
}

#[test]
fn uri_splits_only_at_first_question_mark_and_preserves_bytes() {
    let uri = b"/p?x=1?y=%ff";
    let request = Request::with_uri(b"GET", uri);
    assert_eq!(request.uri_path(), Some(&b"/p"[..]));
    assert_eq!(request.uri_query(), Some(&b"x=1?y=%ff"[..]));
    assert_eq!(request.uri(), uri.as_slice());
}

#[test]
fn empty_uri_and_non_utf8_argument_values_are_borrowed() {
    let uri: &[u8] = b"";
    let args = [Argument {
        name: b"k",
        value: &[0xff, 0x00],
    }];
    let request = Request::with_uri(b"GET", uri).with_arguments(&args);
    assert_eq!(request.uri_path(), Some(&b""[..]));
    assert_eq!(request.uri_query(), None);
    assert_eq!(request.arguments()[0].value, &[0xff, 0]);
    assert_eq!(
        request.arguments()[0].value.as_ptr(),
        args[0].value.as_ptr()
    );
}

#[test]
fn method_bytes_are_borrowed_without_utf8_conversion() {
    let method = [0xff, b'X'];
    let request = Request::with_uri(&method, b"/example");
    assert_eq!(request.method(), &method);
    assert_eq!(request.method().as_ptr(), method.as_ptr());
}

#[test]
fn request_and_response_bodies_and_headers_stay_borrowed_in_transaction() {
    let rules = modsec::Engine.load("SecRuleEngine On").unwrap();
    let request_body = [0xff, 0, b'x'];
    let response_body = [0, 0xfe];
    let response_headers = [
        Header {
            name: b"Set-Cookie",
            value: b"a=1",
        },
        Header {
            name: b"Set-Cookie",
            value: b"b=2",
        },
    ];
    let txn = rules.transaction(
        Request::with_uri(b"GET", b"/")
            .with_request_body(&request_body)
            .with_response_headers(&response_headers)
            .with_response_body(&response_body),
    );
    assert_eq!(txn.request_body(), Some(request_body.as_slice()));
    assert_eq!(txn.request_body().unwrap().as_ptr(), request_body.as_ptr());
    assert_eq!(txn.response_body(), Some(response_body.as_slice()));
    assert_eq!(
        txn.response_body().unwrap().as_ptr(),
        response_body.as_ptr()
    );
    let got = txn.response_headers().unwrap();
    assert_eq!(got, &response_headers);
    assert_eq!(got.as_ptr(), response_headers.as_ptr());
    assert_eq!(got[0].value.as_ptr(), response_headers[0].value.as_ptr());
}

#[test]
fn request_response_heads_and_bodies_are_distinct_and_borrowed_across_thread() {
    let rules = modsec::Engine.load("SecRuleEngine On").unwrap();
    let req_protocol = *b"HTTP/1.1";
    let res_protocol = *b"HTTP/2";
    let request_body = vec![0xff, 0];
    let response_body = vec![0, 0xfe];
    let req_headers = [Header {
        name: b"Host",
        value: b"local",
    }];
    let res_headers = [Header {
        name: b"Content-Type",
        value: b"x/test",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/")
            .with_protocol(&req_protocol)
            .with_headers(&req_headers)
            .with_request_body(&request_body)
            .with_response_protocol(&res_protocol)
            .with_response_status(201)
            .with_response_headers(&res_headers)
            .with_response_body(&response_body),
    );
    assert_eq!(tx.protocol(), Some(&req_protocol[..]));
    assert_eq!(tx.response_protocol(), Some(&res_protocol[..]));
    assert_eq!(tx.response_status(), Some(201));
    assert_eq!(tx.request_body(), Some(request_body.as_slice()));
    assert_eq!(tx.response_body(), Some(response_body.as_slice()));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    std::thread::scope(|scope| {
        scope
            .spawn(move || {
                assert_eq!(tx.response_status(), Some(201));
                assert_eq!(tx.request_body(), Some(&[0xff, 0][..]));
                assert_eq!(tx.response_body(), Some(&[0, 0xfe][..]));
                assert_eq!(tx.response_headers().unwrap()[0].name, b"Content-Type");
            })
            .join()
            .unwrap();
    });
}

#[test]
fn transaction_keeps_non_static_borrows_readable_after_processing() {
    fn make_transaction<'s, 'a>(
        rules: &'s modsec::RuleSet,
        request_body: &'a [u8],
        response_headers: &'a [Header<'a>],
        response_body: &'a [u8],
    ) -> modsec::Transaction<'s, 'a> {
        rules.transaction(
            Request::with_uri(b"POST", b"/borrowed")
                .with_request_body(request_body)
                .with_response_headers(response_headers)
                .with_response_body(response_body),
        )
    }

    let rules = modsec::Engine.load("SecRuleEngine On").unwrap();
    let request_body = vec![0xff, 0, b'r'];
    let response_body = vec![0, 0xfe, b's'];
    let response_headers = [Header {
        name: b"X-Data",
        value: b"one",
    }];
    let mut transaction =
        make_transaction(&rules, &request_body, &response_headers, &response_body);
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(transaction.request_body(), Some(request_body.as_slice()));
    assert_eq!(transaction.response_body(), Some(response_body.as_slice()));
    assert_eq!(
        transaction.response_headers(),
        Some(response_headers.as_slice())
    );
    assert_eq!(
        transaction.request_body().unwrap().as_ptr(),
        request_body.as_ptr()
    );
    assert_eq!(
        transaction.response_body().unwrap().as_ptr(),
        response_body.as_ptr()
    );
}

#[test]
fn absent_and_empty_inputs_are_distinguishable_and_transactions_isolate() {
    let rules = modsec::Engine.load("SecRuleEngine On").unwrap();
    let absent = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(absent.request_body(), None);
    assert_eq!(absent.response_headers(), None);
    assert_eq!(absent.response_body(), None);
    let empty: &[u8] = b"";
    let empty_headers: &[Header<'_>] = &[];
    let present = rules.transaction(
        Request::with_uri(b"GET", b"/")
            .with_request_body(empty)
            .with_response_headers(empty_headers)
            .with_response_body(empty),
    );
    assert_eq!(present.request_body(), Some(&[][..]));
    assert_eq!(present.response_headers(), Some(&[][..]));
    assert_eq!(present.response_body(), Some(&[][..]));
    fn assert_send<T: Send>(_: T) {}
    assert_send(present);
}

#[test]
fn form_parser_decodes_bytes_preserves_order_duplicates_and_empty_values() {
    use modsec::{ArgumentBytes, FormError, FormLimits, parse_form};
    let body = b"x=one&x=two+words&raw=%ff%00&empty&=blank&bad=%Q1%";
    let args = parse_form(
        body,
        FormLimits {
            max_bytes: 100,
            max_fields: 6,
        },
    )
    .unwrap();
    assert_eq!(args.len(), 6);
    assert_eq!(args[0].name.as_bytes(), b"x");
    assert_eq!(args[1].value.as_bytes(), b"two words");
    assert_eq!(args[2].value.as_bytes(), &[0xff, 0]);
    assert_eq!(args[3].value.as_bytes(), b"");
    assert_eq!(args[4].name.as_bytes(), b"");
    assert_eq!(args[5].value.as_bytes(), b"%Q1%");
    assert!(matches!(args[0].name, ArgumentBytes::Borrowed(_)));
    assert!(matches!(args[1].value, ArgumentBytes::Decoded(_)));
    assert_eq!(
        parse_form(
            b"a=1",
            FormLimits {
                max_bytes: 2,
                max_fields: 9
            }
        ),
        Err(FormError::BodyTooLarge)
    );
    assert_eq!(
        parse_form(
            b"a=1&b=2",
            FormLimits {
                max_bytes: 20,
                max_fields: 1
            }
        ),
        Err(FormError::TooManyFields)
    );
}

#[test]
fn xml_processor_ctl_enables_phase_two_xpath_selection_per_transaction() {
    let rules = modsec::Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:209910,phase:1,pass,ctl:requestBodyProcessor=XML\"\n",
        "SecRule XML:/* \"@streq apple greenbanana\" \"id:209911,phase:2,deny,status:403\"\n",
    )).unwrap();
    let body = b"<root>apple <fruit color='green'>green</fruit>banana</root>";
    let mut active = rules.transaction(Request::new("POST").with_request_body(body));
    assert_eq!(active.request_body_processor(), "");
    active.process_request_headers().unwrap();
    assert_eq!(active.request_body_processor(), "XML");
    assert_eq!(
        active.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 403,
            rule_id: 209911
        }
    );

    // The XPath root node's string-value concatenates descendant text; it is
    // not the value of a child element selected separately.
    let child_only = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:209914,phase:1,pass,ctl:requestBodyProcessor=XML\"\n",
            "SecRule XML:/* \"@streq apple\" \"id:209915,phase:2,deny,status:403\"\n",
        ))
        .unwrap();
    let mut child = child_only.transaction(Request::new("POST").with_request_body(body));
    child.process_request_headers().unwrap();
    assert_eq!(
        child.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );

    let attribute_rules = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:209913,phase:1,pass,ctl:requestBodyProcessor=XML\"\n",
            "SecRule XML://@color \"@streq green\" \"id:209916,phase:2,deny,status:407\"\n",
            "SecRule XML://@ripeness \"@streq ripe\" \"id:209917,phase:2,deny,status:408\"\n",
            "SecRule XML://@* \"@streq green\" \"id:209912,phase:2,deny,status:406\"\n",
        ))
        .unwrap();
    let mut attribute = attribute_rules.transaction(Request::new("POST").with_request_body(body));
    attribute.process_request_headers().unwrap();
    assert_eq!(
        attribute.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 407,
            rule_id: 209916
        }
    );

    let absent_rules = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:209918,phase:1,pass,ctl:requestBodyProcessor=XML\"\n",
            "SecRule XML://@ripeness \"@streq ripe\" \"id:209917,phase:2,deny,status:408\"\n",
        ))
        .unwrap();
    let mut absent = absent_rules.transaction(Request::new("POST").with_request_body(body));
    absent.process_request_headers().unwrap();
    assert_eq!(
        absent.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );

    let wildcard_rules = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:209919,phase:1,pass,ctl:requestBodyProcessor=XML\"\n",
            "SecRule XML://@* \"@streq green\" \"id:209912,phase:2,deny,status:406\"\n",
        ))
        .unwrap();
    let mut wildcard = wildcard_rules.transaction(Request::new("POST").with_request_body(body));
    wildcard.process_request_headers().unwrap();
    assert_eq!(
        wildcard.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 406,
            rule_id: 209912
        }
    );

    let mut inactive = rules.transaction(Request::new("GET").with_request_body(body));
    inactive.process_request_headers().unwrap();
    assert_eq!(inactive.request_body_processor(), "");
    assert_eq!(
        inactive.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
}

#[test]
fn official_variable_xml_cases_three_and_seven_complete_phase_two() {
    let body = b"<?xml version=\"1.0\" encoding=\"UTF-8\"?><!DOCTYPE author [<!ELEMENT book ANY><!ENTITY js SYSTEM \"/etc/passwd\">]><bookstore><some-tag>aaa</some-tag><some-tag>bbb</some-tag></bookstore>";
    for (mode, id) in [("On", 500012), ("Off", 500012)] {
        let config = format!(
            "SecRuleEngine On\nSecRequestBodyAccess On\nSecParseXmlIntoArgs {mode}\nSecRule REQUEST_HEADERS:Content-Type \"^text/xml$\" \"id:500011,phase:1,t:none,t:lowercase,nolog,pass,ctl:requestBodyProcessor=XML\"\nSecRule XML:/* \"@rx aaa\" \"id:{id},phase:2,t:none,t:lowercase,log,deny,status:403\"\n"
        );
        let rules = modsec::Engine.load(&config).unwrap();
        let headers = [Header {
            name: b"Content-Type",
            value: b"text/xml",
        }];
        let request = Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body);
        let mut tx = rules.transaction(request);
        assert_eq!(
            tx.process_request_headers().unwrap(),
            modsec::Outcome::Continue
        );
        assert_eq!(
            tx.process_request_body().unwrap(),
            modsec::Outcome::Deny {
                status: 403,
                rule_id: id
            }
        );
    }
}

#[test]
fn xml_processor_applies_request_body_no_files_limit_before_phase_two_rules() {
    let rules = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRequestBodyNoFilesLimit 20\n",
            "SecAction \"id:209940,phase:1,pass,ctl:requestBodyProcessor=XML\"\n",
            "SecRule REQBODY_ERROR \"@eq 1\" \"id:209941,phase:2,deny,status:400\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_request_body(b"<root><fruit>apple</fruit><color>green</color></root>"),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(tx.request_body_processor(), "XML");
    assert_eq!(
        tx.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 400,
            rule_id: 209941
        }
    );
    assert_eq!(
        tx.request_body_error_message(),
        Some("Request body excluding files is bigger than the maximum expected.")
    );
}

#[test]
fn xml_selector_errors_are_not_silently_accepted() {
    let rules = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:209920,phase:1,pass,ctl:requestBodyProcessor=XML\"\n",
            "SecRule XML:/* \"@streq apple\" \"id:209921,phase:2,deny,status:403\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST").with_request_body(b"<root>"));
    tx.process_request_headers().unwrap();
    assert!(tx.process_request_body().is_err());
}

#[test]
fn xml_parse_into_args_modes_project_text_and_control_xml_visibility() {
    let body = b"<root><color>blue</color><fruit>apple</fruit><fruit>pear</fruit></root>";
    let load = |mode: &str, predicate: &str| {
        modsec::Engine
            .load(&format!(
                "SecRuleEngine On\nSecParseXmlIntoArgs {mode}\nSecAction \"id:209930,phase:1,pass,ctl:requestBodyProcessor=XML\"\nSecRule {predicate} \"@streq blue\" \"id:209931,phase:2,deny,status:403\"\n"
            ))
            .unwrap()
    };

    for mode in ["On", "OnlyArgs"] {
        let rules = load(mode, "ARGS:xml.root.color");
        let mut tx = rules.transaction(Request::new("POST").with_request_body(body));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.process_request_body().unwrap(),
            modsec::Outcome::Deny {
                status: 403,
                rule_id: 209931,
            }
        );
        let arguments = tx.request_body_arguments().unwrap();
        assert_eq!(
            arguments
                .iter()
                .map(|arg| (arg.name.as_bytes(), arg.value.as_bytes()))
                .collect::<Vec<_>>(),
            [
                (&b"xml.root.color"[..], &b"blue"[..]),
                (&b"xml.root.fruit"[..], &b"apple"[..]),
                (&b"xml.root.fruit"[..], &b"pear"[..])
            ]
        );
    }

    // Off is the default and does not create XML-derived ARGS.
    let off_rules = load("Off", "ARGS:xml.root.color");
    let mut off = off_rules.transaction(Request::new("POST").with_request_body(body));
    off.process_request_headers().unwrap();
    assert_eq!(
        off.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(off.request_body_arguments(), None);

    // OnlyArgs still exposes the projected ARGS but suppresses XML selectors.
    let xml_only = load("OnlyArgs", "XML:/*");
    let mut tx = xml_only.transaction(Request::new("POST").with_request_body(body));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
}

#[test]
fn xml_argument_limit_counts_query_and_retains_accepted_leaf_prefix() {
    let rules = |limit: usize| {
        Engine.load(&format!(
            "SecRuleEngine On\nSecArgumentsLimit {limit}\nSecParseXmlIntoArgs On\nSecAction \"id:209960,phase:1,pass,ctl:requestBodyProcessor=XML\"\nSecRule &ARGS \"@eq {limit}\" \"id:209961,phase:2,deny,status:461\"\n"
        )).unwrap()
    };
    let body = b"<root><fruit>apple</fruit><fruit>pear</fruit><fruit>plum</fruit></root>";

    // Query plus two XML leaves exactly fills the same cap of three.
    let exact_body = b"<root><fruit>apple</fruit><fruit>pear</fruit></root>";
    let exact_bound_rules = rules(3);
    let mut exact_bound = exact_bound_rules
        .transaction(Request::with_uri(b"POST", b"/?prior=query").with_request_body(exact_body));
    exact_bound.process_request_headers().unwrap();
    assert_eq!(
        exact_bound.process_request_body().unwrap(),
        Outcome::Deny {
            status: 461,
            rule_id: 209961
        }
    );
    assert!(!exact_bound.request_body_error());
    assert_eq!(exact_bound.request_body_arguments().unwrap().len(), 2);
    assert_eq!(
        exact_bound.request_body_arguments().unwrap()[0]
            .name
            .as_bytes(),
        b"xml.root.fruit"
    );

    // Three leaves plus the query exceed the cap; the processor error remains
    // visible to later phases while preserving the accepted prefix.
    let exact_rules = rules(3);
    let mut exact = exact_rules
        .transaction(Request::with_uri(b"POST", b"/?prior=query").with_request_body(body));
    exact.process_request_headers().unwrap();
    assert_eq!(
        exact.process_request_body().unwrap(),
        Outcome::Deny {
            status: 461,
            rule_id: 209961
        }
    );
    assert_eq!(
        exact
            .request_body_arguments()
            .unwrap()
            .iter()
            .map(|a| a.value.as_bytes())
            .collect::<Vec<_>>(),
        [&b"apple"[..], &b"pear"[..]]
    );
    assert!(exact.request_body_error());
    assert_eq!(exact.request_body_arguments().unwrap().len(), 2);
    assert_eq!(
        exact
            .request_body_arguments()
            .unwrap()
            .iter()
            .map(|a| a.name.as_bytes())
            .collect::<Vec<_>>(),
        [&b"xml.root.fruit"[..], &b"xml.root.fruit"[..]]
    );

    // With one slot left, the second leaf exceeds the combined cap.
    let extra_rules = rules(2);
    let mut extra = extra_rules
        .transaction(Request::with_uri(b"POST", b"/?prior=query").with_request_body(body));
    extra.process_request_headers().unwrap();
    assert_eq!(
        extra.process_request_body().unwrap(),
        Outcome::Deny {
            status: 461,
            rule_id: 209961
        }
    );
    assert_eq!(
        extra
            .request_body_arguments()
            .unwrap()
            .iter()
            .map(|a| a.value.as_bytes())
            .collect::<Vec<_>>(),
        [&b"apple"[..]]
    );
    assert!(extra.request_body_error());
    assert_eq!(extra.request_body_arguments().unwrap().len(), 1);
    assert_eq!(
        extra.request_body_arguments().unwrap()[0].name.as_bytes(),
        b"xml.root.fruit"
    );

    // Fresh no-query control confirms XML leaves still project normally.
    let fresh_rules = rules(3);
    let mut fresh =
        fresh_rules.transaction(Request::with_uri(b"POST", b"/").with_request_body(body));
    fresh.process_request_headers().unwrap();
    assert_eq!(
        fresh.process_request_body().unwrap(),
        Outcome::Deny {
            status: 461,
            rule_id: 209961
        }
    );
    assert_eq!(fresh.request_body_arguments().unwrap().len(), 3);
    assert!(
        fresh
            .request_body_arguments()
            .unwrap()
            .iter()
            .all(|a| a.name.as_bytes() == b"xml.root.fruit")
    );
    assert!(!fresh.request_body_error());
}

#[test]
fn xml_argument_names_use_full_element_paths_for_keyed_lookup() {
    for (body, key, old_key) in [
        (
            &b"<root><fruit>apple</fruit></root>"[..],
            "xml.root.fruit",
            "xml.fruit",
        ),
        (&b"<fruit>apple</fruit>"[..], "xml.fruit", "xml.root.fruit"),
    ] {
        let rule = |name: &str, id: u32| {
            modsec::Engine.load(&format!(
                "SecRuleEngine On\nSecParseXmlIntoArgs On\nSecAction \"id:{},phase:1,pass,ctl:requestBodyProcessor=XML\"\nSecRule ARGS:{} \"@streq apple\" \"id:{},phase:2,deny,status:403\"\n", id, name, id + 1
            )).unwrap()
        };
        let rules = rule(key, 209940);
        let mut tx = rules.transaction(Request::new("POST").with_request_body(body));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.process_request_body().unwrap(),
            modsec::Outcome::Deny {
                status: 403,
                rule_id: 209941
            }
        );
        assert_eq!(
            tx.request_body_arguments().unwrap()[0].name.as_bytes(),
            key.as_bytes()
        );

        let rules = rule(old_key, 209942);
        let mut tx = rules.transaction(Request::new("POST").with_request_body(body));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.process_request_body().unwrap(),
            modsec::Outcome::Continue
        );
    }
}

#[test]
fn xml_explicit_and_self_closing_empty_leaves_match_native_projection() {
    let body = b"<root><fruit></fruit><fruit/><fruit>pear</fruit></root>";
    let rules = modsec::Engine
        .load("SecRuleEngine On\nSecParseXmlIntoArgs On\nSecAction \"id:209950,phase:1,pass,ctl:requestBodyProcessor=XML\"\nSecRule ARGS:xml.root.fruit \"@rx ^$\" \"id:209951,phase:2,deny,status:403\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST").with_request_body(body));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 403,
            rule_id: 209951
        }
    );
    let args = tx.request_body_arguments().unwrap();
    assert_eq!(args.len(), 3);
    assert!(
        args.iter()
            .all(|arg| arg.name.as_bytes() == b"xml.root.fruit")
    );
    assert_eq!(args[0].value.as_bytes(), b"");
    assert_eq!(args[1].value.as_bytes(), b"");
    assert_eq!(args[2].value.as_bytes(), b"pear");

    let absent_rules = modsec::Engine
        .load("SecRuleEngine On\nSecParseXmlIntoArgs On\nSecAction \"id:209952,phase:1,pass,ctl:requestBodyProcessor=XML\"\nSecRule ARGS:xml.root.fruit \"@rx ^$\" \"id:209953,phase:2,deny,status:403\"\n")
        .unwrap();
    let mut absent = absent_rules
        .transaction(Request::new("POST").with_request_body(b"<root><color>blue</color></root>"));
    absent.process_request_headers().unwrap();
    assert_eq!(
        absent.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
    let args = absent.request_body_arguments().unwrap();
    assert_eq!(args.len(), 1);
    assert_eq!(args[0].name.as_bytes(), b"xml.root.color");
    assert_eq!(args[0].value.as_bytes(), b"blue");
}

#[test]
fn xml_parse_into_args_defaults_and_rejects_invalid_mode() {
    let default = modsec::Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:209932,phase:1,pass,ctl:requestBodyProcessor=XML\"\n",
        )
        .unwrap();
    let mut tx = default
        .transaction(Request::new("POST").with_request_body(b"<root><color>blue</color></root>"));
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    assert_eq!(tx.request_body_arguments(), None);
    assert!(
        modsec::Engine
            .load("SecParseXmlIntoArgs Sometimes\n")
            .is_err()
    );
}

#[test]
fn xml_parse_into_args_handles_body_limit_boundary_and_transaction_reuse() {
    let body = b"<root><fruit>apple</fruit><fruit>pear</fruit></root>";
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecParseXmlIntoArgs On\n",
            "SecRequestBodyLimit 24\n",
            "SecRequestBodyLimitAction Reject\n",
            "SecAction \"id:209933,phase:1,pass,ctl:requestBodyProcessor=XML\"\n",
        ))
        .unwrap();

    // Reusing one immutable ruleset creates independent transactions; a body
    // cut inside the second leaf remains a visible XML processing error.
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("POST").with_request_body(body));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::RequestBodyRejected { status: 403 }
        );
        assert_eq!(tx.request_body_arguments(), None);
    }

    let complete = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecParseXmlIntoArgs OnlyArgs\n",
            "SecAction \"id:209934,phase:1,pass,ctl:requestBodyProcessor=XML\"\n",
        ))
        .unwrap();
    let mut tx = complete.transaction(Request::new("POST").with_request_body(body));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    let args = tx.request_body_arguments().unwrap();
    assert_eq!(args.len(), 2);
    assert_eq!(args[0].value.as_bytes(), b"apple");
    assert_eq!(args[1].value.as_bytes(), b"pear");
}

#[test]
fn query_parser_distinguishes_absence_and_empty_and_decodes_bytes() {
    use modsec::{FormLimits, parse_query};
    let limits = FormLimits {
        max_bytes: 128,
        max_fields: 8,
    };
    assert!(parse_query(b"/fruit", limits).unwrap().is_none());
    assert_eq!(parse_query(b"/fruit?", limits).unwrap().unwrap().len(), 0);
    let args = parse_query(b"/fruit?label=pear+tree&label=%ff&blank", limits)
        .unwrap()
        .unwrap();
    assert_eq!(args.len(), 3);
    assert_eq!(args[0].name.as_bytes(), b"label");
    assert_eq!(args[0].value.as_bytes(), b"pear tree");
    assert_eq!(args[1].value.as_bytes(), b"\xff");
    assert_eq!(args[2].value.as_bytes(), b"");
}

#[test]
fn sec_arguments_limit_caps_uri_parsing_and_rejects_bad_configuration() {
    use modsec::{Engine, Request};
    let rules = Engine
        .load("SecRuleEngine On\nSecArgumentsLimit 1\n")
        .unwrap();
    assert_eq!(rules.arguments_limit(), 1);
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?fruit=pear&color=red"));
    assert!(tx.process_request_headers().is_ok());
    assert!(tx.process_request_headers().is_ok());
    let mut independent = rules.transaction(Request::with_uri(b"GET", b"/?fruit=pear"));
    assert!(independent.process_request_headers().is_ok());
    assert!(Engine.load("SecArgumentsLimit nope\n").is_err());
    assert!(Engine.load("SecArgumentsLimit 0\n").is_ok());
}

#[test]
fn declared_sec_arguments_limit_is_distinct_from_effective_default() {
    use modsec::Engine;

    let omitted = Engine.load("SecRuleEngine On\n").unwrap();
    assert_eq!(omitted.arguments_limit(), 1000);
    assert_eq!(omitted.declared_arguments_limit(), None);

    let explicit_default = Engine.load("SecArgumentsLimit 1000\n").unwrap();
    assert_eq!(explicit_default.arguments_limit(), 1000);
    assert_eq!(explicit_default.declared_arguments_limit(), Some(1000));

    let small = Engine.load("SecArgumentsLimit 2\n").unwrap();
    assert_eq!(small.arguments_limit(), 2);
    assert_eq!(small.declared_arguments_limit(), Some(2));

    let repeated = Engine
        .load("SecArgumentsLimit 2\nSecArgumentsLimit 3\nSecRuleEngine On\n")
        .unwrap();
    assert_eq!(repeated.arguments_limit(), 3);
    assert_eq!(repeated.declared_arguments_limit(), Some(3));
    let mut tx = repeated.transaction(modsec::Request::with_uri(b"GET", b"/?a=1&b=2&c=3&d=4"));
    assert!(tx.process_request_headers().is_ok());
    assert!(tx.process_request_headers().is_ok());
}

#[test]
fn arguments_limit_is_shared_by_automatic_query_and_urlencoded_body() {
    use modsec::Engine;

    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let rules = Engine
        .load("SecRuleEngine On\nSecArgumentsLimit 2\n")
        .unwrap();
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/labels?fruit=pear")
            .with_headers(&headers)
            .with_request_body(b"color=green&label=fresh"),
    );
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    let post = tx.request_body_arguments().unwrap();
    assert_eq!(post.len(), 1);
    assert_eq!(post[0].name.as_bytes(), b"color");

    let unlimited = Engine.load("SecRuleEngine On\n").unwrap();
    let mut tx = unlimited.transaction(
        Request::with_uri(b"POST", b"/labels?fruit=pear")
            .with_headers(&headers)
            .with_request_body(b"color=green&label=fresh"),
    );
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    assert_eq!(tx.request_body_arguments().unwrap().len(), 2);
}

#[test]
fn parsed_query_cap_and_count_are_visible_to_phase_one_rules() {
    use modsec::{Engine, Outcome, Request};
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecArgumentsLimit 1\nSecRule ARGS_COUNT \"@eq 1\" \"id:209910,phase:1,deny,status:403\"\nSecRule ARGS:color \"@streq red\" \"id:209911,phase:1,deny,status:404\"\n",
        )
        .unwrap();
    let outcome = rules
        .transaction(Request::with_uri(b"GET", b"/?fruit=pear&color=red"))
        .process_request_headers()
        .unwrap();
    assert_eq!(
        outcome,
        Outcome::Deny {
            status: 403,
            rule_id: 209910
        }
    );
}

#[test]
fn sec_argument_separator_changes_query_splitting_only() {
    use modsec::{Engine, Request};
    let rules = Engine
        .load("SecRuleEngine On\nSecArgumentSeparator :\n")
        .unwrap();
    assert_eq!(rules.argument_separator(), b':');
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?fruit=pear:color=red"));
    assert!(tx.process_request_headers().is_ok());
    let args = modsec::parse_query_with_separator(
        b"/?fruit=pear:color=red",
        modsec::FormLimits {
            max_bytes: 100,
            max_fields: 2,
        },
        b':',
    )
    .unwrap()
    .unwrap();
    assert_eq!(args.len(), 2);
    assert_eq!(args[0].name.as_bytes(), b"fruit");
    assert_eq!(args[1].name.as_bytes(), b"color");
    assert!(Engine.load("SecArgumentSeparator ::\n").is_err());
}

#[test]
fn sec_argument_separator_accepts_native_quote_forms_and_uses_the_value() {
    use modsec::Engine;
    for (config, delimiter) in [
        ("SecArgumentSeparator :\\n", b':'),
        ("SecArgumentSeparator ':'\\n", b':'),
        ("SecArgumentSeparator \":\"\\n", b':'),
    ] {
        let config = config.replace("\\n", "\n");
        assert_eq!(
            Engine.load(&config).unwrap().argument_separator(),
            delimiter
        );
    }
    for config in ["SecArgumentSeparator ''\n", "SecArgumentSeparator '::'\n"] {
        assert!(Engine.load(config).is_err());
    }
    // Native v3.0.17 accepts trailing text but does not apply the setting.
    assert_eq!(
        Engine
            .load("SecArgumentSeparator ':' trailing\n")
            .unwrap()
            .argument_separator(),
        b'&'
    );
    // The native generated parser has a different trailing-token path for
    // double-quoted values: it rejects the directive before settings apply.
    for config in [
        "SecArgumentSeparator \":\" trailing\n",
        "SecArgumentSeparator \";\" tail\n",
        "SecArgumentSeparator \";\"\tignored\n",
        "secargumentseparator \":\" trailing\n",
        "sEcArGuMeNtSePaRaToR \";\" tail\n",
    ] {
        assert!(Engine.load(config).is_err(), "accepted {config:?}");
    }
    // Whitespace is not an extra token.
    assert_eq!(
        Engine
            .load("SecArgumentSeparator \":\"   \n")
            .unwrap()
            .argument_separator(),
        b':'
    );
    // A comment still counts as a trailing token for setting application.
    assert_eq!(
        Engine
            .load("SecArgumentSeparator \":\" # separator\n")
            .unwrap()
            .argument_separator(),
        b'&'
    );
}

#[test]
fn sec_argument_separator_trailing_tokens_file_backed_reproducer() {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir =
        std::env::temp_dir().join(format!("modsec-separator-{}-{unique}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let accepted = dir.join("single-quoted.conf");
    let rejected = dir.join("double-quoted.conf");
    fs::write(&accepted, "SecArgumentSeparator ':' trailing\n").unwrap();
    fs::write(&rejected, "SecArgumentSeparator \":\" trailing\n").unwrap();
    let engine = Engine;
    assert_eq!(
        engine.load_file(&accepted).unwrap().argument_separator(),
        b'&'
    );
    assert!(engine.load_file(&rejected).is_err());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn quoted_separator_retains_native_query_field_split_and_marker_controls() {
    use modsec::{Engine, Outcome, Request};
    for (separator, label) in [
        (":", "unquoted"),
        ("':'", "single-quoted"),
        ("\":\"", "double-quoted"),
    ] {
        let config = format!(
            "SecRuleEngine On\nSecArgumentSeparator {separator}\nSecRule ARGS_GET:fruit \"@streq apple\" \"id:789001,phase:1,deny,status:451\"\n"
        );
        let rules = Engine
            .load(&config)
            .unwrap_or_else(|e| panic!("{label}: {e}"));
        let outcome = rules
            .transaction(Request::with_uri(b"GET", b"/?fruit=pear:fruit=apple"))
            .process_request_headers()
            .unwrap();
        assert_eq!(
            outcome,
            Outcome::Deny {
                status: 451,
                rule_id: 789001
            },
            "{label}"
        );

        // Same actual split, but the second retained value is not the marker.
        let negative = rules
            .transaction(Request::with_uri(b"GET", b"/?fruit=pear:fruit=banana"))
            .process_request_headers()
            .unwrap();
        assert_eq!(negative, Outcome::Continue, "{label} negative value");
        // With the same rule and config, '&' is not the configured delimiter;
        // apple is therefore not a second fruit field.
        let delimiter_control = rules
            .transaction(Request::with_uri(b"GET", b"/?fruit=pear&fruit=apple"))
            .process_request_headers()
            .unwrap();
        assert_eq!(
            delimiter_control,
            Outcome::Continue,
            "{label} delimiter control"
        );
    }
}

#[test]
fn configured_separator_changes_phase_one_argument_visibility() {
    use modsec::{Engine, Outcome, Request};
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecArgumentSeparator :\nSecRule ARGS_COUNT \"@eq 2\" \"id:209912,phase:1,deny,status:403\"\nSecRule ARGS:color \"@streq red\" \"id:209913,phase:1,deny,status:404\"\n",
        )
        .unwrap();
    let outcome = rules
        .transaction(Request::with_uri(b"GET", b"/?fruit=pear:color=red"))
        .process_request_headers()
        .unwrap();
    assert_eq!(
        outcome,
        Outcome::Deny {
            status: 403,
            rule_id: 209912
        }
    );
}

#[test]
fn configured_separator_exposes_parsed_query_values_to_phase_rules() {
    use modsec::{Engine, Outcome, Request};
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecArgumentSeparator :\nSecRule ARGS:color \"@streq red\" \"id:209914,phase:1,deny,status:405\"\n",
        )
        .unwrap();
    let outcome = rules
        .transaction(Request::with_uri(b"GET", b"/?fruit=pear:color=red"))
        .process_request_headers()
        .unwrap();
    assert_eq!(
        outcome,
        Outcome::Deny {
            status: 405,
            rule_id: 209914
        }
    );
}

#[test]
fn argument_policy_changes_phase_rule_visibility_at_boundaries() {
    use modsec::{Engine, Outcome, Request};

    let check = |config: &str, op: &str, uri: &[u8], args: Option<&[Argument<'_>]>| {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\n{config}SecRule ARGS_COUNT \"{op}\" \"id:209920,phase:1,deny,status:409\"\n"
            ))
            .unwrap();
        let request = Request::with_uri(b"GET", uri);
        let request = args.map_or(request, |args| request.with_arguments(args));
        rules
            .transaction(request)
            .process_request_headers()
            .unwrap()
    };
    let deny = Outcome::Deny {
        status: 409,
        rule_id: 209920,
    };

    // Count is a public phase-rule result: the cap retains one of two query
    // fields, includes an exact-boundary field, and permits no fields at zero.
    assert_eq!(
        check(
            "SecArgumentsLimit 1\n",
            "@eq 1",
            b"/?fruit=pear&color=red",
            None
        ),
        deny
    );
    assert_eq!(
        check(
            "SecArgumentsLimit 1\n",
            "@eq 2",
            b"/?fruit=pear&color=red",
            None
        ),
        Outcome::Continue
    );
    assert_eq!(
        check("SecArgumentsLimit 1\n", "@eq 1", b"/?fruit=pear", None),
        deny
    );
    assert_eq!(
        check("SecArgumentsLimit 0\n", "@eq 0", b"/?fruit=pear", None),
        deny
    );
    assert_eq!(
        check(
            "SecArgumentsLimit 2\n",
            "@eq 2",
            b"/?fruit=pear&fruit=plum",
            None
        ),
        deny
    );

    // Default '&' remains effective without a directive; configured ':' changes
    // the number of arguments observed in phase rules.
    assert_eq!(
        check("", "@eq 2", b"/?fruit=pear:color=red", None),
        Outcome::Continue
    );
    assert_eq!(
        check(
            "SecArgumentSeparator :\n",
            "@eq 2",
            b"/?fruit=pear:color=red",
            None
        ),
        deny
    );

    // Explicit host argument source takes precedence over auto-parsing the URI.
    let host_args = [Argument {
        name: b"fruit",
        value: b"plum",
    }];
    assert_eq!(
        check("", "@eq 2", b"/?fruit=pear", Some(&host_args)),
        Outcome::Continue
    );
    assert_eq!(check("", "@eq 1", b"/?fruit=pear", Some(&host_args)), deny);
}

#[test]
fn request_body_error_message_is_a_rule_variable_and_is_transaction_local() {
    let rules = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7107,phase:1,pass,ctl:requestBodyProcessor=JSON\"\n",
            "SecRule REQBODY_ERROR \"@eq 1\" \"id:7109,phase:2,pass,log,msg:'error-flag'\"\n",
            "SecRule REQBODY_ERROR \"@eq 0\" \"id:7110,phase:2,pass,log,msg:'no-error-flag'\"\n",
            "SecRule REQBODY_ERROR_MSG \"@rx ^$\" \"id:7111,phase:2,pass,log,msg:'empty-diagnostic'\"\n",
            "SecRule REQBODY_ERROR_MSG \"@rx .+\" \"id:7108,phase:2,deny,status:409,log,msg:'diag %{REQBODY_ERROR_MSG}'\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let mut malformed = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"abcdef"),
    );
    malformed.process_request_headers().unwrap();
    malformed.process_request_body().unwrap();
    assert!(malformed.request_body_error());
    let message = malformed
        .request_body_error_message()
        .expect("JSON parser diagnostic");
    assert!(!message.is_empty());
    assert_eq!(
        malformed
            .messages()
            .iter()
            .find(|m| m.rule_id == 7108)
            .map(|m| m.rule_id),
        Some(7108)
    );
    let visible = malformed
        .messages()
        .iter()
        .find(|m| m.rule_id == 7108)
        .unwrap();
    assert!(visible.message.as_deref().unwrap().contains(message));
    assert!(
        malformed
            .messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("error-flag"))
    );
    assert!(
        malformed
            .messages()
            .iter()
            .all(|m| m.message.as_deref() != Some("no-error-flag"))
    );
    assert!(
        malformed
            .messages()
            .iter()
            .all(|m| m.message.as_deref() != Some("empty-diagnostic"))
    );

    let mut valid = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(br#"{"fruit":"pear"}"#),
    );
    valid.process_request_headers().unwrap();
    valid.process_request_body().unwrap();
    assert!(!valid.request_body_error());
    assert!(valid.request_body_error_message().is_none());
    assert!(valid.messages().iter().all(|m| m.rule_id != 7108));
    assert!(
        valid
            .messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("no-error-flag"))
    );
    assert!(
        valid
            .messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("empty-diagnostic"))
    );

    // Explicit JSON activation is controlled by the flat fruit argument, not
    // by incidental decoding of a body with no selected processor.
    let mut flat = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"fruit=pear"),
    );
    flat.process_request_headers().unwrap();
    flat.process_request_body().unwrap();
    assert!(
        flat.messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("error-flag"))
    );

    // The same harmless body is not parsed as JSON without the phase-1 ctl.
    let no_ctl_rules = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQBODY_ERROR \"@eq 1\" \"id:7112,phase:2,pass,log,msg:'error-flag'\"\n",
            "SecRule REQBODY_ERROR_MSG \"@rx .+\" \"id:7113,phase:2,pass,log,msg:'message-present'\"\n",
        ))
        .unwrap();
    let mut no_ctl = no_ctl_rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"abcdef"),
    );
    no_ctl.process_request_headers().unwrap();
    no_ctl.process_request_body().unwrap();
    assert!(!no_ctl.request_body_error());
    assert!(no_ctl.request_body_error_message().is_none());
    assert!(no_ctl.messages().is_empty());

    // An absent body is not processed; an explicitly empty JSON document is
    // accepted by the native JSON processor and publishes no parser diagnostic.
    let mut absent = rules.transaction(Request::new("POST").with_headers(&headers));
    absent.process_request_headers().unwrap();
    absent.process_request_body().unwrap();
    assert!(!absent.request_body_error());
    assert!(absent.request_body_error_message().is_none());
    assert!(
        absent
            .messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("no-error-flag"))
    );

    let mut empty = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b""),
    );
    empty.process_request_headers().unwrap();
    empty.process_request_body().unwrap();
    assert!(!empty.request_body_error());
    assert!(empty.request_body_error_message().is_none());
    assert!(empty.messages().iter().any(|m| m.rule_id == 7111));
    assert!(empty.messages().iter().all(|m| m.rule_id != 7108));
}

#[test]
fn owned_argument_original_struct_literal_remains_compatible() {
    let argument = modsec::OwnedArgument {
        name: modsec::ArgumentBytes::Borrowed(b"field"),
        value: modsec::ArgumentBytes::Borrowed(b"value"),
    };
    assert_eq!(argument.name.as_bytes(), b"field");
    assert_eq!(argument.value.as_bytes(), b"value");
}

#[test]
fn named_argument_names_select_names_without_changing_aggregate_or_values() {
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_NAMES:fruit \"@streq fruit\" \"id:209950,phase:1,deny,status:403\"\n").unwrap();
    let args = [
        Argument {
            name: b"fruit",
            value: b"pear",
        },
        Argument {
            name: b"fruit",
            value: b"plum",
        },
        Argument {
            name: b"color",
            value: b"fruit",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209950
        }
    );

    let absent_rules = Engine.load("SecRuleEngine On\nSecRule ARGS_NAMES:missing \"@streq missing\" \"id:209951,phase:1,deny,status:403\"\n").unwrap();
    let mut absent = absent_rules.transaction(Request::new("GET").with_arguments(&args));
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);

    let empty_rules = Engine.load("SecRuleEngine On\nSecRule ARGS_NAMES:empty \"@streq empty\" \"id:209952,phase:1,deny,status:403\"\n").unwrap();
    let empty_args = [Argument {
        name: b"empty",
        value: b"",
    }];
    let mut empty = empty_rules.transaction(Request::new("GET").with_arguments(&empty_args));
    assert_eq!(
        empty.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 209952
        }
    );
}

#[test]
fn configured_separator_splits_automatic_urlencoded_body_without_changing_defaults() {
    fn run(config: &str, body: &[u8]) -> Outcome {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\n{config}SecRule ARGS:color \"@streq green\" \"id:209930,phase:2,deny,status:409\"\n"
            ))
            .unwrap();
        let headers = [Header {
            name: b"Content-Type",
            value: b"application/x-www-form-urlencoded",
        }];
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/labels")
                .with_headers(&headers)
                .with_request_body(body),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        tx.process_request_body().unwrap()
    }

    let body = b"fruit=pear:color=green";
    let denied = Outcome::Deny {
        status: 409,
        rule_id: 209930,
    };
    assert_eq!(run("SecArgumentSeparator :\n", body), denied);
    assert_eq!(run("", body), Outcome::Continue);
    // Explicit inputs supplied by the host remain authoritative and are not reparsed.
    let rules = Engine
        .load("SecRuleEngine On\nSecArgumentSeparator :\nSecRule ARGS:color \"@streq green\" \"id:209931,phase:2,deny,status:410\"\n")
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let args = [Argument {
        name: b"color",
        value: b"green",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/labels")
            .with_headers(&headers)
            .with_request_body(body)
            .with_argument_sources(None, Some(&args)),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 410,
            rule_id: 209931
        }
    );
}

#[test]
fn configured_body_separator_boundary_and_nonmatching_controls() {
    let rules = Engine.load("SecRuleEngine On\nSecArgumentSeparator :\nSecRule ARGS:color \"@streq green\" \"id:209932,phase:2,deny,status:411\"\n").unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    for (body, expected) in [
        (
            &b"fruit=pear:color=green"[..],
            Outcome::Deny {
                status: 411,
                rule_id: 209932,
            },
        ),
        (&b"fruit=pear"[..], Outcome::Continue),
        (&b"fruit=pear&color=green"[..], Outcome::Continue),
        (&b"fruit=pear:"[..], Outcome::Continue),
    ] {
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/labels")
                .with_headers(&headers)
                .with_request_body(body),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), expected);
    }
    // Public parse_form retains its historical ampersand default.
    let parsed = modsec::parse_form(
        b"fruit=pear:color=green",
        modsec::FormLimits {
            max_bytes: 100,
            max_fields: 5,
        },
    )
    .unwrap();
    assert_eq!(parsed.len(), 1);
}

#[test]
fn xml_projected_arguments_survive_later_phases_and_host_readback() {
    let body = b"<root><fruit>apple</fruit></root>";
    for phase in [2, 3] {
        let rules = modsec::Engine
            .load(&format!(
                "SecRuleEngine On\nSecParseXmlIntoArgs On\nSecAction \"id:{},phase:1,pass,ctl:requestBodyProcessor=XML\"\nSecRule {} \"{} {}\" \"id:{},phase:{phase},deny,status:403\"\n",
                209950 + phase,
                match phase {
                    2 => "ARGS_COMBINED_SIZE",
                    3 => "ARGS_NAMES:xml.root.fruit",
                    _ => "ARGS:xml.root.fruit",
                },
                if phase == 2 { "@eq" } else { "@streq" },
                match phase { 2 => "19", 3 => "xml.root.fruit", _ => "apple" },
                209960 + phase
            ))
            .unwrap();
        let mut tx =
            rules.transaction(Request::with_uri(b"POST", b"/fruit").with_request_body(body));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            modsec::Outcome::Continue
        );
        let body_outcome = tx.process_request_body().unwrap();
        println!("XML-STAGES phase={phase} request_body={body_outcome:?}");
        assert_eq!(
            body_outcome,
            if phase == 2 {
                modsec::Outcome::Deny {
                    status: 403,
                    rule_id: 209960 + phase,
                }
            } else {
                modsec::Outcome::Continue
            }
        );
        let args = tx.readback(b"ARGS:xml.root.fruit").unwrap().unwrap();
        println!(
            "XML-STAGES phase={phase} host ARGS:xml.root.fruit={:?}; ARGS_POST count={}",
            args.iter()
                .map(|arg| (arg.key, arg.bytes.as_ref()))
                .collect::<Vec<_>>(),
            tx.readback(b"ARGS_POST:xml.root.fruit")
                .unwrap()
                .unwrap()
                .len()
        );
        assert_eq!(args.len(), 1);
        assert_eq!(args[0].bytes.as_ref(), b"apple");
        assert_eq!(args[0].key.unwrap(), b"xml.root.fruit");
        assert!(
            tx.readback(b"ARGS_POST:xml.root.fruit")
                .unwrap()
                .unwrap()
                .is_empty()
        );
        if phase == 3 {
            assert_eq!(
                tx.process_response_headers().unwrap(),
                modsec::Outcome::Deny {
                    status: 403,
                    rule_id: 209960 + phase
                }
            );
        }
    }
    let rules = modsec::Engine.load("SecRuleEngine On\nSecParseXmlIntoArgs On\nSecAction \"id:209980,phase:1,pass,ctl:requestBodyProcessor=XML\"\nSecRule ARGS:xml.root.fruit \"@streq apple\" \"id:209981,phase:5,deny,status:403\"\n").unwrap();
    // Match the historical native fixture's query-bearing URI; the XML value
    // must remain available to actual phase-five rule dispatch, not only readback.
    let mut tx =
        rules.transaction(Request::with_uri(b"POST", b"/fruit?query=pear").with_request_body(body));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        tx.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        tx.process_response_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        tx.process_response_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        tx.process_logging().unwrap(),
        modsec::Outcome::Deny {
            status: 403,
            rule_id: 209981,
        }
    );
    let args = tx.readback(b"ARGS:xml.root.fruit").unwrap().unwrap();
    println!(
        "XML-STAGES phase-five host readback ARGS:xml.root.fruit={:?}",
        args.iter()
            .map(|arg| (arg.key, arg.bytes.as_ref()))
            .collect::<Vec<_>>()
    );
    let rules = modsec::Engine
        .load("SecRuleEngine On\nSecParseXmlIntoArgs OnlyArgs\nSecAction \"id:209970,phase:1,pass,ctl:requestBodyProcessor=XML\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"POST", b"/fruit").with_request_body(body));
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    tx.process_response_headers().unwrap();
    tx.process_response_body().unwrap();
    tx.process_logging().unwrap();
    let args = tx.readback(b"ARGS:xml.root.fruit").unwrap().unwrap();
    assert_eq!(args.len(), 1);
    assert_eq!(args[0].bytes.as_ref(), b"apple");
    assert!(
        tx.readback(b"ARGS_POST:xml.root.fruit")
            .unwrap()
            .unwrap()
            .is_empty()
    );

    // `OnlyArgs` suppresses the XML collection rather than the ARG projection.
    // Exercise phase-five dispatch as well as readback, then use a separate
    // transaction whose leaf cannot match to guard against stale collection
    // state leaking between transactions.
    let rules = modsec::Engine
        .load("SecRuleEngine On\nSecAuditEngine Off\nSecParseXmlIntoArgs OnlyArgs\nSecAction \"id:209990,phase:1,pass,nolog,ctl:requestBodyProcessor=XML\"\nSecRule ARGS:xml.root.fruit \"@streq apple\" \"id:209991,phase:5,deny,status:403\"\n")
        .unwrap();
    for (body, expected) in [
        (&b"<root><fruit>apple</fruit></root>"[..], Some(209991)),
        (&b"<root><fruit>pear</fruit></root>"[..], None),
    ] {
        let mut tx =
            rules.transaction(Request::with_uri(b"POST", b"/fruit").with_request_body(body));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            modsec::Outcome::Continue
        );
        assert_eq!(
            tx.process_request_body().unwrap(),
            modsec::Outcome::Continue
        );
        assert_eq!(
            tx.process_response_headers().unwrap(),
            modsec::Outcome::Continue
        );
        assert_eq!(
            tx.process_response_body().unwrap(),
            modsec::Outcome::Continue
        );
        assert_eq!(
            tx.process_logging().unwrap(),
            expected.map_or(modsec::Outcome::Continue, |rule_id| modsec::Outcome::Deny {
                status: 403,
                rule_id,
            })
        );
        let values = tx.readback(b"ARGS:xml.root.fruit").unwrap().unwrap();
        assert_eq!(values.len(), 1);
        assert_eq!(
            values[0].bytes.as_ref(),
            if expected.is_some() {
                &b"apple"[..]
            } else {
                &b"pear"[..]
            }
        );
    }
}

#[test]
fn retained_phase_two_logdata_expands_query_and_selected_json_arguments() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRequestBodyAccess On
SecRequestBodyNoFilesLimit 16
SecRule REQUEST_HEADERS:Content-Type "@streq application/json" "id:1318101,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON"
SecAction "id:1318102,phase:2,pass,log,msg:'snapshot',logdata:'q=[%{ARGS:q}];fruit=[%{ARGS:json.fruit}];missing=[%{ARGS:missing}]'"
"#,
        )
        .unwrap();
    for (content_type, body, expected) in [
        (
            &b"application/json"[..],
            &br#"{"fruit":"apple"}"#[..],
            "q=[plum];fruit=[];missing=[]",
        ),
        (
            &b"application/json"[..],
            &br#"{"fruit":"pear"}"#[..],
            "q=[plum];fruit=[pear];missing=[]",
        ),
        (
            &b"application/json"[..],
            &br#"{"fruit":"fig"}"#[..],
            "q=[plum];fruit=[fig];missing=[]",
        ),
        (
            &b"text/plain"[..],
            &br#"{"fruit":"pear"}"#[..],
            "q=[plum];fruit=[];missing=[]",
        ),
    ] {
        let content_length = body.len().to_string();
        let headers = [
            Header {
                name: b"Content-Type",
                value: content_type,
            },
            Header {
                name: b"Content-Length",
                value: content_length.as_bytes(),
            },
        ];
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/fruit?q=plum")
                .with_headers(&headers)
                .with_request_body(body),
        );
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        assert_eq!(tx.messages()[0].rule_id, 1318102);
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some(expected));
    }
}

#[test]
fn explicit_json_processor_obeys_no_files_limit_and_is_transaction_local() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRequestBodyAccess On\n",
        "SecRequestBodyLimit 100\n",
        "SecRequestBodyNoFilesLimit 13\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:98120,phase:1,pass,ctl:requestBodyProcessor=JSON\"\n",
        "SecAction \"id:98123,phase:2,pass,log,msg:'processor error snapshot',logdata:'%{REQBODY_PROCESSOR_ERROR}'\"\n",
        "SecRule REQBODY_ERROR \"@eq 1\" \"id:98121,phase:2,deny,status:409\"\n",
        "SecRule ARGS:json.label \"@streq x\" \"id:98122,phase:2,deny,status:418\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    // Same ordinary JSON field, with harmless JSON whitespace to vary encoded length.
    for (body, over) in [
        (br#"{"label":"x"}"#.as_slice(), false),
        (br#"{ "label":"x"}"#, true),
    ] {
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(body),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let result = tx.process_request_body().unwrap();
        if over {
            assert_eq!(
                result,
                Outcome::Deny {
                    status: 409,
                    rule_id: 98121
                }
            );
            assert!(
                tx.request_body_arguments()
                    .is_none_or(|args| args.is_empty())
            );
            assert_eq!(
                tx.request_body_error_message(),
                Some("Request body excluding files is bigger than the maximum expected.")
            );
        } else {
            assert_eq!(
                result,
                Outcome::Deny {
                    status: 418,
                    rule_id: 98122
                }
            );
            assert!(!tx.request_body_error());
            assert_eq!(tx.request_body_error_message(), None);
            assert_eq!(
                tx.messages()
                    .iter()
                    .find(|m| m.rule_id == 98123)
                    .unwrap()
                    .logdata
                    .as_deref(),
                Some("0")
            );
        }
    }
    let mut fresh = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(br#"{"label":"x"}"#),
    );
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        fresh.process_request_body().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 98122
        }
    );
    assert_eq!(fresh.request_body_error_message(), None);
}

#[test]
fn json_no_files_limit_retains_measured_error_message_without_changing_parser_policy() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRequestBodyAccess On\n",
        "SecRequestBodyLimit 100\n",
        "SecRequestBodyNoFilesLimit 16\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:98124,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\n",
        "SecRule REQBODY_ERROR \"@eq 1\" \"id:98125,phase:2,pass,log,msg:'body error',logdata:%{REQBODY_ERROR_MSG}\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:98126,phase:2,pass,log,msg:'processor snapshot',logdata:'%{REQBODY_PROCESSOR}|%{REQBODY_PROCESSOR_ERROR}'\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    for (body, is_over) in [
        (br#"{"fruit":"pear"}"#.as_slice(), false),
        (br#"{"fruit":"peach"}"#, true),
    ] {
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(body),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.request_body_error(), is_over);
        assert_eq!(
            tx.messages()
                .iter()
                .find(|m| m.rule_id == 98126)
                .map(|m| m.logdata.as_deref()),
            Some(Some(if is_over { "JSON|" } else { "JSON|0" }))
        );
        assert_eq!(
            tx.request_body_error_message(),
            is_over.then_some("Request body excluding files is bigger than the maximum expected.")
        );
        let message = tx.messages().iter().find(|m| m.rule_id == 98125);
        assert_eq!(message.is_some(), is_over);
        if is_over {
            assert_eq!(
                message.and_then(|m| m.logdata.as_deref()),
                Some("Request body excluding files is bigger than the maximum expected.")
            );
            assert!(
                tx.request_body_arguments()
                    .is_none_or(|args| args.is_empty())
            );
        } else {
            assert!(message.is_none());
            assert_eq!(
                tx.request_body_arguments()
                    .and_then(|args| args.first())
                    .map(|a| a.value.as_bytes()),
                Some(&b"pear"[..])
            );
        }
    }
    // A fresh ordinary request remains unaffected by the prior over-cap diagnostic.
    let mut fresh = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(br#"{"fruit":"pear"}"#),
    );
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.process_request_body().unwrap(), Outcome::Continue);
    assert!(!fresh.request_body_error());
    assert_eq!(fresh.request_body_error_message(), None);
}

#[test]
fn json_no_files_policy_failure_is_directly_consumable_without_host_intervention() {
    // Keep the request-body policy signal separate from parser status and from
    // host blocking: a valid JSON document over the no-files cap is not parsed,
    // but the ordinary REQBODY_ERROR variable remains visible to later rules.
    let rules = Engine
        .load(include_str!(
            "../../../verification/gaps/t1318/reqbody-error-native.conf"
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    for (body, expected) in [
        (br#"{"fruit":"pear"}"#.as_slice(), false),
        (br#"{"fruit":"peach"}"#, true),
        // Same byte length as peach, but a distinct selected JSON value.
        (br#"{"fruit":"grape"}"#, true),
    ] {
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(body),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.request_body_error(), expected);
        let phase2 = tx
            .messages()
            .iter()
            .find(|message| message.rule_id == 139002);
        assert!(phase2.is_some());
        if expected {
            assert_eq!(
                tx.message_logdata_bytes(0),
                Some(b"error=1;message=Request body excluding files is bigger than the maximum expected.".as_slice())
            );
            assert!(
                tx.request_body_arguments()
                    .is_none_or(|args| args.is_empty())
            );
        } else {
            assert_eq!(
                tx.message_logdata_bytes(0),
                Some(b"error=0;message=".as_slice())
            );
            assert_eq!(
                tx.request_body_arguments()
                    .and_then(|args| args.first())
                    .map(|argument| argument.value.as_bytes()),
                Some(&b"pear"[..])
            );
        }
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages()
                .iter()
                .any(|message| message.rule_id == 139005),
            expected
        );
    }

    // Raising the policy cap to exactly the shared 17-byte peach/grape
    // documents is a boundary control: both are accepted and report false.
    let cap17_rules = Engine
        .load(
            &include_str!("../../../verification/gaps/t1318/reqbody-error-native.conf").replace(
                "SecRequestBodyNoFilesLimit 16",
                "SecRequestBodyNoFilesLimit 17",
            ),
        )
        .unwrap();
    for body in [br#"{"fruit":"peach"}"#.as_slice(), br#"{"fruit":"grape"}"#] {
        let mut tx = cap17_rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(body),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert!(!tx.request_body_error());
        assert_eq!(
            tx.message_logdata_bytes(0),
            Some(b"error=0;message=".as_slice())
        );
    }

    // Before body inspection there is no body-policy decision to project as
    // REQBODY_ERROR; it is not equivalent to a recorded false decision.
    let mut untouched = rules.transaction(Request::new("POST"));
    assert!(untouched.request_body_decision().is_none());
    assert!(!untouched.request_body_error());
    assert_eq!(
        untouched.process_request_headers().unwrap(),
        Outcome::Continue
    );
    // Without the JSON selector, the same valid oversized bytes are not
    // inspected under the JSON no-files policy.
    let plain_headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let mut unselected = rules.transaction(
        Request::new("POST")
            .with_headers(&plain_headers)
            .with_request_body(br#"{"fruit":"peach"}"#),
    );
    assert_eq!(
        unselected.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert!(unselected.request_body_decision().is_none());
    assert!(!unselected.request_body_error());
}

#[test]
fn request_body_marker_collection_counts_compile_and_match() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRequestBodyAccess On\n\
             SecRule REQUEST_HEADERS:Content-Type \"@streq application/json\" \"id:98130,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\n\
             SecRule &REQBODY_ERROR \"@eq 1\" \"id:98131,phase:1,pass,log,msg:'error count'\"\n\
             SecRule &REQBODY_PROCESSOR_ERROR \"@eq 1\" \"id:98132,phase:1,pass,log,msg:'processor error count'\"\n\
             SecRule &REQBODY_PROCESSOR \"@eq 1\" \"id:98133,phase:1,pass,log,msg:'processor count'\"\n",
        )
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(br#"{"fruit":"peach"}"#),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let ids: Vec<_> = tx
        .messages()
        .iter()
        .map(|message| message.rule_id)
        .collect();
    assert!(ids.contains(&98131), "REQBODY_ERROR count: {ids:?}");
    assert!(
        ids.contains(&98132),
        "REQBODY_PROCESSOR_ERROR count: {ids:?}"
    );
    assert!(ids.contains(&98133), "REQBODY_PROCESSOR count: {ids:?}");
}

#[test]
fn reqbody_error_direct_scalar_is_present_empty_before_body_inspection() {
    let rules = Engine.load(
        "SecRuleEngine On\nSecRequestBodyAccess On\n\
         SecRule REQUEST_HEADERS:Content-Type \"@streq application/json\" \"id:98134,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\n\
         SecRule REQBODY_ERROR \"@streq %{TX.never_assigned}\" \"id:98135,phase:1,pass,log,msg:'empty'\"\n\
         SecRule REQBODY_ERROR \"@streq 0\" \"id:98136,phase:1,pass,log,msg:'zero'\"\n\
         SecRule REQBODY_ERROR \"@streq 0\" \"id:98137,phase:2,pass,log,msg:'later-zero'\"\n",
    ).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(br#"{"fruit":"fig"}"#),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let phase_one: Vec<_> = tx.messages().iter().map(|m| m.rule_id).collect();
    assert!(
        phase_one.contains(&98135),
        "present empty scalar: {phase_one:?}"
    );
    assert!(
        !phase_one.contains(&98136),
        "must not expose premature zero: {phase_one:?}"
    );
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
}

#[test]
fn reqbody_error_visibility_preserves_phase_lifecycle_and_body_controls() {
    let mut config = String::from(
        "SecRuleEngine On\nSecRequestBodyAccess On\nSecRequestBodyLimit 1024\nSecRequestBodyNoFilesLimit 16\n\
         SecRule REQUEST_HEADERS:Content-Type \"@streq application/json\" \"id:98200,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\n",
    );
    for (phase, base) in [(1, 98210), (2, 98220), (5, 98230)] {
        config.push_str(&format!(
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:{base},phase:{phase},pass,log,msg:'snapshot',logdata:'body=[%{{REQBODY_ERROR}}];proc=[%{{REQBODY_PROCESSOR_ERROR}}];selected=[%{{REQBODY_PROCESSOR}}]'\n\
             SecRule REQBODY_ERROR \"@streq 0\" \"id:{},phase:{phase},pass,log,msg:'body-zero'\"\n\
             SecRule REQBODY_ERROR \"@streq 1\" \"id:{},phase:{phase},pass,log,msg:'body-one'\"\n\
             SecRule REQBODY_ERROR \"@streq %{{TX.not_set}}\" \"id:{},phase:{phase},pass,log,msg:'body-empty'\"\n\
             SecRule &REQBODY_ERROR \"@eq 1\" \"id:{},phase:{phase},pass,log,msg:'body-count-one'\"\n\
             SecRule REQBODY_PROCESSOR_ERROR \"@streq 0\" \"id:{},phase:{phase},pass,log,msg:'proc-zero'\"\n\
             SecRule REQBODY_PROCESSOR_ERROR \"@streq 1\" \"id:{},phase:{phase},pass,log,msg:'proc-one'\"\n\
             SecRule REQBODY_PROCESSOR_ERROR \"@streq %{{TX.not_set}}\" \"id:{},phase:{phase},pass,log,msg:'proc-empty'\"\n\
             SecRule &REQBODY_PROCESSOR_ERROR \"@eq 1\" \"id:{},phase:{phase},pass,log,msg:'proc-count-one'\"\n",
            base+1,base+2,base+3,base+4,base+5,base+6,base+7,base+8
        ));
    }
    let rules = Engine.load(&config).unwrap();
    for (label, body, expect_error) in [
        ("15-byte fig", &br#"{"peach":"fig"}"#[..], false),
        ("16-byte pear", &br#"{"peach":"pear"}"#[..], false),
        ("17-byte grape", &br#"{"peach":"grape"}"#[..], true),
        ("fresh 15-byte fig", &br#"{"peach":"fig"}"#[..], false),
        ("berry control", &br#"{"berry":"fig"}"#[..], false),
    ] {
        let len = body.len().to_string();
        let headers = [
            Header {
                name: b"Content-Type",
                value: b"application/json",
            },
            Header {
                name: b"Content-Length",
                value: len.as_bytes(),
            },
        ];
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/fruit?q=plum")
                .with_protocol(b"HTTP/1.1")
                .with_headers(&headers)
                .with_request_body(body),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let messages = tx.messages();
        let ids: Vec<_> = messages.iter().map(|m| m.rule_id).collect();
        assert!(
            ids.contains(&98213),
            "{label}: phase-1 direct empty: {ids:?}"
        );
        assert!(
            ids.contains(&98217),
            "{label}: phase-1 processor empty: {ids:?}"
        );
        assert!(
            ids.contains(&98214),
            "{label}: phase-1 body count is one: {ids:?}"
        );
        assert!(
            ids.contains(&98218),
            "{label}: phase-1 processor count is one: {ids:?}"
        );
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        let final_ids: Vec<_> = tx.messages().iter().map(|m| m.rule_id).collect();
        for (phase_base, body_rule, processor_rule) in [
            (
                98220,
                if expect_error { 98222 } else { 98221 },
                if expect_error { 98227 } else { 98225 },
            ),
            (
                98230,
                if expect_error { 98232 } else { 98231 },
                if expect_error { 98237 } else { 98235 },
            ),
        ] {
            assert!(
                final_ids.contains(&body_rule),
                "{label}: phase {phase_base} direct flag rule {body_rule}: {final_ids:?}"
            );
            assert!(
                final_ids.contains(&(phase_base + 4)),
                "{label}: phase {phase_base} retained direct-value cardinality is one: {final_ids:?}"
            );
            assert!(
                final_ids.contains(&processor_rule),
                "{label}: phase {phase_base} processor direct value: {final_ids:?}"
            );
            assert!(
                final_ids.contains(&(phase_base + 8)),
                "{label}: phase {phase_base} retained processor cardinality is one: {final_ids:?}"
            );
        }
        for phase_base in [98210, 98220, 98230] {
            let snapshot = tx
                .messages()
                .iter()
                .find(|m| m.rule_id == phase_base)
                .unwrap();
            let logdata = snapshot.logdata.as_deref().unwrap();
            let expected_frame = if phase_base == 98210 {
                "body=[];proc=[];selected=[JSON]"
            } else if expect_error {
                "body=[1];proc=[];selected=[JSON]"
            } else {
                "body=[0];proc=[0];selected=[JSON]"
            };
            assert!(
                logdata.contains(expected_frame),
                "{label}: expected literal framed value {expected_frame:?}, got {logdata:?}"
            );
        }
    }
}

#[test]
fn delimited_flag_reference_macro_expansion_is_not_the_scalar_readback() {
    // Historical pre-fix output is retained under verification/gaps/t1427;
    // paired native output demonstrated that this fails during loading.
    let error = Engine
        .load(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:98250,phase:1,pass,log,msg:'delimited-ref',logdata:'body=[%{&REQBODY_ERROR}];processor=[%{&REQBODY_PROCESSOR_ERROR}]'\n",
        )
        .expect_err("native v3.0.17 rejects count selectors in retained text at load");
    assert_eq!(error.kind(), LoadErrorKind::Syntax);
    assert_eq!(error.line(), 2);
    assert!(error.to_string().contains("count selectors"));
}

#[test]
fn over_cap_selected_json_sets_error_without_automatic_host_rejection() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRequestBodyAccess On\n\
             SecRequestBodyLimit 100\nSecRequestBodyNoFilesLimit 13\n\
             SecRule REQUEST_HEADERS:Content-Type \"@streq application/json\" \"id:98140,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\n\
             SecRule ARGS:json.label \"@streq x\" \"id:98141,phase:2,deny,status:418\"\n",
        )
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(br#"{ "label":"x"}"#),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    let decision = tx.request_body_decision().unwrap();
    assert!(decision.inbound_data_error());
    assert!(!decision.rejected());
    assert!(
        tx.request_body_arguments()
            .is_none_or(|args| args.is_empty())
    );
    assert!(tx.messages().is_empty());
}

#[test]
fn request_line_and_path_readback_matches_rule_resolver_without_running_phase() {
    use modsec::{RequestVariables, TransactionReadError};
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_LINE \"@streq GET /fruit?x=%2F HTTP/1.1\" \"id:220090,phase:1,pass,nolog,setvar:TX.seen=fruit\"\n"
    )).unwrap();
    let request = Request::with_uri(b"GET", b"/fruit?x=%2F").with_protocol(b"1.1");
    let resolved_values: Vec<_> = [
        b"REQUEST_LINE".as_slice(),
        b"REQUEST_FILENAME",
        b"REQUEST_BASENAME",
    ]
    .iter()
    .map(|selector| {
        RequestVariables::resolve(&request, selector)
            .unwrap()
            .remove(0)
    })
    .collect();
    let mut tx = rules.transaction(request);
    for (index, (selector, expected)) in [
        (
            b"REQUEST_LINE".as_slice(),
            b"GET /fruit?x=%2F HTTP/1.1".as_slice(),
        ),
        (b"REQUEST_FILENAME", b"/fruit"),
        (b"REQUEST_BASENAME", b"fruit"),
    ]
    .iter()
    .enumerate()
    {
        let got = tx.readback(selector).unwrap().unwrap();
        assert_eq!(got[0].bytes.as_ref(), *expected);
        assert_eq!(got[0].bytes, resolved_values[index].bytes);
    }
    assert_eq!(
        tx.readback(b"REQUEST_BASENAME:fruit"),
        Err(TransactionReadError::UnsupportedSelector(
            b"REQUEST_BASENAME:fruit".to_vec()
        ))
    );
    assert_eq!(
        tx.readback(b"REQUEST_LINE:fruit"),
        Err(TransactionReadError::UnsupportedSelector(
            b"REQUEST_LINE:fruit".to_vec()
        ))
    );
    assert!(tx.readback(b"TX:seen").unwrap().is_none());
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.readback(b"TX:seen").unwrap().unwrap()[0].bytes.as_ref(),
        b"fruit"
    );

    // Processed request state remains local to its transaction: a fresh
    // transaction has neither the prior TX value nor the prior request path.
    let fresh = rules.transaction(Request::with_uri(b"GET", b"/pear").with_protocol(b"1.0"));
    assert!(fresh.readback(b"TX:seen").unwrap().is_none());
    assert_eq!(
        fresh.readback(b"REQUEST_LINE").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"GET /pear HTTP/1.0"
    );
    assert_eq!(
        fresh.readback(b"REQUEST_FILENAME").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"/pear"
    );

    let explicit = Request::with_uri(b"GET", b"/ignored").with_request_line(b"RAW supplied line");
    let tx = rules.transaction(explicit);
    assert_eq!(
        tx.readback(b"REQUEST_LINE").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"RAW supplied line"
    );
    assert!(matches!(
        tx.readback(b"REQUEST_LINE").unwrap().unwrap()[0].bytes,
        std::borrow::Cow::Borrowed(_)
    ));
    assert_eq!(
        tx.readback(b"REQUEST_FILENAME").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"/ignored"
    );
    assert_eq!(
        tx.readback(b"REQUEST_BASENAME").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"ignored"
    );
    let root = rules.transaction(Request::with_uri(b"GET", b"/").with_protocol(b"HTTP/2"));
    assert_eq!(
        root.readback(b"REQUEST_LINE").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"GET / HTTP/2"
    );
    assert_eq!(root.readback(b"REQUEST_BASENAME").unwrap(), None);
    let protocol_less = rules.transaction(Request::with_uri(b"GET", b"/plum"));
    assert_eq!(protocol_less.readback(b"REQUEST_LINE").unwrap(), None);
    assert_eq!(
        protocol_less
            .readback(b"REQUEST_FILENAME")
            .unwrap()
            .unwrap()[0]
            .bytes
            .as_ref(),
        b"/plum"
    );
    assert_eq!(
        protocol_less
            .readback(b"REQUEST_BASENAME")
            .unwrap()
            .unwrap()[0]
            .bytes
            .as_ref(),
        b"plum"
    );
    let trailing = rules.transaction(Request::with_uri(b"GET", b"/fruit/").with_protocol(b"2"));
    assert_eq!(trailing.readback(b"REQUEST_BASENAME").unwrap(), None);
    let encoded = rules.transaction(Request::with_uri(b"GET", b"/fr%75it?x=1"));
    assert_eq!(
        encoded.readback(b"REQUEST_FILENAME").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"/fruit"
    );
}

#[test]
fn transformed_bare_args_names_keeps_original_field_identity() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRequestBodyAccess On\nSecRule ARGS_NAMES \"@streq rambutan\" \"id:224700,phase:1,pass,log,t:none,t:lowercase,msg:rambutan,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.saved=%{MATCHED_VAR_NAME}\"\nSecRule TX:saved \"@streq ARGS_NAMES:RamBuTan\" \"id:224701,phase:3,pass,log,t:none,setvar:tx.witness=native,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\nSecRule TX:saved \"@streq ARGS_NAMES:rambutan\" \"id:224702,phase:3,pass,log,t:none,setvar:tx.witness=rust,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n")
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/orchard?RamBuTan=rose")
            .with_headers(&headers)
            .with_request_body(b"Fig=amber"),
    );
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    tx.process_response_headers().unwrap();
    tx.process_response_body().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(
        tx.readback(b"TX:saved").unwrap().unwrap()[0].bytes.as_ref(),
        b"ARGS_NAMES:RamBuTan"
    );
    assert_eq!(
        tx.readback(b"TX:witness").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"native"
    );
}

#[test]
fn transformed_bare_args_names_retains_last_successful_field_identity() {
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_NAMES \"@streq rambutan\" \"id:225009,phase:1,pass,nolog,t:none,t:lowercase,setvar:tx.saved=%{MATCHED_VAR_NAME}\"\nSecRule TX:saved \"@streq ARGS_NAMES:rambutan\" \"id:225013,phase:3,pass,nolog,setvar:tx.witness=native\"\nSecRule TX:saved \"@streq ARGS_NAMES:RAMBUTAN\" \"id:225012,phase:3,pass,nolog,setvar:tx.witness=rust\"\n").unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(
            b"POST",
            b"/orchard?RAMBUTAN=ROSE&RamBuTan=rose&rambutan=red",
        )
        .with_headers(&headers)
        .with_request_body(b"rambutan=ROSE&RamBuTan=rose&RAMBUTAN=red"),
    );
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    tx.process_response_headers().unwrap();
    assert_eq!(
        tx.readback(b"TX:saved").unwrap().unwrap()[0].bytes.as_ref(),
        b"ARGS_NAMES:rambutan"
    );
    assert_eq!(
        tx.readback(b"TX:witness").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"native"
    );
}

#[test]
fn repair_preserves_bare_fruit_name_identity_without_intervention() {
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_GET_NAMES \"@streq fruit\" \"id:213581,phase:1,pass,nolog,setvar:TX.get=%{MATCHED_VAR_NAME}\"\nSecRule TX:get \"@streq ARGS_GET_NAMES:fruit\" \"id:213582,phase:1,pass,nolog,setvar:TX.get_seen=yes\"\nSecRule ARGS_POST_NAMES \"@streq fruit\" \"id:213583,phase:2,pass,nolog,setvar:TX.post=%{MATCHED_VAR_NAME}\"\nSecRule TX:post \"@streq ARGS_POST_NAMES:fruit\" \"id:213584,phase:2,pass,log,msg:fruit,setvar:TX.post_seen=yes\"\n").unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/?fruit=pear")
            .with_headers(&headers)
            .with_request_body(b"fruit=apple"),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.tx_get("get").unwrap(),
        Some(b"ARGS_GET_NAMES:fruit".as_slice())
    );
    assert_eq!(tx.tx_get("get_seen").unwrap(), Some(b"yes".as_slice()));
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.tx_get("post").unwrap(),
        Some(b"ARGS_POST_NAMES:fruit".as_slice())
    );
    assert_eq!(tx.tx_get("post_seen").unwrap(), Some(b"yes".as_slice()));
    assert_eq!(
        tx.messages().iter().filter(|m| m.rule_id == 213584).count(),
        1
    );
}

#[test]
fn integrated_fruit_starter_preserves_transformed_name_identity() {
    let rules = Engine.load(r#"SecRuleEngine On
SecRule ARGS_NAMES "@streq rambutan" "id:2135910,phase:1,pass,nolog,t:none,t:lowercase,setvar:tx.before=%{MATCHED_VAR_NAME}"
SecRule REQUEST_METHOD "@streq GET" "id:2135911,phase:1,pass,nolog,setvar:tx.n=0,setvar:tx.child=0"
SecRule ARGS_GET:harvest "@rx ^(Guava|guava)$" "id:2135912,phase:1,pass,log,msg:parent,multiMatch,t:none,t:lowercase,capture,setvar:tx.n=+1,chain"
SecRule REQUEST_METHOD "@streq GET" "t:none,setvar:tx.child=+1,chain"
SecRule ARGS_GET:gate "@streq open" "t:none"
SecRule ARGS_NAMES "@streq rambutan" "id:2135913,phase:1,pass,log,t:none,t:lowercase,msg:fruit,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.after=%{MATCHED_VAR_NAME}"
"#).unwrap();
    for suffix in ["", "&gate=closed", "&gate=open"] {
        let uri =
            format!("/orchard?harvest=Guava&RAMBUTAN=rose&RamBuTan=red&rambutan=amber{suffix}");
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        for key in ["before", "after"] {
            assert_eq!(
                tx.tx_get(key).unwrap(),
                Some(b"ARGS_NAMES:rambutan".as_slice())
            );
        }
        assert_eq!(tx.tx_get("n").unwrap(), Some(b"2".as_slice()));
        assert_eq!(tx.tx_get("child").unwrap(), Some(b"1".as_slice()));
        assert_eq!(
            tx.messages()
                .iter()
                .filter(|m| m.rule_id == 2135912)
                .count(),
            2
        );
        assert_eq!(
            tx.messages()
                .iter()
                .find(|m| m.rule_id == 2135913)
                .unwrap()
                .logdata
                .as_deref(),
            Some("ARGS_NAMES:rambutan=rambutan")
        );
    }
}

#[test]
fn integrated_fruit_starter_preserves_empty_resource_fallback() {
    let rules = Engine.load(r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:2135920,phase:1,pass,nolog,setvar:resource.fruit=fig"
SecRule REQUEST_METHOD "@streq GET" "id:2135921,phase:1,pass,nolog,initcol:resource=%{TX.missing},setvar:tx.n=0,setvar:tx.child=0"
SecRule ARGS_GET:harvest "@rx ^(Guava|guava)$" "id:2135922,phase:1,pass,log,msg:parent,multiMatch,t:none,t:lowercase,setvar:tx.n=+1,chain"
SecRule REQUEST_METHOD "@streq GET" "t:none,setvar:tx.child=+1,chain"
SecRule ARGS_GET:gate "@streq open" "t:none"
SecRule RESOURCE:fruit "@streq fig" "id:2135923,phase:1,pass,log,msg:fig,setvar:tx.fruit=fig"
SecRule &RESOURCE:fruit "@eq 1" "id:2135924,phase:1,pass,nolog,setvar:tx.count=one"
"#).unwrap();
    let mut writer = rules.transaction(Request::new("POST"));
    assert_eq!(writer.process_request_headers().unwrap(), Outcome::Continue);
    for suffix in ["", "&gate=closed", "&gate=open"] {
        let uri = format!("/orchard?harvest=Guava{suffix}");
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.resource_collection_key(), Some(""));
        assert_eq!(tx.tx_get("n").unwrap(), Some(b"2".as_slice()));
        assert_eq!(tx.tx_get("child").unwrap(), Some(b"1".as_slice()));
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"fig".as_slice()));
        assert_eq!(tx.tx_get("count").unwrap(), Some(b"one".as_slice()));
        assert_eq!(
            tx.messages()
                .iter()
                .filter(|m| m.rule_id == 2135922)
                .count(),
            2
        );
    }
}
#[test]
fn bare_argument_name_effects_replay_each_successful_physical_field_once() {
    let rules = Engine.load("SecRuleEngine On\nSecRequestBodyAccess On\nSecAuditEngine Off\nSecAction \"id:229100,phase:1,pass,nolog,setvar:tx.hits=0\"\nSecRule ARGS_NAMES \"@streq peach\" \"id:229101,phase:2,pass,log,t:none,t:lowercase,msg:fruit,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.hits=+1\"\nSecRule TX:hits \"@eq 5\" \"id:229102,phase:3,pass,log,msg:fruit,logdata:'%{TX.hits}'\"\nSecRule TX:hits \"@eq 1\" \"id:229103,phase:3,pass,log,msg:fruit,logdata:'%{TX.hits}'\"\n").unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/basket?PeAcH=pear&PeAcH=plum&PeAcH=fig")
            .with_headers(&headers)
            .with_request_body(b"PeAcH=pear&PeAcH=plum"),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.readback(b"TX:hits").unwrap().unwrap()[0].bytes.as_ref(),
        b"5"
    );
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    let ids: Vec<_> = tx.messages().iter().map(|m| m.rule_id).collect();
    assert_eq!(ids, [229101, 229102]);
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("ARGS_NAMES:PeAcH=peach")
    );
    assert_eq!(tx.messages()[1].logdata.as_deref(), Some("5"));

    let mut negative = rules.transaction(
        Request::with_uri(b"POST", b"/basket?Pear=peach")
            .with_headers(&headers)
            .with_request_body(b"Fig=peach"),
    );
    negative.process_request_headers().unwrap();
    negative.process_request_body().unwrap();
    assert_eq!(
        negative.readback(b"TX:hits").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"0"
    );
    negative.process_response_headers().unwrap();
    assert!(negative.messages().is_empty());
}

#[test]
fn bare_argument_name_effects_group_repeated_physical_names_stably() {
    let rules = Engine.load("SecRuleEngine On\nSecRequestBodyAccess On\nSecAuditEngine Off\nSecAction \"id:237170,phase:1,pass,nolog,setvar:tx.hits=0,setvar:tx.saved=empty,setvar:tx.trace=seed\"\nSecRule ARGS_NAMES \"@rx ^(nectarine|nashi)$\" \"id:237171,phase:2,pass,log,t:none,msg:fruit,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.hits=+1,setvar:tx.saved=%{MATCHED_VAR_NAME},setvar:tx.trace=%{tx.trace}/%{MATCHED_VAR_NAME}\"\nSecRule TX:hits \"@ge 0\" \"id:237172,phase:3,pass,log,msg:later,logdata:'%{TX.hits}|%{TX.saved}|%{TX.trace}'\"\n").unwrap();
    for (uri, saved, trace, fruit) in [
        (
            b"/grove?nectarine=pear&nashi=fig&nectarine=plum".as_slice(),
            b"ARGS_NAMES:nashi".as_slice(),
            "3|ARGS_NAMES:nashi|seed/ARGS_NAMES:nectarine/ARGS_NAMES:nectarine/ARGS_NAMES:nashi",
            "ARGS_NAMES:nashi=nashi",
        ),
        (
            b"/grove?nashi=plum&nectarine=pear&nashi=fig".as_slice(),
            b"ARGS_NAMES:nectarine".as_slice(),
            "3|ARGS_NAMES:nectarine|seed/ARGS_NAMES:nashi/ARGS_NAMES:nashi/ARGS_NAMES:nectarine",
            "ARGS_NAMES:nectarine=nectarine",
        ),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        assert_eq!(
            tx.readback(b"TX:hits").unwrap().unwrap()[0].bytes.as_ref(),
            b"3"
        );
        assert_eq!(
            tx.readback(b"TX:saved").unwrap().unwrap()[0].bytes.as_ref(),
            saved
        );
        tx.process_response_headers().unwrap();
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            [237171, 237172]
        );
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some(fruit));
        assert_eq!(tx.messages()[1].logdata.as_deref(), Some(trace));
    }
}

#[test]
fn literal_argument_name_selector_retains_first_physical_spelling() {
    let rules = Engine.load("SecRuleEngine On\nSecRequestBodyAccess On\nSecAuditEngine Off\nSecRule ARGS_NAMES:PeAcH \"@streq peach\" \"id:229110,phase:1,pass,log,t:none,t:lowercase,msg:fruit,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.saved=%{MATCHED_VAR_NAME},setvar:tx.hits=+1,setvar:tx.effect=%{MATCHED_VAR_NAME}\"\nSecRule TX:saved \"@streq ARGS_NAMES:PEACH\" \"id:229111,phase:3,pass,log,t:none,msg:fruit,logdata:'%{TX.saved}'\"\nSecRule TX:saved \"@streq ARGS_NAMES:PeAcH\" \"id:229112,phase:3,pass,log,t:none,msg:fruit,logdata:'%{TX.saved}'\"\nSecRule TX:saved \"@streq ARGS_NAMES:Peach\" \"id:229113,phase:3,pass,log,t:none,msg:fruit,logdata:'%{TX.saved}'\"\n").unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/basket?PEACH=pear&Peach=fig")
            .with_headers(&headers)
            .with_request_body(b"Fig=plum"),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.readback(b"TX:saved").unwrap().unwrap()[0].bytes.as_ref(),
        b"ARGS_NAMES:PEACH"
    );
    assert_eq!(
        tx.readback(b"TX:hits").unwrap().unwrap()[0].bytes.as_ref(),
        b"2"
    );
    assert_eq!(
        tx.readback(b"TX:effect").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"ARGS_NAMES:PEACH"
    );
    tx.process_request_body().unwrap();
    tx.process_response_headers().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [229110, 229111]
    );
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("ARGS_NAMES:PEACH=peach")
    );

    // Reversing the two query occurrences changes the retained physical
    // identity: the native keyed-name effect order leaves the first query
    // occurrence in TX, not the literal selector spelling or transformed value.
    let mut reversed = rules.transaction(
        Request::with_uri(b"POST", b"/basket?Peach=fig&PEACH=pear")
            .with_headers(&headers)
            .with_request_body(b"Fig=plum"),
    );
    reversed.process_request_headers().unwrap();
    assert_eq!(
        reversed.readback(b"TX:saved").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"ARGS_NAMES:Peach"
    );
    assert_eq!(
        reversed.readback(b"TX:hits").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"2"
    );
    assert_eq!(
        reversed.readback(b"TX:effect").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"ARGS_NAMES:Peach"
    );
    reversed.process_request_body().unwrap();
    reversed.process_response_headers().unwrap();
    assert_eq!(
        reversed
            .messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [229110, 229113]
    );
    assert_eq!(
        reversed.messages()[0].logdata.as_deref(),
        Some("ARGS_NAMES:Peach=peach")
    );

    let mut negative = rules.transaction(
        Request::with_uri(b"POST", b"/basket?Pear=pear")
            .with_headers(&headers)
            .with_request_body(b"Fig=plum"),
    );
    negative.process_request_headers().unwrap();
    assert!(negative.readback(b"TX:saved").unwrap().is_none());
    assert!(negative.readback(b"TX:hits").unwrap().is_none());
    negative.process_request_body().unwrap();
    negative.process_response_headers().unwrap();
    assert!(negative.messages().is_empty());
}
// Keep the historically selectable request-fields target as the shared binary
// anchor; related suites remain selectable by their module-qualified names.
#[path = "request_header_cookie_suites/cookie_semantics.rs"]
mod cookie_semantics;
#[path = "request_header_cookie_suites/header_candidate_setvar.rs"]
mod header_candidate_setvar;
#[path = "request_header_cookie_suites/header_matched_names.rs"]
mod header_matched_names;
#[path = "request_header_cookie_suites/header_name_selectors.rs"]
mod header_name_selectors;

#[path = "request_fields/bare_name_integration.rs"]
mod bare_name_integration;

#[path = "request_fields/header_garden.rs"]
mod header_garden;

#[path = "request_fields/header_capture_replay.rs"]
mod header_capture_replay;

#[path = "request_fields/form_value_pattern.rs"]
mod form_value_pattern;
#[path = "request_fields/header_name_final.rs"]
mod header_name_final;

#[path = "request_fields/response_garden.rs"]
mod response_garden;

#[path = "request_fields/response_plant.rs"]
mod response_plant;

#[path = "request_fields/argument_name_rounds.rs"]
mod argument_name_rounds;

#[path = "request_fields/value_transformation_rounds.rs"]
mod value_transformation_rounds;
