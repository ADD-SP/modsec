use modsec::{Engine, Outcome, Request};

#[test]
fn rule_message_is_visible_only_on_the_current_rule() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RULE:msg \"@streq fruit-label\" \"id:901,phase:1,pass,nolog,msg:fruit-label\"\n",
            "SecRule RULE:msg \"@streq fruit-label\" \"id:902,phase:1,deny,status:419,msg:other-label\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Continue,
        "the second rule must not see the prior rule's message"
    );

    let matching_control = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RULE:msg \"@streq fruit-label\" \"id:903,phase:1,deny,status:419,msg:fruit-label\"\n",
        ))
        .unwrap();
    let mut tx = matching_control.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 903
        }
    );
}

#[test]
fn rule_message_absent_is_not_a_candidate_and_selector_case_is_insensitive() {
    let absent = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RULE:msg \"@streq fruit-label\" \"id:904,phase:1,deny,status:419\"\n",
        ))
        .unwrap();
    let mut tx = absent.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);

    let alternate = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule rule:MSG \"@streq fruit-label\" \"id:905,phase:1,deny,status:419,msg:fruit-label\"\n",
        ))
        .unwrap();
    let mut tx = alternate.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 905
        }
    );
}

#[test]
fn dynamic_rule_message_predicate_uses_current_tx_metadata() {
    let source = include_str!("../../../../verification/gaps/RULE-MSG-DIRECT-001/fruit.conf");
    let rules = Engine.load(source).unwrap();
    for method in ["GET", "POST", "GET", "POST"] {
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/fruit"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let ids: Vec<_> = tx
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect();
        let expected: &[u64] = if method == "POST" {
            &[144520, 144521, 144522, 144523, 144524]
        } else {
            &[144521, 144523, 144524]
        };
        assert_eq!(ids, expected, "fresh {method} transaction");
    }
}

#[test]
fn sec_action_declared_message_readback_is_distinct_from_event_label() {
    let source = include_str!(
        "../../../../verification/gaps/SECACTION-LABEL-READBACK-001/native/fixtures/02-declared-copy.conf"
    );
    let rules = Engine.load(source).unwrap();
    for method in ["GET", "POST", "PATCH", "GET"] {
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/quince"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let ids: Vec<_> = tx
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect();
        assert_eq!(ids, [89441, 89442, 89443]);
        assert_eq!(tx.messages()[0].message.as_deref(), Some("quince-solid"));
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some("kept=[]"));
        assert_eq!(tx.messages()[1].logdata.as_deref(), Some("picked=[]"));
        assert_eq!(tx.tx_get("picked").unwrap(), Some(b"".as_slice()));
        assert_eq!(tx.messages()[2].message.as_deref(), Some("picked-empty"));
    }
}
