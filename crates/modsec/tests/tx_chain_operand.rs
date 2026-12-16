use modsec::{Engine, Outcome, Request};

#[test]
fn tx_chain_string_operand_uses_latest_transformed_match_context() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:977001,phase:1,pass,nolog,setvar:TX.fruit_first=Quince,setvar:TX.fruit_second=QUINCE\"\n",
        "SecRule TX:fruit_first \"@streq quince\" \"id:977002,phase:1,pass,chain,t:lowercase,setvar:TX.hit=%{MATCHED_VAR}\"\n",
        "SecRule TX:fruit_second \"@streq %{MATCHED_VAR}\" \"chain,t:lowercase,setvar:TX.name=%{MATCHED_VAR_NAME}\"\n",
        "SecRule TX:fruit_second \"@streq quince\" \"t:lowercase\"\n",
        "SecRule TX:hit \"@streq quince\" \"id:977003,phase:1,deny,status:428\"\n",
        "SecRule TX:name \"@streq TX:fruit_second\" \"id:977004,phase:1,deny,status:429\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 428,
            rule_id: 977003
        }
    );
    assert_eq!(tx.tx_get("hit").unwrap(), Some(b"quince".as_slice()));
    assert_eq!(
        tx.tx_get("name").unwrap(),
        Some(b"TX:fruit_second".as_slice())
    );
}

#[test]
fn tx_chain_operand_context_does_not_leak_to_later_independent_rule_or_transaction() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:977010,phase:1,pass,nolog,setvar:TX.fruit=APPLE\"\n",
            "SecRule TX:fruit \"@streq quince\" \"id:977011,phase:1,pass,chain,t:lowercase\"\n",
            "SecRule TX:absent \"@streq %{MATCHED_VAR}\" \"chain\"\n",
            "SecRule TX:fruit \"@streq quince\" \"t:lowercase\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
}
