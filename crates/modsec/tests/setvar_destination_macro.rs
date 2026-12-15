use modsec::{Engine, Outcome, Request};

#[test]
fn tx_destination_macro_is_expanded_at_each_action_execution() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:99801,phase:1,pass,nolog,setvar:TX.kind=fruit\"\n",
            "SecAction \"id:99802,phase:1,pass,nolog,setvar:TX.fruit_apple=old\"\n",
            "SecAction \"id:99803,phase:1,pass,nolog,setvar:TX.%{TX.kind}_apple=ripe\"\n",
            "SecAction \"id:99804,phase:1,pass,nolog,setvar:TX.kind=pear\"\n",
            "SecAction \"id:99805,phase:1,pass,nolog,setvar:TX.%{TX.kind}_apple=plum\"\n",
            "SecRule TX:fruit_apple \"@streq ripe\" \"id:99806,phase:1,deny,status:451\"\n",
            "SecRule TX:pear_apple \"@streq plum\" \"id:99807,phase:1,deny,status:451\"\n",
        ))
        .unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 451,
                rule_id: 99806
            }
        );
        assert_eq!(tx.tx_get("fruit_apple").unwrap(), Some(b"ripe".as_slice()));
        assert_eq!(tx.tx_get("kind").unwrap(), Some(b"pear".as_slice()));
        assert_eq!(tx.tx_get("pear_apple").unwrap(), Some(b"plum".as_slice()));
    }
}

#[test]
fn literal_destination_and_unknown_macro_controls() {
    let literal = Engine.load("SecRuleEngine On\nSecAction \"id:99811,phase:1,pass,nolog,setvar:TX.literal=value\"\nSecRule TX:literal \"@streq value\" \"id:99812,phase:1,deny,status:452\"\n").unwrap();
    let mut tx = literal.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 452,
            rule_id: 99812
        }
    );
    assert_eq!(tx.tx_get("literal").unwrap(), Some(b"value".as_slice()));
    let deletion = Engine.load("SecRuleEngine On\nSecAction \"id:99815,phase:1,pass,nolog,setvar:TX.apple=peach,setvar:!TX.apple\"\nSecRule TX:apple \"@streq peach\" \"id:99818,phase:1,deny,status:453\"\n").unwrap();
    let mut tx = deletion.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("apple").unwrap(), None);

    // A deleted value is transaction-local state: the next fresh transaction
    // starts without the key, and a literal selector cannot read it back.
    let mut fresh = deletion.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(fresh.tx_get("apple").unwrap(), None);
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    let missing = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:99813,phase:1,pass,nolog,setvar:TX.%{TX.absent}_x=value\"\n",
            "SecAction \"id:99819,phase:1,pass,nolog,setvar:TX.%{TX.absent}_x=again\"\n"
        ))
        .unwrap();
    let mut tx = missing.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    // A missing TX component is empty, while the fixed nonempty suffix remains.
    assert_eq!(tx.tx_get("_x").unwrap(), Some(b"again".as_slice()));
    // Unrelated parser gaps remain intentionally outside this destination fix.
    assert!(Engine.load("SecRuleEngine On\nSecAction \"id:99814,phase:1,pass,nolog,setvar:!TX.%{TX.kind}\"\n").is_ok());
    assert!(Engine
        .load("SecRuleEngine On\nSecAction \"id:99817,phase:1,pass,nolog,setvar:TX.%{FRUIT:pear}=peach\"\n")
        .is_ok());
}

#[test]
fn non_tx_destination_does_not_use_tx_macro_expansion() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:99816,phase:1,pass,nolog,setvar:IP.%{TX.absent}=value\"\n",
        )
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    let error = tx.process_request_headers().unwrap_err();
    assert!(
        error.to_string().contains("invalid setvar action"),
        "non-TX destination should retain its unsupported-target error: {error}"
    );
}

#[test]
fn missing_tx_macros_in_ordinary_assignment_rhs_expand_to_empty() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:99821,phase:1,pass,nolog,setvar:TX.present=fruit\"\n",
            "SecAction \"id:99822,phase:1,pass,nolog,setvar:TX.result=left%{TX.absent}middle%{TX.absent}right\"\n",
            "SecAction \"id:99823,phase:1,pass,nolog,setvar:TX.control=left%{TX.present}right\"\n",
            "SecAction \"id:99824,phase:1,pass,nolog,setvar:TX.empty=%{TX.absent}\"\n",
            "SecRule TX:result \"@streq leftmiddleright\" \"id:99825,phase:1,deny,status:454\"\n",
        ))
        .unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 454,
                rule_id: 99825
            }
        );
        assert_eq!(
            tx.tx_get("result").unwrap(),
            Some(b"leftmiddleright".as_slice())
        );
        assert_eq!(
            tx.tx_get("control").unwrap(),
            Some(b"leftfruitright".as_slice())
        );
        assert_eq!(tx.tx_get("empty").unwrap(), Some(b"".as_slice()));
    }
}
