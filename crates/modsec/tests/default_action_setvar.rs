use modsec::{Engine, Outcome, Request};

#[test]
fn default_tx_assignment_runs_only_after_each_matching_ordinary_rule() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.fruit=apple\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83001,phase:1,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83002,phase:1,pass,nolog\"\n",
        ))
        .unwrap();
    let mut hit = rules.transaction(Request::new("POST"));
    assert_eq!(hit.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(hit.tx_get("TX.fruit").unwrap(), Some(&b"apple"[..]));
    let mut miss = rules.transaction(Request::new("GET"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(miss.tx_get("TX.fruit").unwrap(), None);
}

#[test]
fn default_tx_increment_delete_and_order_follow_native_observations() {
    let increment = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.count=+1\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83003,phase:1,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83004,phase:1,pass,nolog\"\n",
        ))
        .unwrap();
    let mut tx = increment.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("TX.count").unwrap(), Some(&b"2"[..]));

    let ordered = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.fruit=apple\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:83005,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n",
    )).unwrap();
    let mut tx = ordered.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("TX.fruit").unwrap(), Some(&b"apple"[..]));

    let deleted = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction \"phase:1,pass,nolog,setvar:!TX.fruit\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:83006,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n",
    )).unwrap();
    let mut tx = deleted.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("TX.fruit").unwrap(), None);
}

#[test]
fn default_tx_assignment_is_phase_scoped_and_transaction_local() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.fruit=apple\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83007,phase:2,pass,nolog\"\n",
        ))
        .unwrap();
    for method in ["POST", "GET", "POST"] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("TX.fruit").unwrap(), None);
    }
}

#[test]
fn phase_two_default_runs_only_when_phase_two_rule_matches() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.fruit=apple\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83011,phase:2,pass,nolog\"\n",
            "SecDefaultAction \"phase:2,pass,nolog,setvar:TX.fruit=pear\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83012,phase:2,pass,nolog\"\n",
        ))
        .unwrap();
    let mut hit = rules.transaction(Request::new("POST"));
    hit.process_request_headers().unwrap();
    assert_eq!(hit.tx_get("TX.fruit").unwrap(), None);
    hit.process_request_body().unwrap();
    assert_eq!(hit.tx_get("TX.fruit").unwrap(), Some(&b"pear"[..]));

    let mut miss = rules.transaction(Request::new("GET"));
    miss.process_request_headers().unwrap();
    miss.process_request_body().unwrap();
    assert_eq!(miss.tx_get("TX.fruit").unwrap(), None);
}

#[test]
fn default_setvar_rejects_unsupported_targets_and_macro_values() {
    for action in ["setvar:IP.fruit=apple", "setvar:TX.fruit=%{REQUEST_METHOD}"] {
        let rules = format!("SecRuleEngine On\nSecDefaultAction \"phase:1,pass,{action}\"\n");
        assert!(Engine.load(&rules).is_err(), "{action}");
    }
}

#[test]
fn later_default_applies_to_prior_rule_and_ordinary_secaction() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83008,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n",
            "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.fruit=apple\"\n",
            "SecRule TX:fruit \"@streq apple\" \"id:83009,phase:1,deny,status:431,log\"\n",
        ))
        .unwrap();
    let mut hit = rules.transaction(Request::new("POST"));
    assert_eq!(
        hit.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 431,
            rule_id: 83009
        }
    );
    assert_eq!(hit.tx_get("TX.fruit").unwrap(), Some(&b"apple"[..]));
    let mut miss = rules.transaction(Request::new("GET"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(miss.tx_get("TX.fruit").unwrap(), None);

    let action = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:83010,phase:1,pass,nolog\"\n",
            "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.fruit=apple\"\n",
        ))
        .unwrap();
    let mut tx = action.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("TX.fruit").unwrap(), Some(&b"apple"[..]));
}
