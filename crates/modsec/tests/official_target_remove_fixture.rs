use modsec::{Engine, Outcome, Request};

/// Decode the unmodified upstream regression fixture with the project's locked JSON event parser.
#[test]
fn official_target_remove_by_id_first_case_public_api_observation() {
    let path = "/opt/modsecurity-3.0.17/test/test-cases/regression/action-ctl_rule_remove_target_by_id.json";
    let input = std::fs::read(path).expect("official fixture available");
    let mut parser = json_event_parser::LowLevelJsonParser::new();
    let mut rest = input.as_slice();
    loop {
        let parsed = parser.parse_next(rest, true);
        rest = &rest[parsed.consumed_bytes..];
        match parsed.event {
            Some(event) => { event.expect("valid official JSON"); }
            None => break,
        }
    }
    assert!(rest.is_empty(), "fixture fully consumed");

    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_FILENAME \"@endsWith /wp-login.php\" \"id:9002100,phase:2,t:none,nolog,pass,ctl:ruleRemoveTargetById=1;ARGS:pwd\"\n",
        "SecRule ARGS \"@contains lhebs\" \"id:1,phase:3,t:none,status:202,block,deny,tag:'CRS'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/wp-login.php?whee&pwd=lhebs"));
    let actual = tx.process_request_headers().unwrap();
    println!("case=Testing CtlRuleRemoveTargetById (1) phase=1 actual={actual:?}");
    assert_eq!(actual, Outcome::Continue);
}
