use modsec::{Engine, Outcome, Request};

#[test]
fn request_numeric_operand_reads_current_tx_value_and_preserves_missing_behavior() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecAction "id:913001,phase:1,setvar:TX.threshold=-1,pass,nolog"
SecRule REQUEST_METHOD "@gt %{TX.threshold}" "id:913002,phase:1,deny,status:403"
"#,
        )
        .unwrap();

    let mut matching = rules.transaction(Request::new("GET"));
    assert_eq!(
        matching.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 913002
        }
    );

    let missing_rules = Engine
        .load(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@eq %{TX.absent}\" \"id:913003,phase:1,deny,status:404\"\n",
        )
        .unwrap();
    let mut missing = missing_rules.transaction(Request::new("GET"));
    // Dynamic operator operands treat an absent macro as empty, which the
    // existing numeric conversion maps to zero.
    assert_eq!(
        missing.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 404,
            rule_id: 913003
        }
    );
}

#[test]
fn numeric_operands_are_transaction_local_and_bad_macros_are_errors() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@gt %{TX.limit}\" \"id:913010,phase:1,deny,status:405\"\n",
        )
        .unwrap();
    let mut first = rules.transaction(Request::new("GET"));
    first.tx_set("limit", b"-1").unwrap();
    assert_eq!(
        first.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 405,
            rule_id: 913010
        }
    );
    let mut second = rules.transaction(Request::new("GET"));
    assert_eq!(second.process_request_headers().unwrap(), Outcome::Continue);

    let invalid = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@eq %{MATCHED_VAR}\" \"id:913011,phase:1,deny\"\n")
        .unwrap();
    let mut tx = invalid.transaction(Request::new("GET"));
    assert!(tx.process_request_headers().is_err());
}

#[test]
fn numeric_comparison_can_use_a_length_transformed_candidate() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:913020,phase:1,setvar:TX.minimum=2,pass,nolog\"\nSecRule REQUEST_METHOD \"@gt %{TX.minimum}\" \"id:913021,phase:1,deny,status:407,t:length\"\n",
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 407,
            rule_id: 913021
        }
    );
}

#[test]
fn whole_request_count_target_interacts_with_live_tx_numeric_operand() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:913030,phase:1,setvar:TX.minimum=1,pass,nolog\"\nSecRule &ARGS \"@gt %{TX.minimum}\" \"id:913031,phase:1,deny,status:408\"\n",
        )
        .unwrap();
    let args = [
        modsec::Argument {
            name: b"k",
            value: b"v",
        },
        modsec::Argument {
            name: b"j",
            value: b"w",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 408,
            rule_id: 913031
        }
    );
}
