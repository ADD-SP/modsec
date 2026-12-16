use modsec::{Engine, Outcome, Request};

#[test]
fn unconditional_operator_on_literal_global_counts_checks_presence_and_keeps_effects() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule &GLOBAL:apple \"@unconditionalMatch\" \"id:160101,phase:1,pass,log,msg:'marker'\"\nSecRule &GLOBAL:pear \"@unconditionalMatch\" \"id:160102,phase:1,pass,log,msg:'second'\"\n")
        .expect("literal GLOBAL unconditional count compiles");
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let events = tx.messages();
    assert!(events.iter().any(|event| event.rule_id == 160101));
    assert!(events.iter().any(|event| event.rule_id == 160102));
}

#[test]
fn unconditional_operator_does_not_expand_to_other_count_families() {
    let error = Engine
        .load("SecRuleEngine On\nSecRule &TX:flag \"@unconditionalMatch\" \"id:160104,phase:1,pass\"\n")
        .expect_err("TX count keeps its existing operator restrictions");
    assert!(error.to_string().contains("TX count requires"));
}
