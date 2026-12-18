// Transaction controls remove candidates, not data or entire rules.
use modsec::{Engine, Outcome, Request};

fn ids(source: &str, uri: &[u8], method: &[u8]) -> Vec<u64> {
    let rules = Engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::with_uri(method, uri));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    tx.messages()
        .iter()
        .map(|message| message.rule_id)
        .collect()
}

#[test]
fn member_controls_retain_siblings_unrelated_rules_and_fresh_transactions() {
    for control in [
        "ruleRemoveTargetById=82;ARGS:fruit",
        "ruleRemoveTargetByTag=fruit-tag;ARGS:fruit",
    ] {
        let source = format!(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:81,phase:1,pass,nolog,ctl:{control}"
SecRule ARGS "@streq pear" "id:82,phase:1,pass,log,tag:fruit-tag,setvar:tx.selected=1"
SecRule ARGS:fruit "@streq pear" "id:83,phase:1,pass,log,tag:other"
SecRule TX:selected "@eq 1" "id:84,phase:1,pass,log"
"#
        );
        let rules = Engine.load(&source).unwrap();
        for (method, uri, expected) in [
            (b"POST".as_slice(), b"/?fruit=pear".as_slice(), vec![83]),
            (b"POST", b"/?fruit=pear&other=pear", vec![82, 83, 84]),
            (b"GET", b"/?fruit=pear", vec![82, 83, 84]),
            (b"POST", b"/?fruit=pear", vec![83]),
        ] {
            let mut tx = rules.transaction(Request::with_uri(method, uri));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                expected,
                "{control}"
            );
        }
    }
}

#[test]
fn exact_member_identity_and_whole_selector_comparison() {
    for (control, target, expected) in [
        ("ruleRemoveTargetById=82;ARGS:fruit", "ARGS", false),
        ("ruleRemoveTargetById=82;ARGS:Fruit", "ARGS", true),
        ("ruleRemoveTargetById=82;args", "ARGS", false),
        ("ruleRemoveTargetByTag=fruit-tag;ARGS", "ARGS", false),
        ("ruleRemoveTargetByTag=fruit-tag;args", "ARGS", true),
        ("ruleRemoveTargetById=82;ARGS:FRUIT", "ARGS:fruit", false),
        ("ruleRemoveTargetById=99;ARGS:fruit", "ARGS", true),
        ("ruleRemoveTargetByTag=miss;ARGS:fruit", "ARGS", true),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecAction \"id:81,phase:1,pass,nolog,ctl:{control}\"\nSecRule {target} \"@streq pear\" \"id:82,phase:1,pass,log,tag:fruit-tag\"\n"
        );
        assert_eq!(
            ids(&source, b"/?fruit=pear", b"GET").contains(&82),
            expected,
            "{control}"
        );
    }
}

#[test]
fn ordered_repeated_controls_and_target_union() {
    let source = r#"SecRuleEngine On
SecRule ARGS "@streq pear" "id:80,phase:1,pass,log,tag:fruit-tag"
SecAction "id:81,phase:1,pass,nolog,ctl:ruleRemoveTargetByTag=fruit-tag;ARGS:fruit,ctl:ruleRemoveTargetByTag=fruit-tag;ARGS:fruit"
SecRule ARGS|REQUEST_METHOD "@streq pear" "id:82,phase:1,pass,log,tag:fruit-tag"
SecRule ARGS:fruit "@streq pear" "id:83,phase:1,pass,log"
"#;
    assert_eq!(ids(source, b"/?fruit=pear", b"GET"), [80, 83]);
    assert_eq!(ids(source, b"/?fruit=pear", b"pear"), [80, 82, 83]);
}

#[test]
fn later_phase_and_chain_failure_do_not_install_controls() {
    for by in ["Id=82", "Tag=fruit-tag"] {
        let source = format!(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:81,phase:1,pass,nolog,chain,ctl:ruleRemoveTargetBy{by};ARGS:fruit"
SecRule REQUEST_URI "@streq /never" "t:none"
SecRule ARGS "@streq pear" "id:82,phase:2,pass,log,tag:fruit-tag"
"#
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"POST", b"/?fruit=pear"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert!(tx.messages().iter().any(|m| m.rule_id == 82));
    }
}

#[test]
fn malformed_id_controls_report_load_errors() {
    for control in [
        "ruleRemoveTargetById=x;ARGS",
        "ruleRemoveTargetById=1",
        "ruleRemoveTargetById=2147483648;ARGS",
        "ruleRemoveTargetById=1;",
    ] {
        for directive in [
            format!("SecAction \"id:81,phase:1,pass,ctl:{control}\""),
            format!("SecRule REQUEST_METHOD \"@streq GET\" \"id:81,phase:1,pass,ctl:{control}\""),
        ] {
            assert!(Engine.load(&directive).is_err(), "{directive}");
        }
    }
}

#[test]
fn scalar_and_tx_targets_are_filtered_before_their_operators() {
    for (control, target) in [
        ("ruleRemoveTargetById=82;REQUEST_METHOD", "REQUEST_METHOD"),
        (
            "ruleRemoveTargetByTag=fruit-tag;REQUEST_METHOD",
            "REQUEST_METHOD",
        ),
        ("ruleRemoveTargetById=82;TX:fruit", "TX:fruit"),
        ("ruleRemoveTargetByTag=fruit-tag;TX:fruit", "TX:fruit"),
        ("ruleRemoveTargetById=82;TX:fruit", "TX"),
    ] {
        let source = format!(
            r#"SecRuleEngine On
SecAction "id:81,phase:1,pass,nolog,setvar:tx.fruit=pear,ctl:{control}"
SecRule {target} "@streq pear" "id:82,phase:1,pass,log,tag:fruit-tag"
SecRule TX:fruit "@streq pear" "id:83,phase:1,pass,log"
"#
        );
        assert_eq!(ids(&source, b"/", b"pear"), [83], "{control} {target}");
    }
}
