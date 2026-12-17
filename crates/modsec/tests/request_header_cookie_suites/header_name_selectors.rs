use modsec::{Engine, Header, Outcome, Request};

fn request_phase(rule: &str, headers: &[Header<'_>]) -> Outcome {
    let rules = Engine.load(&format!("SecRuleEngine On\n{rule}\n")).unwrap();
    rules
        .transaction(Request::new("GET").with_headers(headers))
        .process_request_headers()
        .unwrap()
}

#[test]
fn keyed_request_header_names_match_name_not_value_and_preserve_presence_duplicates() {
    let headers = [
        Header {
            name: b"X-Fruit",
            value: b"plum",
        },
        Header {
            name: b"x-fruit",
            value: b"pear",
        },
        Header {
            name: b"X-Other",
            value: b"X-Fruit",
        },
    ];
    assert_eq!(
        request_phase(
            r#"SecRule REQUEST_HEADERS_NAMES:X-FRUIT "@streq X-Fruit" "id:63801,phase:1,deny,status:451""#,
            &headers
        ),
        Outcome::Deny {
            status: 451,
            rule_id: 63801
        }
    );
    assert_eq!(
        request_phase(
            r#"SecRule &REQUEST_HEADERS_NAMES:x-fruit "@eq 2" "id:63802,phase:1,deny,status:452""#,
            &headers
        ),
        Outcome::Deny {
            status: 452,
            rule_id: 63802
        }
    );
    assert_eq!(
        request_phase(
            r#"SecRule REQUEST_HEADERS_NAMES:X-Missing "@streq X-Missing" "id:63803,phase:1,deny""#,
            &headers
        ),
        Outcome::Continue
    );
    assert_eq!(
        request_phase(
            r#"SecRule REQUEST_HEADERS_NAMES:X-Fruit "@streq pear" "id:63804,phase:1,deny""#,
            &headers
        ),
        Outcome::Continue
    );
    assert_eq!(
        request_phase(
            r#"SecRule REQUEST_HEADERS_NAMES:/[/ "@streq x" "id:63805,phase:1,deny""#,
            &headers
        ),
        Outcome::Continue
    );
}

#[test]
fn ordinary_request_header_name_patterns_retain_associated_values_and_effects() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:63810,phase:1,pass,nolog,setvar:TX.trace=seed\"\n",
            "SecRule REQUEST_HEADERS:/^X-((Salak))$/ \"@rx ^(salak|sapote|feijoa)$\" \"id:63811,phase:1,t:lowercase,pass,log,msg:'selected',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:TX.trace=%{TX.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR}\"\n",
            "SecAction \"id:63812,phase:1,pass,log,msg:'effects',logdata:'%{TX.trace}'\"\n",
        ))
        .unwrap();
    for (headers, expected) in [
        (
            [
                Header {
                    name: b"X-Salak",
                    value: b"SaLaK",
                },
                Header {
                    name: b"X-Sapote",
                    value: b"Sapote",
                },
                Header {
                    name: b"X-Salak",
                    value: b"Feijoa",
                },
            ],
            b"seed/REQUEST_HEADERS:X-Salak:salak/REQUEST_HEADERS:X-Salak:feijoa".as_slice(),
        ),
        (
            [
                Header {
                    name: b"X-Salak",
                    value: b"Feijoa",
                },
                Header {
                    name: b"X-Sapote",
                    value: b"Sapote",
                },
                Header {
                    name: b"X-Salak",
                    value: b"Salak",
                },
            ],
            b"seed/REQUEST_HEADERS:X-Salak:feijoa/REQUEST_HEADERS:X-Salak:salak".as_slice(),
        ),
    ] {
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let selected: Vec<_> = tx
            .messages()
            .iter()
            .filter(|m| m.rule_id == 63811)
            .collect();
        assert_eq!(selected.len(), 1, "one retained message for the rule match");
        assert_eq!(tx.messages().last().unwrap().rule_id, 63812);
        assert_eq!(
            tx.message_logdata_bytes(tx.messages().len() - 1),
            Some(expected)
        );
        assert_eq!(tx.tx_get("trace").unwrap(), Some(expected));
    }

    let no_match = [Header {
        name: b"X-Pear",
        value: b"Mango",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&no_match));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages().iter().filter(|m| m.rule_id == 63811).count(),
        0
    );
    assert_eq!(tx.tx_get("trace").unwrap(), Some(b"seed".as_slice()));
}

