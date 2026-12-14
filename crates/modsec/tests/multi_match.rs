use modsec::{Engine, Outcome, Request};

#[test]
fn multi_match_exposes_successive_transforms_once_to_later_rules() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_URI \"@streq /fruit\" \"id:1,phase:1,pass,multiMatch,t:urlDecode,t:lowercase,setvar:TX.hit=+1\"\n",
        "SecRule TX:hit \"@streq 1\" \"id:2,phase:1,deny,status:403\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/%66RUIT"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 2
        }
    );
    assert_eq!(tx.tx_get("TX.hit").unwrap(), Some(&b"1"[..]));

    let mut negative = rules.transaction(Request::with_uri(b"GET", b"/vegetable"));
    assert_eq!(
        negative.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(negative.tx_get("TX.hit").unwrap(), None);
}

#[test]
fn repeated_and_identity_rounds_run_actions_only_once_and_none_resets() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_URI \"@streq /fruit\" \"id:3,phase:1,pass,multiMatch,t:lowercase,t:lowercase,t:none,t:lowercase,setvar:TX.hit=+1\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/FRUIT"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("TX.hit").unwrap(), Some(&b"1"[..]));
}

#[test]
fn rules_without_multi_match_keep_final_transform_only_semantics() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_URI \"@streq /fruit\" \"id:4,phase:1,deny,t:urlDecode,t:lowercase\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/%66RUIT"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 4
        }
    );
}

#[test]
fn multi_match_rejects_conditions_outside_request_variable_evaluation() {
    for rule in [
        "SecRule TX:hit \"@streq fruit\" \"id:5,phase:1,pass,multiMatch,t:lowercase\"\n",
        "SecRule IP:address \"@streq fruit\" \"id:6,phase:1,pass,multiMatch,t:lowercase\"\n",
    ] {
        let source = format!("SecRuleEngine On\n{rule}");
        let error = Engine
            .load(&source)
            .expect_err("unsupported multiMatch must fail loading");
        assert!(error.to_string().contains("multiMatch is supported only"));
    }
}
