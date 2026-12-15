use modsec::Engine;

#[test]
fn exact_shared_fixture_rejects_empty_fourth_rule() {
    let engine = Engine;
    let rules = r#"SecRuleEngine On
SecRule RULE:severity "@streq 3" "id:55121,phase:1,pass,log,msg:'nectarine',severity:3,logdata:'fruit=quince'"
SecRule RULE:logdata "@streq fruit=quince" "id:55122,phase:1,pass,log,msg:'papaya',logdata:'fruit=quince'"
SecRule RULE:severity "@streq 3" "id:55123,phase:1,pass,log,msg:'missing-must-not-match'"
SecRule RULE:logdata "@streq " "id:55124,phase:1,pass,log,msg:'empty-logdata-member',logdata:''""#;

    assert!(engine.load(rules).is_err());
}

#[test]
fn empty_streq_parameter_and_empty_logdata_are_rejected_independently() {
    let engine = Engine;
    for rule in [
        "SecRule RULE:logdata \"@streq \" \"id:55124,phase:1,pass,logdata:'pear'\"",
        "SecRule RULE:logdata \"@streq pear\" \"id:55124,phase:1,pass,logdata:''\"",
        "SecRule RULE:logdata \"@streq \" \"id:55124,phase:1,pass,logdata:''\"",
    ] {
        assert!(engine.load(rule).is_err(), "unexpectedly accepted {rule}");
    }
}

#[test]
fn nonempty_and_omitted_controls_remain_accepted() {
    let engine = Engine;
    for rule in [
        "SecRule REQUEST_METHOD \"@streq pear\" \"id:55125,phase:1,pass,logdata:'pear'\"",
        "SecRule REQUEST_METHOD \"@streq pear\" \"id:55126,phase:1,pass\"",
    ] {
        assert!(engine.load(rule).is_ok(), "unexpectedly rejected {rule}");
    }
}