#[test]
fn ordinary_request_header_names_pattern_replays_effects_in_header_order() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:63820,phase:1,pass,nolog,setvar:TX.trace=seed\"\n",
            "SecRule REQUEST_HEADERS_NAMES:/^X-((Salak))$/ \"@rx ^x-salak$\" \"id:63821,phase:1,t:lowercase,pass,log,msg:'names',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:TX.trace=%{TX.trace}/%{MATCHED_VAR_NAME}:%{MATCHED_VAR}\"\n",
            "SecAction \"id:63822,phase:1,pass,log,msg:'names-effects',logdata:'%{TX.trace}'\"\n",
        ))
        .unwrap();
    let headers = [
        Header {
            name: b"X-Salak",
            value: b"Salak",
        },
        Header {
            name: b"X-Sapote",
            value: b"Sapote",
        },
        Header {
            name: b"x-salak",
            value: b"Feijoa",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let selected: Vec<_> = tx
        .messages()
        .iter()
        .filter(|message| message.rule_id == 63821)
        .collect();
    assert_eq!(selected.len(), 1);
    assert_eq!(tx.messages().last().unwrap().rule_id, 63822);
    assert_eq!(
        tx.message_logdata_bytes(tx.messages().len() - 1),
        Some(
            b"seed/REQUEST_HEADERS_NAMES:X-Salak:x-salak/REQUEST_HEADERS_NAMES:x-salak:x-salak"
                .as_slice()
        )
    );
}

#[test]
fn response_header_name_selector_runs_in_phase_three_and_is_transaction_local() {
    let rules = Engine.load("SecRuleEngine On\nSecRule RESPONSE_HEADERS_NAMES:X-Fruit \"@streq X-Fruit\" \"id:63806,phase:3,deny,status:453\"\n").unwrap();
    let hit_headers = [Header {
        name: b"X-Fruit",
        value: b"pear",
    }];
    let miss_headers = [Header {
        name: b"X-Other",
        value: b"X-Fruit",
    }];
    let mut hit = rules.transaction(Request::new("GET").with_response_headers(&hit_headers));
    assert_eq!(hit.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        hit.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 453,
            rule_id: 63806
        }
    );
    let mut miss = rules.transaction(Request::new("GET").with_response_headers(&miss_headers));
    assert_eq!(miss.process_response_headers().unwrap(), Outcome::Continue);
    let mut absent = rules.transaction(Request::new("GET"));
    assert_eq!(
        absent.process_response_headers().unwrap(),
        Outcome::Continue
    );
}

