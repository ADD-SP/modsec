use modsec::{Engine, Outcome, Request, collections::Collection};

fn observed(source: &str) -> Vec<(u64, Option<String>)> {
    let rules = Engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    tx.messages()
        .iter()
        .map(|message| (message.rule_id, message.logdata.clone()))
        .collect()
}

#[test]
fn literal_counts_select_presence_not_value_length_and_preserve_metadata() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:291800,phase:1,pass,nolog,initcol:ip=orchard\"\n",
        "SecAction \"id:291801,phase:1,pass,nolog,setvar:IP.fruit=pear,setvar:IP.empty=''\"\n",
        "SecRule &IP:fruit \"@eq 1\" \"id:291802,phase:1,pass,log,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
        "SecRule &ip.EMPTY \"@streq 1\" \"id:291803,phase:1,pass,log,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
        "SecRule &IP:absent \"@rx ^0$\" \"id:291804,phase:1,pass,log,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
        "SecRule &IP \"@eq 0\" \"id:291805,phase:1,pass,log,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
        "SecRule &IP:'fruit' \"@eq 0\" \"id:291806,phase:1,pass,log,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
    );
    assert_eq!(
        observed(source),
        vec![
            (291802, Some("IP:fruit=1".into())),
            (291803, Some("IP:EMPTY=1".into())),
            (291804, Some("IP:absent=0".into())),
            (291805, Some("IP=0".into())),
            (291806, Some("IP:'fruit'=0".into())),
        ]
    );
}

#[test]
fn counts_follow_binding_host_deletion_expiry_and_transaction_state() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:291800,phase:1,pass,nolog,initcol:ip=orchard\"\n",
            "SecRule &IP:fruit \"@eq 0\" \"id:291801,phase:1,pass,log,msg:absent\"\n",
            "SecAction \"id:291802,phase:1,pass,nolog,setvar:IP.fruit=pear\"\n",
            "SecRule &IP:fruit \"!@eq 0\" \"id:291803,phase:1,pass,log,msg:present\"\n",
        ))
        .unwrap();
    for _ in 0..3 {
        rules
            .collections()
            .delete(Collection::Ip, "orchard:fruit")
            .unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            vec![291801, 291803]
        );
    }
    // Host expiry follows the same exact-member store API as ordinary reads.
    rules
        .collections()
        .store(Collection::Ip, "orchard:fruit", b"pear")
        .unwrap();
    rules
        .collections()
        .set_expiry_at(Collection::Ip, "orchard:fruit", std::time::UNIX_EPOCH)
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[0].rule_id, 291801);
}

#[test]
fn counts_transform_decimal_subjects_capture_and_work_in_chains() {
    assert_eq!(
        observed(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:291800,phase:1,pass,nolog,setvar:IP.fruit=pear\"\n",
            "SecRule &IP:fruit \"@rx ^(31)$\" \"id:291801,phase:1,pass,nolog,t:hexEncode,capture,chain\"\n",
            "SecRule TX:1 \"@streq 31\" \"setvar:TX.chained=yes\"\n",
            "SecRule TX:chained \"@streq yes\" \"id:291803,phase:1,pass,log,logdata:chain-confirmed\"\n",
            "SecRule &IP:missing \"@unconditionalMatch\" \"id:291802,phase:1,pass,log,logdata:unconditional\"\n",
        )),
        vec![
            (291803, Some("chain-confirmed".into())),
            (291802, Some("unconditional".into()))
        ]
    );
    // Capture is observable to a later ordinary rule, independently of chain logging policy.
    assert_eq!(
        observed(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:291800,phase:1,pass,nolog,setvar:IP.fruit=pear\"\n",
            "SecRule &IP:fruit \"@rx ^(31)$\" \"id:291801,phase:1,pass,nolog,t:hexEncode,capture\"\n",
            "SecRule TX:1 \"@streq 31\" \"id:291802,phase:1,pass,log,logdata:captured\"\n",
        )),
        vec![(291802, Some("captured".into()))]
    );
}

#[test]
fn malformed_or_unimplemented_ip_counts_fail_explicitly() {
    for target in [
        "&IP:",
        "&IP.",
        "&IP:/fruit/",
        "&IP:%{TX.key}",
        "&IP:fruit|&IP:other",
        "&IP:fruit,!IP:other",
    ] {
        assert!(
            Engine
                .load(&format!(
                    "SecRule {target} \"@eq 0\" \"id:291800,phase:1,pass\"\n"
                ))
                .is_err(),
            "{target}"
        );
    }
}

#[test]
fn counts_follow_rebinding_and_later_phase_readback() {
    assert_eq!(
        observed(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:291800,phase:1,pass,nolog,initcol:ip=first\"\n",
            "SecAction \"id:291801,phase:1,pass,nolog,setvar:IP.fruit=pear\"\n",
            "SecAction \"id:291802,phase:1,pass,nolog,initcol:ip=second\"\n",
            "SecRule &IP:fruit \"@eq 0\" \"id:291803,phase:1,pass,log,logdata:second-absent\"\n",
            "SecAction \"id:291804,phase:1,pass,nolog,initcol:ip=first\"\n",
            "SecRule &IP:fruit \"@eq 1\" \"id:291805,phase:1,pass,log,logdata:first-present\"\n",
        )),
        vec![
            (291803, Some("second-absent".into())),
            (291805, Some("first-present".into()))
        ]
    );
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:291800,phase:1,pass,nolog,setvar:IP.fruit=pear\"\n",
            "SecRule &IP:fruit \"@eq 1\" \"id:291801,phase:3,deny,status:409,log,msg:present\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 409,
            rule_id: 291801
        }
    );
}
