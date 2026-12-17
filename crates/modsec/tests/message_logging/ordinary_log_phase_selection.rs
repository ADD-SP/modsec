use modsec::{Engine, Header, Outcome, Request};

fn phase_one_ids(source: &str) -> Vec<u64> {
    let rules = Engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::new("PUT"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    tx.messages()
        .iter()
        .map(|message| message.rule_id)
        .collect()
}

#[test]
fn later_phase_default_does_not_override_phase_one_log_selection() {
    let ids = phase_one_ids(concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction \"phase:1,pass,nolog\"\n",
        "SecDefaultAction \"phase:2,pass,log\"\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:188701,pass,msg:'inherited'\"\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:188702,phase:1,pass,msg:'explicit'\"\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:188703,phase:1,pass,log,msg:'explicit log'\"\n",
    ));
    assert_eq!(ids, [188703]);
}

#[test]
fn earlier_phase_two_default_does_not_override_phase_one_and_explicit_phase_is_retained() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction \"phase:2,pass,nolog\"\n",
        "SecDefaultAction \"phase:1,pass,log\"\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:188711,pass,msg:'implicit phase one'\"\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:188712,phase:1,pass,msg:'explicit phase one'\"\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:188713,phase:2,pass,setvar:TX.fruit=Plum,msg:'phase two quiet'\"\n",
        "SecRule TX:fruit \"@streq Plum\" \"id:188714,phase:2,pass,log,msg:'fruit readback'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("PUT"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [188711, 188712]
    );
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [188711, 188712, 188714]
    );
    assert_eq!(tx.messages()[2].message.as_deref(), Some("fruit readback"));
}

#[test]
fn late_phase_one_nolog_default_suppresses_explicit_phase_one_but_not_explicit_log() {
    let ids = phase_one_ids(include_str!(
        "../../../../verification/evidence/ordinary-log-phase-001/fixtures/late-phase1-nolog-explicit.conf"
    ));
    assert_eq!(ids, [188723]);
}

#[test]
fn future_phase_two_default_controls_explicit_phase_two_logging() {
    for source in [
        concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq Peach\" \"id:188731,phase:2,pass,msg:'fruit'\"\n",
            "SecDefaultAction \"phase:1,pass,log\"\n",
            "SecDefaultAction \"phase:2,pass,nolog\"\n",
        ),
        concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq Peach\" \"id:188731,phase:2,pass,msg:'fruit'\"\n",
            "SecDefaultAction \"phase:2,pass,nolog\"\n",
            "SecDefaultAction \"phase:1,pass,log\"\n",
        ),
        concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,log\"\n",
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq Peach\" \"id:188731,phase:2,pass,msg:'fruit'\"\n",
            "SecDefaultAction \"phase:2,pass,nolog\"\n",
        ),
    ] {
        let rules = Engine.load(source).unwrap();
        let headers = [Header {
            name: b"X-Fruit",
            value: b"Peach",
        }];
        let mut tx = rules.transaction(Request::new("PUT").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert!(tx.messages().is_empty());
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert!(tx.messages().is_empty());
    }
}

#[test]
fn future_phase_two_nolog_keeps_default_tx_effects_for_later_readback() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq Peach\" \"id:188733,phase:2,pass,msg:'producer'\"\n",
            "SecRule TX:fruit \"@streq Plum\" \"id:188734,phase:2,pass,log,msg:'readback'\"\n",
            "SecDefaultAction \"phase:2,pass,nolog,setvar:TX.fruit=Plum\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"X-Fruit",
        value: b"Peach",
    }];
    let mut tx = rules.transaction(Request::new("PUT").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(tx.messages().is_empty());
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [188734]
    );
    assert_eq!(tx.messages()[0].message.as_deref(), Some("readback"));
}

#[test]
fn future_phase_two_explicit_log_and_nolog_override_defaults() {
    for (flag, expected) in [("log", true), ("nolog", false)] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@streq Peach\" \"id:188732,phase:2,pass,{flag},msg:'fruit'\"\nSecDefaultAction \"phase:2,pass,nolog\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let headers = [Header {
            name: b"X-Fruit",
            value: b"Peach",
        }];
        let mut tx = rules.transaction(Request::new("PUT").with_headers(&headers));
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        assert_eq!(tx.messages().iter().any(|m| m.rule_id == 188732), expected);
    }
}