#[test]
fn response_header_name_whole_collection_exclusion_projects_survivors() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule RESPONSE_HEADERS_NAMES|!RESPONSE_HEADERS_NAMES:X-Omit \"@streq X-Fruit\" \"id:63807,phase:3,pass,log,msg:'fruit-name'\"\n",
    )).unwrap();
    let headers = [
        Header {
            name: b"X-Omit",
            value: b"X-Fruit",
        },
        Header {
            name: b"X-Fruit",
            value: b"plum",
        },
        Header {
            name: b"X-Pear",
            value: b"pear",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert!(tx.messages().iter().any(|message| message.rule_id == 63807));

    // The name value is projected from the key, not an unrelated header value.
    let value_only = [
        Header {
            name: b"X-Omit",
            value: b"X-Fruit",
        },
        Header {
            name: b"X-Pear",
            value: b"X-Fruit",
        },
    ];
    let mut miss = rules.transaction(Request::new("GET").with_response_headers(&value_only));
    assert_eq!(miss.process_response_headers().unwrap(), Outcome::Continue);
    assert!(miss.messages().is_empty());

    // A fresh transaction independently matches another retained key.
    let second = [
        Header {
            name: b"X-Pear",
            value: b"pear",
        },
        Header {
            name: b"X-Omit",
            value: b"X-Fruit",
        },
        Header {
            name: b"X-Fruit",
            value: b"plum",
        },
    ];
    let mut fresh = rules.transaction(Request::new("GET").with_response_headers(&second));
    assert_eq!(fresh.process_response_headers().unwrap(), Outcome::Continue);
    assert!(
        fresh
            .messages()
            .iter()
            .any(|message| message.rule_id == 63807)
    );
}

#[test]
fn keyed_response_header_name_macro_is_retained_and_assignable_only_in_phase_three() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESPONSE_HEADERS_NAMES:x-fRuIt \"@streq X-FRUIT\" \"id:63808,phase:3,pass,log,msg:'response=%{RESPONSE_HEADERS_NAMES:X-Fruit}',logdata:'name=%{RESPONSE_HEADERS_NAMES:X-Fruit}',setvar:TX.response_name=%{RESPONSE_HEADERS_NAMES:X-Fruit}\"\n",
            "SecRule TX:response_name \"@streq X-FRUIT\" \"id:63809,phase:3,pass,logdata:'tx=%{TX.response_name}'\"\n",
        ))
        .unwrap();
    let fruit = [Header {
        name: b"X-FRUIT",
        value: b"plum",
    }];
    let mut hit = rules.transaction(Request::new("GET").with_response_headers(&fruit));
    assert_eq!(hit.process_request_headers().unwrap(), Outcome::Continue);
    assert!(
        hit.messages().is_empty(),
        "phase 3 metadata leaked into phase 1"
    );
    assert_eq!(hit.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(hit.messages().len(), 2);
    assert_eq!(hit.messages()[0].rule_id, 63808);
    assert_eq!(
        hit.messages()[0].message.as_deref(),
        Some("response=X-FRUIT")
    );
    assert_eq!(
        hit.message_logdata_bytes(0),
        Some(b"name=X-FRUIT".as_slice())
    );
    assert_eq!(hit.message_logdata_bytes(1), Some(b"tx=X-FRUIT".as_slice()));

    // A different key whose value happens to look like the requested name must not
    // provide the selected key; absent and different-key transactions stay isolated.
    let other = [Header {
        name: b"X-Other",
        value: b"X-Fruit",
    }];
    let mut miss = rules.transaction(Request::new("GET").with_response_headers(&other));
    assert_eq!(miss.process_response_headers().unwrap(), Outcome::Continue);
    assert!(miss.messages().is_empty());
    let mut absent = rules.transaction(Request::new("GET"));
    assert_eq!(
        absent.process_response_headers().unwrap(),
        Outcome::Continue
    );
    assert!(absent.messages().is_empty());

    let mut fresh = rules.transaction(Request::new("GET").with_response_headers(&fruit));
    assert_eq!(fresh.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        fresh.message_logdata_bytes(0),
        Some(b"name=X-FRUIT".as_slice())
    );
    assert_eq!(
        fresh.message_logdata_bytes(1),
        Some(b"tx=X-FRUIT".as_slice())
    );
}

