use modsec::{Engine, Header, Outcome, Request};

const RULES: &str = r#"SecRuleEngine On
SecRequestBodyAccess Off
SecRule REQUEST_HEADERS:X-Fruit-Key "@rx ^(melon|plum)$" "id:929001,phase:1,pass,nolog,setvar:ip.%{MATCHED_VAR}=ripe"
SecRule REQUEST_URI "@streq /read" "id:929003,phase:1,pass,logdata:%{IP:melon}|%{IP.melon}|%{IP:plum}"
"#;

#[test]
fn ip_member_macro_in_logdata_reads_store_across_fresh_transactions() {
    let rules = Engine.load(RULES).unwrap();
    let headers = [Header {
        name: b"X-Fruit-Key",
        value: b"melon",
    }];
    let mut writer = rules.transaction(Request::with_uri(b"GET", b"/").with_headers(&headers));
    assert_eq!(writer.process_request_headers().unwrap(), Outcome::Continue);

    let mut read = rules.transaction(Request::with_uri(b"GET", b"/read"));
    assert_eq!(read.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(read.messages()[0].logdata.as_deref(), Some("ripe|ripe|"));
}

#[test]
fn nested_collection_member_syntax_matches_native_flat_brace_expansion() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRequestBodyAccess Off
SecRule REQUEST_HEADERS:X-Fruit-Key "@rx ^mango$" "id:930201,phase:1,pass,nolog,setvar:tx.key=%{MATCHED_VAR}"
SecRule REQUEST_URI "@streq /read" "id:930202,phase:1,pass,logdata:%{IP.%{TX.key}}|%{IP:%{TX.key}}|%{TX.%{TX.key}}|%{TX:%{TX.key}}|peach%{IP.%{TX.key}}plum"
"#,
        )
        .unwrap();
    for fruit in [None, Some(b"mango".as_slice())] {
        let headers = fruit.map(|value| {
            [Header {
                name: b"X-Fruit-Key",
                value,
            }]
        });
        let request = match headers.as_ref() {
            Some(headers) => Request::with_uri(b"GET", b"/read").with_headers(headers),
            None => Request::with_uri(b"GET", b"/read"),
        };
        let mut tx = rules.transaction(request);
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages()[0].logdata.as_deref(),
            Some("}|}|}|}|peach}plum")
        );
    }
}

#[test]
fn retained_ip_values_are_data_in_logdata_and_explicit_readback() {
    let rules = Engine.load(r#"SecRuleEngine On
SecAction "id:290800,phase:1,pass,nolog,setvar:TX.fruit=pear"
SecRule REQUEST_METHOD "@streq POST" "id:290801,phase:1,pass,nolog,msg:%{REQUEST_HEADERS:X-Fruit},setvar:IP.copy=%{RULE.msg}"
SecRule IP:copy "@rx ^%[{]TX[.]fruit[}]$" "id:290802,phase:1,pass,log,msg:literal-confirmed"
SecRule REQUEST_METHOD "@unconditionalMatch" "id:290803,phase:1,pass,log,msg:%{REQUEST_HEADERS:X-Fruit},logdata:'left/%{IP.copy}/%{IP:copy}/%{TX.fruit}/%{IP.absent}/%{IP.%{TX.fruit}}/right'"
SecRule IP:copy "@rx ^%[{]TX[.]fruit[}]$" "id:290804,phase:1,pass,log,msg:readback-confirmed,logdata:%{IP.copy}"
"#).unwrap();
    let headers = [Header {
        name: b"X-Fruit",
        value: b"%{TX.fruit}",
    }];
    // The second transaction reads a prior stored literal, with no writer.
    for method in [b"POST".as_slice(), b"GET"] {
        let mut tx = rules.transaction(Request::with_uri(method, b"/fruit").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 3);
        assert_eq!(
            tx.messages()[0].message.as_deref(),
            Some("literal-confirmed")
        );
        assert_eq!(tx.messages()[1].message.as_deref(), Some("%{TX.fruit}"));
        assert_eq!(
            tx.messages()[1].logdata.as_deref(),
            Some("left/%{TX.fruit}/%{TX.fruit}/pear//}/right")
        );
        assert_eq!(
            tx.messages()[2].message.as_deref(),
            Some("readback-confirmed")
        );
        assert_eq!(tx.message_logdata_bytes(2), Some(b"%{TX.fruit}".as_slice()));
    }
}

#[test]
fn retained_ip_values_preserve_invalid_macro_looking_bytes_and_empty_values() {
    for value in [
        b"%{NOT_A_VARIABLE}".as_slice(),
        b"%{",
        b"%",
        b"",
        b"\xff%{TX.fruit}\0",
    ] {
        let rules = Engine.load(r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:290810,phase:1,pass,nolog,msg:%{REQUEST_HEADERS:X-Fruit},setvar:IP.copy=%{RULE.msg}"
SecAction "id:290811,phase:1,pass,log,msg:read,logdata:'[%{IP.copy}]%{REQUEST_METHOD}'"
"#).unwrap();
        let headers = [Header {
            name: b"X-Fruit",
            value,
        }];
        let mut tx = rules.transaction(Request::new("POST").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let mut expected = b"[".to_vec();
        expected.extend_from_slice(value);
        expected.extend_from_slice(b"]POST");
        assert_eq!(tx.message_logdata_bytes(0), Some(expected.as_slice()));
    }
}
