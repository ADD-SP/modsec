use modsec::{Argument, Engine, Outcome, Request};

#[test]
fn target_update_adds_an_effective_target_to_an_earlier_rule() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule ARGS:color \"@streq blue\" \"id:19001,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 19001 \"ARGS:fruit\"\n",
        )
        .unwrap();
    let arguments = [Argument {
        name: b"fruit",
        value: b"blue",
    }];
    let mut transaction = rules.transaction(Request::new("GET").with_arguments(&arguments));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19001
        }
    );
}

#[test]
fn target_update_rebuilds_compiled_candidates_for_exclusion_rules() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule ARGS:color|!ARGS:blocked \"@streq blue\" \"id:19007,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 19007 \"ARGS:fruit\"\n",
        )
        .unwrap();
    let arguments = [Argument {
        name: b"fruit",
        value: b"blue",
    }];
    let mut transaction = rules.transaction(Request::new("GET").with_arguments(&arguments));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19007
        }
    );
}

#[test]
fn target_update_reports_malformed_and_missing_targets() {
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRuleUpdateTargetById 19002 \"ARGS:fruit\"\n")
            .is_ok()
    );
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRuleUpdateTargetById 19002 \"BOGUS:fruit\"\n")
            .unwrap_err()
            .to_string()
            .contains("unsupported variable")
    );
    assert!(Engine
        .load("SecRuleEngine On\nSecRule ARGS:color \"@streq blue\" \"id:19003,phase:1,deny\"\nSecRuleUpdateTargetById 19003 \"!ARGS:fruit\"\n")
        .unwrap_err()
        .to_string()
        .contains("negative"));
}

#[test]
fn unmatched_positive_update_is_ineffective_and_other_rules_still_run() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRuleUpdateTargetById 19012 \"ARGS:fruit\"\nSecRule ARGS:fruit \"@streq blue\" \"id:19013,phase:1,deny,status:403\"\n")
        .unwrap();
    let arguments = [Argument {
        name: b"fruit",
        value: b"blue",
    }];
    let mut transaction = rules.transaction(Request::new("GET").with_arguments(&arguments));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19013
        }
    );
}

#[test]
fn target_update_before_definition_adds_target_to_later_rule() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRuleUpdateTargetById 19004 \"ARGS:fruit\"\nSecRule ARGS:color \"@streq blue\" \"id:19004,phase:1,deny,status:403\"\n")
        .unwrap();
    let arguments = [Argument {
        name: b"fruit",
        value: b"blue",
    }];
    let mut transaction = rules.transaction(Request::new("GET").with_arguments(&arguments));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19004
        }
    );
}

#[test]
fn target_update_rejects_unsupported_variable_families() {
    let err = Engine
        .load("SecRuleEngine On\nSecRule ARGS:color \"@streq blue\" \"id:19005,phase:1,deny\"\nSecRuleUpdateTargetById 19005 \"BOGUS:fruit\"\n")
        .unwrap_err();
    assert!(err.to_string().contains("unsupported variable"));
}

#[test]
fn target_update_rejects_selectors_on_scalar_variables() {
    let err = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:19006,phase:1,deny\"\nSecRuleUpdateTargetById 19006 \"REQUEST_METHOD:fruit\"\n")
        .unwrap_err();
    assert!(err.to_string().contains("unsupported variable"));
}