#[test]
fn bare_header_name_macros_project_first_name_into_retained_text() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:63810,phase:1,pass,log,msg:'req=%{REQUEST_HEADERS_NAMES}',logdata:'req=%{REQUEST_HEADERS_NAMES}',setvar:TX.req=%{REQUEST_HEADERS_NAMES}\"\n",
        "SecAction \"id:63811,phase:3,pass,log,msg:'res=%{RESPONSE_HEADERS_NAMES}',logdata:'res=%{RESPONSE_HEADERS_NAMES}',setvar:TX.res=%{RESPONSE_HEADERS_NAMES}\"\n",
        "SecRule TX.req \"@streq X-First\" \"id:63812,phase:3,pass,logdata:'tx=%{TX.req}'\"\n",
        "SecRule TX.res \"@streq Y-First\" \"id:63813,phase:3,pass,logdata:'tx=%{TX.res}'\"\n",
    )).unwrap();
    let req = [
        Header {
            name: b"X-First",
            value: b"a",
        },
        Header {
            name: b"X-Second",
            value: b"b",
        },
        Header {
            name: b"X-First",
            value: b"c",
        },
    ];
    let res = [
        Header {
            name: b"Y-First",
            value: b"a",
        },
        Header {
            name: b"Y-Second",
            value: b"b",
        },
    ];
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_headers(&req)
            .with_response_headers(&res),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(tx.messages()[0].message.as_deref() == Some("req=X-First"));
    assert_eq!(tx.message_logdata_bytes(0), Some(b"req=X-First".as_slice()));
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert!(
        tx.messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("res=Y-First"))
    );
    assert!(tx.messages().iter().any(|_m| {
        tx.message_logdata_bytes(
            tx.messages()
                .iter()
                .position(|x| x.rule_id == 63813)
                .unwrap(),
        ) == Some(b"tx=Y-First".as_slice())
    }));

    let mut absent = rules.transaction(Request::new("GET"));
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        absent.process_response_headers().unwrap(),
        Outcome::Continue
    );
    assert!(
        absent
            .messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("req="))
    );
    assert!(
        absent
            .messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("res="))
    );

    // Each transaction gets an independent snapshot. This asserts ordinary text
    // interpolation only; it does not assert selector candidate ordering.
    let reversed_req = [
        Header {
            name: b"X-Second",
            value: b"b",
        },
        Header {
            name: b"X-First",
            value: b"a",
        },
    ];
    let mut reversed = rules.transaction(Request::new("GET").with_headers(&reversed_req));
    assert_eq!(
        reversed.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        reversed.messages()[0].message.as_deref(),
        Some("req=X-Second")
    );
    assert_eq!(
        reversed.message_logdata_bytes(0),
        Some(b"req=X-Second".as_slice())
    );

    let fresh_req = [
        Header {
            name: b"X-Fresh",
            value: b"one",
        },
        Header {
            name: b"X-Later",
            value: b"two",
        },
    ];
    let mut fresh = rules.transaction(Request::new("GET").with_headers(&fresh_req));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.messages()[0].message.as_deref(), Some("req=X-Fresh"));
    assert_eq!(
        fresh.message_logdata_bytes(0),
        Some(b"req=X-Fresh".as_slice())
    );
}

#[test]
fn unkeyed_header_name_match_context_keeps_selected_spelling_and_tx_snapshot() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS_NAMES \"@rx (?i)^fruit-\" \"id:63814,phase:1,pass,log,msg:'[%{MATCHED_VAR_NAME}]/[%{MATCHED_VAR}]',setvar:TX.selected=%{MATCHED_VAR}\"\n",
        "SecAction \"id:63815,phase:1,pass,log,msg:'[%{TX.selected}]'\"\n",
        "SecRule RESPONSE_HEADERS_NAMES \"@rx (?i)^fruit-\" \"id:63816,phase:3,pass,log,msg:'[%{MATCHED_VAR_NAME}]/[%{MATCHED_VAR}]',setvar:TX.response_selected=%{MATCHED_VAR}\"\n",
        "SecAction \"id:63817,phase:3,pass,log,msg:'[%{TX.response_selected}]'\"\n",
    )).unwrap();
    let request = [
        Header {
            name: b"Fruit-Pear",
            value: b"Apple",
        },
        Header {
            name: b"fruit-pear",
            value: b"Banana",
        },
    ];
    let response = [
        Header {
            name: b"Fruit-Pear",
            value: b"Apple",
        },
        Header {
            name: b"fruit-pear",
            value: b"Banana",
        },
    ];
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_headers(&request)
            .with_response_headers(&response),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()[0].message.as_deref(),
        Some("[REQUEST_HEADERS_NAMES:fruit-pear]/[fruit-pear]")
    );
    assert_eq!(tx.messages()[1].message.as_deref(), Some("[fruit-pear]"));
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()[2].message.as_deref(),
        Some("[RESPONSE_HEADERS_NAMES:fruit-pear]/[fruit-pear]")
    );
    assert_eq!(tx.messages()[3].message.as_deref(), Some("[fruit-pear]"));

    let reversed = [
        Header {
            name: b"fruit-pear",
            value: b"Banana",
        },
        Header {
            name: b"Fruit-Pear",
            value: b"Apple",
        },
    ];
    let mut reverse_tx = rules.transaction(Request::new("GET").with_headers(&reversed));
    assert_eq!(
        reverse_tx.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        reverse_tx.messages()[0].message.as_deref(),
        Some("[REQUEST_HEADERS_NAMES:Fruit-Pear]/[Fruit-Pear]")
    );
}

