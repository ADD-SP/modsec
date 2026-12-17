use modsec::{Engine, Outcome, Request};

#[test]
fn bare_tx_setvar_assigns_one_for_later_rules_and_is_transaction_local() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:45901,phase:1,pass,nolog,setvar:TX.flag\"\n",
            "SecRule TX:flag \"@streq 1\" \"id:45902,phase:1,deny,status:459\"\n",
        ))
        .unwrap();
    let mut first = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(
        first.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 459,
            rule_id: 45902
        }
    );
    assert_eq!(first.tx_get("TX.flag").unwrap(), Some(&b"1"[..]));
    // A fresh transaction must not inherit TX state, and this ruleset does
    // not assign TX.flag, so a leaked value would make the assertion fail.
    let read_only_rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule TX:flag \"@streq 1\" \"id:45903,phase:1,deny,status:459\"\n",
        ))
        .unwrap();
    let mut next = read_only_rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(next.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(next.tx_get("TX.flag").unwrap(), None);
}
