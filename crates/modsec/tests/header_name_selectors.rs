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