#[test]
fn native_study_shared_rules_reproduce_paired_header_case() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/t1523-unkeyed-names/native/rules.conf"
        ))
        .unwrap();
    let request = [
        Header {
            name: b"Fruit-Pear",
            value: b"Apple",
        },
        Header {
            name: b"fruit-pear",
            value: b"Banana",
        },
    ];
    let response = [
        Header {
            name: b"Fruit-Pear",
            value: b"Apple",
        },
        Header {
            name: b"fruit-pear",
            value: b"Banana",
        },
    ];
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_headers(&request)
            .with_response_headers(&response),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let direct = tx.messages().iter().find(|m| m.rule_id == 71130).unwrap();
    assert_eq!(
        direct.message.as_deref(),
        Some("direct=[REQUEST_HEADERS_NAMES:fruit-pear]/[fruit-pear]")
    );
    let later = tx.messages().iter().find(|m| m.rule_id == 71131).unwrap();
    assert_eq!(
        later.message.as_deref(),
        Some("later=[REQUEST_HEADERS_NAMES:fruit-pear]/[fruit-pear]")
    );
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    let direct = tx.messages().iter().find(|m| m.rule_id == 71330).unwrap();
    assert_eq!(
        direct.message.as_deref(),
        Some("direct=[RESPONSE_HEADERS_NAMES:fruit-pear]/[fruit-pear]")
    );
    let later = tx.messages().iter().find(|m| m.rule_id == 71331).unwrap();
    assert_eq!(
        later.message.as_deref(),
        Some("later=[RESPONSE_HEADERS_NAMES:fruit-pear]/[fruit-pear]")
    );
}

#[test]
fn unkeyed_name_candidate_effects_replay_every_request_and_response_match() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS_NAMES \"@rx (?i)^fruit-\" \"id:63830,phase:1,pass,log,msg:'[%{MATCHED_VAR_NAME}]/[%{MATCHED_VAR}]',setvar:'TX.req_trace=%{TX.req_trace}>%{MATCHED_VAR_NAME}~%{MATCHED_VAR}',setvar:TX.req_last=%{MATCHED_VAR}\"\n",
        "SecAction \"id:63831,phase:1,pass,log,msg:'[%{TX.req_trace}]'\"\n",
        "SecRule RESPONSE_HEADERS_NAMES \"@rx (?i)^fruit-\" \"id:63832,phase:3,pass,log,msg:'[%{MATCHED_VAR_NAME}]/[%{MATCHED_VAR}]',setvar:'TX.res_trace=%{TX.res_trace}>%{MATCHED_VAR_NAME}~%{MATCHED_VAR}',setvar:TX.res_last=%{MATCHED_VAR}\"\n",
        "SecAction \"id:63833,phase:3,pass,log,msg:'[%{TX.res_trace}]'\"\n",
    )).unwrap();
    let abc = [
        Header {
            name: b"Fruit-A",
            value: b"not-the-label",
        },
        Header {
            name: b"Fruit-B",
            value: b"also-not-the-label",
        },
        Header {
            name: b"fruit-a",
            value: b"still-not-the-label",
        },
    ];
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_headers(&abc)
            .with_response_headers(&abc),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()[0].message.as_deref(),
        Some("[REQUEST_HEADERS_NAMES:Fruit-B]/[Fruit-B]")
    );
    assert_eq!(tx.tx_get("req_trace").unwrap(), Some(b">REQUEST_HEADERS_NAMES:Fruit-A~Fruit-A>REQUEST_HEADERS_NAMES:fruit-a~fruit-a>REQUEST_HEADERS_NAMES:Fruit-B~Fruit-B".as_slice()));
    assert_eq!(tx.tx_get("req_last").unwrap(), Some(b"Fruit-B".as_slice()));
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()[2].message.as_deref(),
        Some("[RESPONSE_HEADERS_NAMES:Fruit-B]/[Fruit-B]")
    );
    assert_eq!(tx.tx_get("res_trace").unwrap(), Some(b">RESPONSE_HEADERS_NAMES:Fruit-A~Fruit-A>RESPONSE_HEADERS_NAMES:fruit-a~fruit-a>RESPONSE_HEADERS_NAMES:Fruit-B~Fruit-B".as_slice()));
    assert_eq!(tx.tx_get("res_last").unwrap(), Some(b"Fruit-B".as_slice()));

    let reverse = [abc[2], abc[1], abc[0]];
    let mut reversed = rules.transaction(Request::new("GET").with_headers(&reverse));
    assert_eq!(
        reversed.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(reversed.tx_get("req_trace").unwrap(), Some(b">REQUEST_HEADERS_NAMES:fruit-a~fruit-a>REQUEST_HEADERS_NAMES:Fruit-A~Fruit-A>REQUEST_HEADERS_NAMES:Fruit-B~Fruit-B".as_slice()));
    assert_eq!(
        reversed.tx_get("req_last").unwrap(),
        Some(b"Fruit-B".as_slice())
    );
}

