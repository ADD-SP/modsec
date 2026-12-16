use modsec::{Engine, Request};

#[test]
fn protocol_and_line_are_resolved_through_compiled_rules() {
    for (version, expected) in [
        (b"1.0".as_slice(), b"HTTP/1.0".as_slice()),
        (b"1.1", b"HTTP/1.1"),
        (b"2.0", b"HTTP/2.0"),
    ] {
        let engine = Engine.load("SecRuleEngine On\nSecRule REQUEST_PROTOCOL \"@streq HTTP/1.1\" \"id:801,phase:1,deny,status:418\"\nSecRule REQUEST_LINE \"@streq GET /fruit?x=%2F HTTP/1.1\" \"id:802,phase:1,deny,status:419\"\n").unwrap();
        let uri = b"/fruit?x=%2F";
        let mut tx = engine.transaction(Request::with_uri(b"GET", uri).with_protocol(version));
        let result = tx.process_request_headers().unwrap();
        if expected == b"HTTP/1.1" {
            assert!(matches!(result, modsec::Outcome::Deny { status: 418, .. }));
        } else {
            assert_eq!(result, modsec::Outcome::Continue);
        }
    }
    let engine = Engine.load("SecRuleEngine On\nSecRule REQUEST_LINE \"@streq GET /fruit?x=%2F HTTP/1.1\" \"id:803,phase:1,deny,status:420\"\n").unwrap();
    let mut tx =
        engine.transaction(Request::with_uri(b"GET", b"/fruit?x=%2F").with_protocol(b"1.1"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Deny {
            status: 420,
            rule_id: 803
        }
    );
}

#[test]
fn request_protocol_and_line_are_missing_without_protocol_and_explicit_line_is_borrowed() {
    let engine = Engine.load("SecRuleEngine On\nSecRule REQUEST_PROTOCOL \"@streq HTTP/1.1\" \"id:804,phase:1,deny,status:418\"\nSecRule REQUEST_LINE \"@streq GET /fruit HTTP/1.1\" \"id:805,phase:1,deny,status:419\"\n").unwrap();
    let mut tx = engine.transaction(Request::with_uri(b"GET", b"/fruit"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    let line = b"GET /fruit HTTP/1.1";
    let mut tx = engine.transaction(Request::with_uri(b"GET", b"/fruit").with_request_line(line));
    assert_eq!(tx.request_line(), Some(line.as_slice()));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Deny {
            status: 419,
            rule_id: 805
        }
    );
}

#[test]
fn request_scalar_macros_expand_in_tx_assignments_and_feed_later_rules() {
    let uri = b"/p%2F?x=a+b";
    for (name, value, expected, protocol, id) in [
        (
            "raw",
            "%{REQUEST_URI_RAW}",
            b"/p%2F?x=a+b".as_slice(),
            b"2.0".as_slice(),
            811,
        ),
        ("query", "%{QUERY_STRING}", b"x=a+b", b"2.0", 812),
        ("protocol", "%{REQUEST_PROTOCOL}", b"HTTP/2.0", b"2.0", 813),
        (
            "prefixed_protocol",
            "%{REQUEST_PROTOCOL}",
            b"HTTP/2.0",
            b"HTTP/2.0",
            816,
        ),
    ] {
        let expected_status = 420 + (id - 810);
        let rules = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:810,phase:1,pass,setvar:TX.{name}={value}\"\nSecRule TX:{name} \"@streq {}\" \"id:{id},phase:1,deny,status:{expected_status}\"\n",
            std::str::from_utf8(expected).unwrap()
        );
        let engine = Engine.load(&rules).unwrap();
        let mut tx = engine.transaction(Request::with_uri(b"GET", uri).with_protocol(protocol));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            modsec::Outcome::Deny {
                status: expected_status,
                rule_id: u64::from(id)
            }
        );
        let assigned = match name {
            "raw" => Some(uri.as_slice()),
            "query" => Some(b"x=a+b".as_slice()),
            _ => Some(b"HTTP/2.0".as_slice()),
        };
        assert_eq!(tx.tx_get(name).unwrap(), assigned);
    }
    let engine = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:810,phase:1,pass,setvar:TX.protocol=%{REQUEST_PROTOCOL}\"\n").unwrap();
    let mut missing = engine.transaction(Request::with_uri(b"GET", b"/p"));
    assert!(missing.process_request_headers().is_err());
}

#[test]
fn query_string_macro_is_empty_when_uri_has_no_query_delimiter() {
    let engine = Engine.load(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:814,phase:1,pass,setvar:TX.query=%{QUERY_STRING}\"\nSecRule TX:query \"@rx ^$\" \"id:815,phase:1,deny,status:425\"\n",
    ).unwrap();
    let mut tx = engine.transaction(Request::with_uri(b"GET", b"/fruit"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Deny {
            status: 425,
            rule_id: 815,
        }
    );
    assert_eq!(tx.tx_get("query").unwrap(), Some(b"".as_slice()));
}
