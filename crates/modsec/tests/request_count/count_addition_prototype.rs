use modsec::{Engine, Header, Request};
fn run(original: &str, op: &str, headers: &[Header<'_>]) -> (Vec<u8>, Vec<u8>, usize) {
    let text = format!(
        "SecRuleEngine On\nSecAction \"id:970000,phase:1,pass,nolog,setvar:TX.hits=0\"\nSecRule {original} \"{op}\" \"id:970001,phase:3,pass,log,msg:'fruit',setvar:TX.hits=+1,setvar:TX.label=%{{MATCHED_VAR_NAME}}/%{{MATCHED_VAR}}\"\nSecRuleUpdateTargetById 970001 \"&RESPONSE_HEADERS\"\n"
    );
    let rules = Engine.load(&text).unwrap();
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(headers));
    tx.process_request_headers().unwrap();
    tx.process_response_headers().unwrap();
    (
        tx.tx_get("hits").unwrap().unwrap().to_vec(),
        tx.tx_get("label").unwrap().unwrap_or(b"missing").to_vec(),
        tx.messages().len(),
    )
}
#[test]
fn independent_match_and_miss() {
    let headers = [
        Header {
            name: b"X-Fruit",
            value: b"3",
        },
        Header {
            name: b"x-fruit",
            value: b"3",
        },
        Header {
            name: b"X-Basket",
            value: b"plum",
        },
    ];
    assert_eq!(
        run("RESPONSE_HEADERS:X-Fruit", "@streq 3", &headers),
        (b"3".to_vec(), b"RESPONSE_HEADERS/3".to_vec(), 1)
    );
    assert_eq!(
        run("RESPONSE_HEADERS:X-Basket", "@streq 3", &headers),
        (b"1".to_vec(), b"RESPONSE_HEADERS/3".to_vec(), 1)
    );
    assert_eq!(
        run("RESPONSE_HEADERS:X-Fruit", "@streq 3", &headers[..2]),
        (b"2".to_vec(), b"RESPONSE_HEADERS:X-Fruit/3".to_vec(), 1)
    );
    assert_eq!(
        run("RESPONSE_HEADERS:X-Basket", "@streq 3", &headers[..2]),
        (b"0".to_vec(), b"missing".to_vec(), 0)
    );
    assert_eq!(
        run("RESPONSE_HEADERS:X-Basket", "@eq 3", &headers),
        (b"1".to_vec(), b"RESPONSE_HEADERS/3".to_vec(), 1)
    );
}
#[test]
fn fresh_empty_and_alias_errors() {
    use modsec::LoadErrorKind;
    assert_eq!(
        run("RESPONSE_HEADERS:X-Fruit", "@streq 0", &[]),
        (b"1".to_vec(), b"RESPONSE_HEADERS/0".to_vec(), 1)
    );
    for alias in ["RESPONSE_HEADERS_COUNT", "&RESPONSE_HEADERS_COUNT"] {
        let rules = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq 3\" \"id:970100,phase:3,pass,log,msg:'fruit'\"\nSecRuleUpdateTargetById 970100 \"{alias}\"\n"
        );
        assert_eq!(
            Engine
                .load(&rules)
                .expect_err("count alias must stay unsupported")
                .kind(),
            LoadErrorKind::Syntax,
            "{alias}"
        );
    }
    let rules=Engine.load("SecRuleEngine On\nSecRule &RESPONSE_HEADERS \"@streq 0\" \"id:970101,phase:3,pass,log,msg:'fruit'\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    tx.process_response_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
}
#[test]
fn ordered_duplicates_and_retained_last_context() {
    for (additions, hits, last) in [
        ("&RESPONSE_HEADERS", 3, "RESPONSE_HEADERS"),
        ("&RESPONSE_HEADERS|&RESPONSE_HEADERS", 4, "RESPONSE_HEADERS"),
        (
            "&RESPONSE_HEADERS|RESPONSE_HEADERS:X-Pear",
            4,
            "RESPONSE_HEADERS:X-Pear",
        ),
        (
            "RESPONSE_HEADERS:X-Pear|&RESPONSE_HEADERS",
            4,
            "RESPONSE_HEADERS",
        ),
    ] {
        let text = format!(
            "SecRuleEngine On\nSecAction \"id:970200,phase:1,pass,nolog,setvar:TX.hits=0\"\nSecRule RESPONSE_HEADERS:X-Fruit \"@streq 3\" \"id:970201,phase:3,pass,log,msg:'fruit/%{{MATCHED_VAR_NAME}}/%{{MATCHED_VAR}}/%{{TX.hits}}',setvar:TX.hits=+1\"\nSecRuleUpdateTargetById 970201 \"{additions}\"\nSecRule TX:hits \"@eq {hits}\" \"id:970202,phase:3,pass,log,msg:'pear'\"\n"
        );
        let rules = Engine.load(&text).unwrap();
        let headers = [
            Header {
                name: b"X-Fruit",
                value: b"3",
            },
            Header {
                name: b"x-fruit",
                value: b"3",
            },
            Header {
                name: b"X-Pear",
                value: b"3",
            },
        ];
        let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
        tx.process_request_headers().unwrap();
        tx.process_response_headers().unwrap();
        assert_eq!(
            tx.tx_get("hits").unwrap().unwrap(),
            hits.to_string().as_bytes()
        );
        assert_eq!(tx.messages().len(), 2);
        assert_eq!(
            tx.messages()[0].message.as_deref(),
            Some(format!("fruit/{last}/3/{hits}").as_str())
        );
        assert_eq!(tx.messages()[1].message.as_deref(), Some("pear"));
    }
}
#[test]
fn dependent_actions_are_candidate_major_and_keyed_duplicates_reverse_locally() {
    let rules=Engine.load("SecRuleEngine On\nSecAction \"id:970300,phase:1,pass,nolog,setvar:TX.a=0,setvar:TX.b=fruit\"\nSecRule RESPONSE_HEADERS:X-Apple \"@gt 0\" \"id:970301,phase:3,pass,log,msg:'fruit/%{MATCHED_VAR_NAME}/%{MATCHED_VAR}/%{TX.a}',setvar:TX.a=+1,setvar:TX.b=%{TX.b}:%{TX.a}:%{MATCHED_VAR_NAME}/%{MATCHED_VAR}\"\nSecRuleUpdateTargetById 970301 \"&RESPONSE_HEADERS\"\n").unwrap();
    let headers = [
        Header {
            name: b"X-Apple",
            value: b"3",
        },
        Header {
            name: b"X-Pear",
            value: b"4",
        },
        Header {
            name: b"X-Apple",
            value: b"5",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    tx.process_request_headers().unwrap();
    tx.process_response_headers().unwrap();
    assert_eq!(tx.tx_get("a").unwrap(), Some(b"3".as_slice()));
    assert_eq!(
        tx.tx_get("b").unwrap(),
        Some(
            b"fruit:1:RESPONSE_HEADERS:X-Apple/5:2:RESPONSE_HEADERS:X-Apple/3:3:RESPONSE_HEADERS/3"
                .as_slice()
        )
    );
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(
        tx.messages()[0].message.as_deref(),
        Some("fruit/RESPONSE_HEADERS/3/3")
    );
}
