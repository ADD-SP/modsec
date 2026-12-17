use modsec::{Engine, Request};

#[test]
fn phase_two_rule_does_not_inherit_phase_one_default_transform() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/DEFAULT-CROSS-PHASE-FALLBACK-001/rules.conf"
        ))
        .unwrap();
    let method =
        include_str!("../../../../verification/gaps/DEFAULT-CROSS-PHASE-FALLBACK-001/input.txt")
            .trim();
    let mut tx = rules.transaction(Request::new(method));
    tx.process_request_headers().unwrap();
    assert!(tx.messages().is_empty());
    tx.process_request_body().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [188202]
    );
}
