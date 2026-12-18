use modsec::{Engine, Header, LoadErrorKind, Outcome, Request};

fn value(tx: &modsec::Transaction<'_, '_>, selector: &[u8]) -> Vec<u8> {
    tx.readback(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("missing {selector:?}"))[0]
        .bytes
        .to_vec()
}

#[test]
fn query_status_is_transaction_local_and_preserves_native_value_only_validation() {
    let rules = Engine.load("SecRuleEngine On\nSecRule URLENCODED_ERROR \"@streq 1\" \"id:281401,phase:1,pass,nolog,setvar:tx.seen=%{URLENCODED_ERROR}\"\nSecRule &URLENCODED_ERROR \"@eq 1\" \"id:281402,phase:1,pass,nolog,setvar:tx.count=1\"\n").unwrap();
    for (uri, expected) in [
        (b"/?fruit=apple".as_slice(), b"0".as_slice()),
        (b"/?fruit=%", b"1"),
        (b"/?fruit=%2", b"1"),
        (b"/?fruit=%GG", b"1"),
        (b"/?fruit=%25", b"0"),
        (b"/?fruit=%252", b"0"),
        (b"/?fruit=apple#fruit=%", b"0"),
        (b"/path#?fruit=%", b"0"),
        (b"/?fruit=%00", b"0"),
        (b"/?fr%uit=apple", b"0"),
        (b"/?fr%uit", b"0"),
        (b"/fr%uit?fruit=apple", b"0"),
        (b"/?a=%&b=pear", b"1"),
        (b"/?a=pear&b=%", b"1"),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
        assert_eq!(value(&tx, b"urlencoded_error"), expected, "{uri:?}");
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(value(&tx, b"URLENCODED_ERROR"), expected, "{uri:?}");
        assert_eq!(value(&tx, b"TX:count"), b"1");
        if expected == b"1" {
            assert_eq!(value(&tx, b"TX:seen"), b"1");
        }
    }
}

#[test]
fn form_status_updates_at_body_phase_and_retains_query_errors() {
    let mut source = "SecRuleEngine On\nSecRequestBodyAccess On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\n".to_owned();
    for phase in 1..=5 {
        source.push_str(&format!("SecRule URLENCODED_ERROR \"@rx ^[01]$\" \"id:{},phase:{phase},pass,log,msg:'p{phase}=%{{URLENCODED_ERROR}}',setvar:tx.p{phase}=%{{URLENCODED_ERROR}}\"\n", 281410 + phase));
    }
    let rules = Engine.load(&source).unwrap();
    for (uri, body, mime, expected) in [
        (
            b"/".as_slice(),
            b"fruit=%".as_slice(),
            b"application/x-www-form-urlencoded".as_slice(),
            b"1".as_slice(),
        ),
        (
            b"/",
            b"fruit=%25",
            b"application/x-www-form-urlencoded",
            b"0",
        ),
        (
            b"/",
            b"fr%uit=apple",
            b"application/x-www-form-urlencoded",
            b"0",
        ),
        (b"/", b"fruit=%", b"text/plain", b"0"),
        (
            b"/?fruit=%",
            b"fruit=apple",
            b"application/x-www-form-urlencoded",
            b"1",
        ),
    ] {
        let headers = [Header {
            name: b"Content-Type",
            value: mime,
        }];
        let response_headers = [Header {
            name: b"Content-Type",
            value: b"text/plain",
        }];
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", uri)
                .with_headers(&headers)
                .with_request_body(body)
                .with_response_headers(&response_headers)
                .with_response_body(b"pear"),
        );
        tx.process_request_headers().unwrap();
        assert_eq!(value(&tx, b"TX:p1"), if uri == b"/" { b"0" } else { b"1" });
        tx.process_request_body().unwrap();
        tx.process_response_headers().unwrap();
        tx.process_response_body().unwrap();
        tx.process_logging().unwrap();
        assert_eq!(value(&tx, b"URLENCODED_ERROR"), expected);
        for phase in 2..=5 {
            assert_eq!(value(&tx, format!("TX:p{phase}").as_bytes()), expected);
        }
        assert_eq!(
            tx.messages().last().unwrap().message.as_deref(),
            Some(if expected == b"1" { "p5=1" } else { "p5=0" })
        );
    }
}

#[test]
fn body_access_off_still_publishes_status_and_custom_separator_is_respected() {
    let rules = Engine.load("SecRuleEngine On\nSecRequestBodyAccess Off\nSecArgumentSeparator ;\nSecRule URLENCODED_ERROR \"@streq 1\" \"id:281430,phase:1,pass,nolog\"\n").unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/?fruit=apple;bad%=pear")
            .with_headers(&headers)
            .with_request_body(b"fruit=%"),
    );
    assert_eq!(value(&tx, b"URLENCODED_ERROR"), b"0");
    tx.process_request_headers().unwrap();
    assert_eq!(value(&tx, b"URLENCODED_ERROR"), b"0");
    tx.process_request_body().unwrap();
    assert_eq!(value(&tx, b"URLENCODED_ERROR"), b"1");
    assert!(tx.readback(b"URLENCODED_ERROR:key").is_err());
}

#[test]
fn unrelated_missing_capability_and_syntax_errors_remain_distinct() {
    let unsupported = Engine
        .load("SecRule AUTH_TYPE \"@streq Basic\" \"id:281440,pass\"\n")
        .unwrap_err();
    assert_eq!(unsupported.kind(), LoadErrorKind::Unsupported);
    for target in [
        "URLENCODED_ERROR:key",
        "&URLENCODED_ERROR:key",
        "URLENCODED_ERROR:",
        "URLENCODED_ERROR./x/",
    ] {
        let error = Engine
            .load(&format!("SecRule {target} \"@rx .*\" \"id:281441,pass\"\n"))
            .unwrap_err();
        assert_eq!(error.kind(), LoadErrorKind::Syntax);
    }
    let malformed = Engine.load("SecRule URLENCODED_ERROR\n").unwrap_err();
    assert_ne!(malformed.kind(), LoadErrorKind::Unsupported);
}