#[test]
fn response_names_are_read_in_phases_three_and_five_on_one_transaction() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESPONSE_HEADERS_NAMES \"@rx .+\" \"id:63840,phase:3,pass,log,msg:'p3=%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
            "SecRule RESPONSE_HEADERS_NAMES \"@rx .+\" \"id:63841,phase:5,pass,log,msg:'p5=%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
        ))
        .unwrap();
    let headers = [
        Header {
            name: b"z-Pantry",
            value: b"pear",
        },
        Header {
            name: b"A-Crate",
            value: b"fig",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    let phase_three = tx
        .messages()
        .iter()
        .find(|m| m.rule_id == 63840)
        .unwrap()
        .message
        .clone()
        .unwrap();
    assert!(phase_three.starts_with("p3=RESPONSE_HEADERS_NAMES:"));
    tx.process_response_body().unwrap();
    tx.process_logging().unwrap();
    let phase_five = tx
        .messages()
        .iter()
        .find(|m| m.rule_id == 63841)
        .unwrap()
        .message
        .clone()
        .unwrap();
    assert!(phase_five.starts_with("p5=RESPONSE_HEADERS_NAMES:"));
    assert_eq!(phase_three, phase_five.replacen("p5=", "p3=", 1));
}

#[test]
fn empty_names_and_moved_borrowed_transaction_remain_safe_with_shared_rules() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_HEADERS_NAMES \"@rx .*\" \"id:63842,phase:1,pass,log,msg:'name=%{MATCHED_VAR}'\"\n")
        .unwrap();
    let empty: [Header<'_>; 0] = [];
    let mut absent = rules.transaction(Request::new("GET").with_headers(&empty));
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);
    assert!(absent.messages().iter().all(|m| m.rule_id != 63842));

    let headers = [
        Header {
            name: b"",
            value: b"",
        },
        Header {
            name: b"X-Fruit",
            value: b"plum",
        },
    ];
    let tx = rules.transaction(Request::new("GET").with_headers(&headers));
    let returned = std::thread::scope(|scope| {
        let worker_rules = &rules;
        let worker = scope.spawn(move || {
            let mut tx = tx;
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.messages().iter().filter(|m| m.rule_id == 63842).count(),
                1
            );
            worker_rules
                .transaction(Request::new("GET"))
                .process_request_headers()
                .unwrap();
            tx
        });
        worker.join().unwrap()
    });
    assert!(
        returned
            .messages()
            .iter()
            .all(|m| m.message.as_deref() != Some("name="))
    );
    assert!(
        returned
            .messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("name=X-Fruit"))
    );
}

