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
    let rules = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:810,phase:1,pass,setvar:TX.raw=%{REQUEST_URI_RAW},setvar:TX.query=%{QUERY_STRING},setvar:TX.protocol=%{REQUEST_PROTOCOL}\"\nSecRule TX:raw \"@streq /p%2F?x=a+b\" \"id:811,phase:1,deny,status:421\"\nSecRule TX:query \"@streq x=a+b\" \"id:812,phase:1,deny,status:422\"\nSecRule TX:protocol \"@streq HTTP/2.0\" \"id:813,phase:1,deny,status:423\"\n";
    let engine = Engine.load(rules).unwrap();
    let uri = b"/p%2F?x=a+b";
    let mut tx = engine.transaction(Request::with_uri(b"GET", uri).with_protocol(b"2.0"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Deny {
            status: 421,
            rule_id: 811
        }
    );
    assert_eq!(tx.tx_get("raw").unwrap(), Some(uri.as_slice()));
    assert_eq!(tx.tx_get("query").unwrap(), Some(b"x=a+b".as_slice()));
    assert_eq!(tx.tx_get("protocol").unwrap(), Some(b"HTTP/2.0".as_slice()));
    let mut missing = engine.transaction(Request::with_uri(b"GET", b"/p"));
    assert!(missing.process_request_headers().is_err());
}
