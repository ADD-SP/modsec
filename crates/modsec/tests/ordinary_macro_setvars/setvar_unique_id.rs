use modsec::{EffectiveUniqueId, Engine, Outcome, Request};

#[test]
fn prepared_effective_id_is_stable_across_phases_and_interleaved_transactions() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:8831,phase:1,pass,nolog,setvar:TX.saved=%{UNIQUE_ID}\"\n",
            "SecRule TX:saved \"@streq %{UNIQUE_ID}\" \"id:8832,phase:2,deny,status:433\"\n",
        ))
        .unwrap();
    let first_id = EffectiveUniqueId::prepare().unwrap();
    let second_id = EffectiveUniqueId::prepare().unwrap();
    assert_ne!(first_id.as_bytes(), second_id.as_bytes());
    let mut first = rules.transaction(
        Request::with_uri(b"GET", b"/a").with_effective_unique_id(first_id.as_bytes()),
    );
    let mut second = rules.transaction(
        Request::with_uri(b"GET", b"/b").with_effective_unique_id(second_id.as_bytes()),
    );
    assert_eq!(first.unique_id(), Some(first_id.as_bytes()));
    first.process_request_headers().unwrap();
    second.process_request_headers().unwrap();
    assert_eq!(
        first.process_request_body().unwrap(),
        Outcome::Deny {
            status: 433,
            rule_id: 8832
        }
    );
    assert_eq!(
        second.process_request_body().unwrap(),
        Outcome::Deny {
            status: 433,
            rule_id: 8832
        }
    );
    assert_eq!(first.unique_id(), Some(first_id.as_bytes()));
}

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

#[test]
fn effective_unique_id_is_opt_in_and_overrides_only_rule_identity() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:8821,phase:1,pass,nolog,setvar:TX.label=%{UNIQUE_ID}\"\n",
            "SecRule TX:label \"@streq fruit-a\" \"id:8822,phase:1,deny,status:431\"\n",
            "SecRule TX:label \"@streq fruit-b\" \"id:8823,phase:1,deny,status:432\"\n",
        ))
        .unwrap();
    let mut a = rules.transaction(
        Request::with_uri(b"GET", b"/apple")
            .with_unique_id(b"host-a")
            .with_effective_unique_id(b"fruit-a"),
    );
    let mut b =
        rules.transaction(Request::with_uri(b"GET", b"/pear").with_effective_unique_id(b"fruit-b"));
    assert_eq!(a.unique_id(), Some(&b"fruit-a"[..]));
    assert_eq!(b.unique_id(), Some(&b"fruit-b"[..]));
    assert_eq!(
        a.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 431,
            rule_id: 8822
        }
    );
    assert_eq!(
        b.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 432,
            rule_id: 8823
        }
    );

    let empty = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:8824,phase:1,pass,nolog,setvar:TX.e=%{UNIQUE_ID}\"\n",
        )
        .unwrap();
    let mut omitted =
        empty.transaction(Request::with_uri(b"GET", b"/").with_effective_unique_id(b""));
    assert!(omitted.process_request_headers().is_ok());
    let mut no_opt_in = empty.transaction(Request::with_uri(b"GET", b"/"));
    assert!(no_opt_in.process_request_headers().is_err());
}