#[test]
fn shared_rules_resolve_distinct_borrowed_header_backings_concurrently() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_HEADERS_NAMES \"@rx .*\" \"id:63843,phase:1,pass,log,msg:'name=%{MATCHED_VAR}'\"\n")
        .unwrap();

    let workers = [
        (b"X-Fruit-A".as_slice(), b"apple".as_slice()),
        (b"X-Fruit-B".as_slice(), b"pear".as_slice()),
        (b"X-Fruit-C".as_slice(), b"plum".as_slice()),
    ];
    std::thread::scope(|scope| {
        let handles: Vec<_> = workers
            .iter()
            .map(|(name, value)| {
                let rules = &rules;
                scope.spawn(move || {
                    let headers = [
                        Header {
                            name: b"".as_slice(),
                            value: b"".as_slice(),
                        },
                        Header { name, value },
                    ];
                    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
                    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                    let messages: Vec<_> = tx
                        .messages()
                        .iter()
                        .filter(|message| message.rule_id == 63843)
                        .filter_map(|message| message.message.as_deref())
                        .collect();
                    assert!(
                        messages
                            .iter()
                            .any(|message| message.as_bytes().ends_with(name))
                    );
                    // Empty msg fields are omitted by log projection; successful
                    // processing still exercises the empty-name FFI input.
                    assert_eq!(messages.len(), 1);
                })
            })
            .collect();
        for handle in handles {
            handle.join().unwrap();
        }
    });
}

#[test]
fn keyed_response_header_value_regex_and_count_selectors_are_case_insensitive() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule RESPONSE_HEADERS:/^x-basket$/ \"@streq apple\" \"id:63820,phase:3,pass,log,msg:'selected-value'\"\n",
        "SecRule &RESPONSE_HEADERS:/^x-basket$/ \"@eq 2\" \"id:63821,phase:3,pass,log,msg:'selected-count'\"\n",
        "SecRule RESPONSE_HEADERS:/^X-Baskets$/ \"@streq apple\" \"id:63822,phase:3,pass,log,msg:'near-miss'\"\n",
        "SecRule RESPONSE_HEADERS:/(?-i)^x-basket$/ \"@streq apple\" \"id:63823,phase:3,pass,log,msg:'case-sensitive-override'\"\n",
    )).unwrap();
    let headers = [
        Header {
            name: b"X-Basket",
            value: b"apple",
        },
        Header {
            name: b"x-basket",
            value: b"pear",
        },
        Header {
            name: b"X-Other",
            value: b"apple",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    let ids: Vec<_> = tx.messages().iter().map(|m| m.rule_id).collect();
    assert_eq!(ids, [63820, 63821]);
    let empty = [Header {
        name: b"X-Basket",
        value: b"",
    }];
    let mut empty_tx = rules.transaction(Request::new("GET").with_response_headers(&empty));
    assert_eq!(
        empty_tx.process_response_headers().unwrap(),
        Outcome::Continue
    );
    assert!(empty_tx.messages().is_empty());
    let mut absent = rules.transaction(Request::new("GET"));
    assert_eq!(
        absent.process_response_headers().unwrap(),
        Outcome::Continue
    );
    assert!(absent.messages().is_empty());
}

#[test]
fn request_header_name_regex_selector_matches_case_insensitive_name_and_keeps_effect_context() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:/^X-(Salak)$/ \"@streq ripe\" \"id:63870,phase:1,pass,log,msg:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:TX.selected=%{MATCHED_VAR}\"\n",
    )).unwrap();
    let headers = [
        Header {
            name: b"x-Salak",
            value: b"ripe",
        },
        Header {
            name: b"X-Other",
            value: b"ripe",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages().iter().filter(|m| m.rule_id == 63870).count(),
        1
    );
    assert_eq!(
        tx.messages()[0].message.as_deref(),
        Some("REQUEST_HEADERS:x-Salak=ripe")
    );
    assert_eq!(tx.tx_get("selected").unwrap(), Some(b"ripe".as_slice()));
    let mut fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert!(fresh.messages().is_empty());
}
