use modsec::{Engine, Outcome, Request, RequestVariables};

#[test]
fn time_epoch_is_decimal_at_evaluation_and_fresh_transactions_are_live() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule TIME_EPOCH \"@rx ^[0-9]+$\" \"id:9401,phase:1,deny,status:403\"\n")
        .unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("pear"));
        assert!(matches!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny { rule_id: 9401, .. }
        ));
    }
    let request = Request::new("pear");
    let values = RequestVariables::resolve(&request, b"TIME_EPOCH").unwrap();
    let value = std::str::from_utf8(&values[0].bytes)
        .unwrap()
        .parse::<u64>()
        .unwrap();
    assert!(value > 1_500_000_000);
}

#[test]
fn time_epoch_negative_control_and_illegal_selector() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule TIME_EPOCH \"!@rx ^[0-9]+$\" \"id:9402,phase:1,deny\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("plum"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let invalid = Engine.load(
        "SecRuleEngine On\nSecRule TIME_EPOCH:pear \"@rx ^[0-9]+$\" \"id:9403,phase:1,deny\"\n",
    );
    assert!(invalid.is_err());
}
