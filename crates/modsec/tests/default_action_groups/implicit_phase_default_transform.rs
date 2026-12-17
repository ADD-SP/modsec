use modsec::{Engine, Request};

#[test]
fn omitted_phase_uses_phase_one_transform_slot_with_explicit_controls() {
    // Minimal #910 discriminator: the phase-2 transform must not be applied
    // to an implicit phase-1 rule. Explicit phase controls remain phase-local.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:2,pass,log,t:lowercase\"\n",
            "SecRule REQUEST_METHOD \"@streq get\" \"id:984831,msg:'implicit',setvar:TX.next=guava\"\n",
            "SecRule REQUEST_METHOD \"@streq get\" \"id:984832,phase:1,pass,log,msg:'explicit-one'\"\n",
            "SecRule REQUEST_METHOD \"@streq get\" \"id:984833,phase:2,pass,log,msg:'explicit-two'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert!(tx.messages().is_empty());
    assert_eq!(tx.tx_get("TX.next").unwrap(), None);
    tx.process_request_body().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [984833]
    );

    let mut negative = rules.transaction(Request::new("HEAD"));
    negative.process_request_headers().unwrap();
    negative.process_request_body().unwrap();
    assert!(negative.messages().is_empty());
    assert_eq!(negative.tx_get("TX.next").unwrap(), None);
}

#[test]
fn same_phase_default_declared_after_implicit_rule_applies_and_controls_chain_phase() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq get\" \"id:984841,pass,log,msg:'before-default'\"\n",
            "SecDefaultAction \"phase:1,pass,nolog,t:lowercase\"\n",
            "SecRule REQUEST_METHOD \"@streq get\" \"id:984842,pass,log,msg:'after-default'\"\n",
            "SecRule REQUEST_METHOD \"@streq get\" \"id:984843,phase:1,pass,log,chain,msg:'chain-parent'\"\n",
            "SecRule REQUEST_METHOD \"@streq get\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [984841, 984842, 984843]
    );

    let mut negative = rules.transaction(Request::new("HEAD"));
    negative.process_request_headers().unwrap();
    assert!(negative.messages().is_empty());
}

#[test]
fn exact_minimal_984831_fixture_does_not_match_get() {
    let source = include_str!(
        "../../../../verification/gaps/evidence/DEFAULT-IMPLICIT-PHASE-TRANSFORM-001/native/configs/minimal.conf"
    );
    let rules = Engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert!(tx.messages().is_empty());
    assert_eq!(tx.tx_get("TX.next").unwrap(), None);
}

#[test]
fn paired_physical_native_configs_accept_the_three_fresh_input_sequence() {
    use std::path::Path;

    let base = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../verification/gaps/evidence/DEFAULT-IMPLICIT-PHASE-TRANSFORM-001/native");
    let inputs = std::fs::read_to_string(base.join("inputs.tsv")).unwrap();
    let cases = [
        "chain_phase1.conf",
        "chain_phase2.conf",
        "explicit1.conf",
        "explicit2.conf",
        "explicit2_late_default.conf",
        "lower_before.conf",
        "minimal.conf",
        "neighbors.conf",
        "phase1_final_phase2_last.conf",
        "phase2_first_phase1_final.conf",
        "raw_after.conf",
        "raw_before.conf",
        "reset_explicit1.conf",
        "same_phase_after.conf",
        "same_phase_before.conf",
    ];
    let requests = inputs
        .lines()
        .skip(1)
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .collect::<Vec<_>>();
    assert_eq!(
        requests
            .iter()
            .map(|r| (r[1], r[2], r[3]))
            .collect::<Vec<_>>(),
        [
            ("GET", "/fruit", "1.1"),
            ("HEAD", "/fruit", "1.1"),
            ("GET", "/fruit", "1.1")
        ]
    );
    for case in cases {
        let source = std::fs::read_to_string(base.join("configs").join(case)).unwrap();
        let rules = Engine
            .load(&source)
            .unwrap_or_else(|e| panic!("{case}: {e}"));
        let mut snapshots = Vec::new();
        for request in &requests {
            let mut tx = rules.transaction(Request::with_uri(
                request[1].as_bytes(),
                request[2].as_bytes(),
            ));
            tx.process_request_headers().unwrap();
            tx.process_request_body().unwrap();
            tx.process_response_headers().unwrap();
            tx.process_response_body().unwrap();
            tx.process_logging().unwrap();
            snapshots.push(tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>());
        }
        assert!(snapshots[1].is_empty(), "{case}: HEAD negative");
        assert_eq!(snapshots[0], snapshots[2], "{case}: fresh GET repeat");
    }
}
