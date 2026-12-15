use modsec::{Engine, Outcome, Request};

#[test]
fn unique_id_assignment_is_framed_visible_and_transaction_local() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:8801,phase:1,pass,nolog,setvar:TX.before=fruit,setvar:TX.label=%{TX.before}[%{UNIQUE_ID}]\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:8802,phase:1,pass,nolog,setvar:TX.label=%{TX.before}[%{UNIQUE_ID}]\"\n",
            "SecRule TX:label \"@streq fruit[opaque-1]\" \"id:8803,phase:1,deny,status:428\"\n",
            "SecRule TX:label \"@streq fruit[opaque-2]\" \"id:8804,phase:1,deny,status:429\"\n",
        ))
        .unwrap();
    for (id, expected) in [
        (b"opaque-1".as_slice(), 8803),
        (b"opaque-2".as_slice(), 8804),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/").with_unique_id(id));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: if expected == 8803 { 428 } else { 429 },
                rule_id: expected
            }
        );
    }
}

#[test]
fn unique_id_assignment_preserves_empty_and_errors_when_omitted() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:8811,phase:1,pass,nolog,setvar:TX.label=x%{UNIQUE_ID}y\"\n",
            "SecRule TX:label \"@streq xy\" \"id:8812,phase:1,deny,status:430\"\n",
        ))
        .unwrap();
    let mut empty = rules.transaction(Request::with_uri(b"GET", b"/").with_unique_id(b""));
    assert_eq!(
        empty.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 430,
            rule_id: 8812
        }
    );

    let mut omitted = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert!(omitted.process_request_headers().is_err());
}
