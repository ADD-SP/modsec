use modsec::{Engine, Outcome, Request};

#[test]
fn setvar_action_name_is_ascii_case_insensitive_in_both_rule_forms() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:45911,phase:1,pass,nolog,SeTvAr:TX.marker=action\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:45912,phase:1,pass,nolog,sEtVaR:TX.marker=rule\"\n",
            "SecRule TX:marker \"@streq rule\" \"id:45913,phase:1,deny,status:459\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 459,
            rule_id: 45913,
        }
    );
    assert_eq!(tx.tx_get("TX.marker").unwrap(), Some(&b"rule"[..]));
}

#[test]
fn unknown_action_name_is_not_accepted_by_case_insensitive_setvar_dispatch() {
    assert!(Engine
        .load("SecRuleEngine On\nSecAction \"id:45914,phase:1,pass,nolog,setvarx:TX.marker=value\"\n")
        .is_err());
}
