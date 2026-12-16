use modsec::{Engine, Outcome, Request};

#[test]
fn tx_label_selects_global_bucket_across_transactions_and_switches() {
    use modsec::collections::GlobalCollection;
    let globals = GlobalCollection::new();
    let host = globals.bind();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:931001,phase:1,setvar:TX.bucket=apple,pass,nolog\"\n",
        "SecAction \"id:931002,phase:1,initcol:global=%{TX.bucket},pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:931003,phase:1,setvar:GLOBAL.label=red,pass,nolog\"\n",
        "SecRule GLOBAL.label \"@streq red\" \"id:931004,phase:1,deny,status:441,nolog\"\n",
    )).unwrap().with_global_state(&globals);

    let mut writer = rules.transaction(Request::new("POST"));
    assert_eq!(
        writer.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 441,
            rule_id: 931004
        }
    );
    let mut reader = rules.transaction(Request::new("GET"));
    assert_eq!(
        reader.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 441,
            rule_id: 931004
        }
    );

    host.set_for("pear", "label", b"red".to_vec()).unwrap();
    let pear_rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:931011,phase:1,setvar:TX.bucket=pear,pass,nolog\"\n",
            "SecAction \"id:931012,phase:1,initcol:global=%{TX.bucket},pass,nolog\"\n",
            "SecRule GLOBAL.label \"@streq red\" \"id:931013,phase:1,deny,status:442,nolog\"\n",
        ))
        .unwrap()
        .with_global_state(&globals);
    let mut pear = pear_rules.transaction(Request::new("GET"));
    assert_eq!(
        pear.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 442,
            rule_id: 931013
        }
    );

    let literal = Engine.load("SecRuleEngine On\nSecAction \"id:931020,phase:1,initcol:global=literal-%{TX.bucket},pass,nolog\"\n").unwrap();
    let mut literal_tx = literal.transaction(Request::new("GET"));
    assert_eq!(
        literal_tx.process_request_headers().unwrap(),
        Outcome::Continue
    );
}

#[test]
fn missing_dynamic_bucket_does_not_bind_and_empty_literal_is_a_load_error() {
    let missing = Engine.load("SecRuleEngine On\nSecAction \"id:931030,phase:1,initcol:global=%{TX.absent},pass,nolog\"\n").unwrap();
    let mut tx = missing.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(
        Engine
            .load("SecRuleEngine On\nSecAction \"id:931031,phase:1,initcol:global=,pass,nolog\"\n")
            .is_err()
    );
}
