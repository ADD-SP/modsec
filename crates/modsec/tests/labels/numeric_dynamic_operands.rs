use modsec::{Engine, Header, LoadErrorKind, Outcome, Request};

#[test]
fn query_and_form_name_count_targets_are_admitted_and_count_name_values() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule &ARGS_GET_NAMES \"@eq 2\" \"id:913050,phase:1,deny,status:452\"\nSecRule &ARGS_POST_NAMES \"@eq 2\" \"id:913051,phase:2,deny,status:453\"\n",
        )
        .unwrap();

    let mut query = rules.transaction(Request::with_uri(b"POST", b"/x?fruit=pear&fruit=plum"));
    assert_eq!(
        query.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 452,
            rule_id: 913050
        }
    );
    assert_eq!(query.process_request_body().unwrap(), Outcome::Continue);

    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut form = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"fruit=pear&fruit=plum"),
    );
    assert_eq!(form.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        form.process_request_body().unwrap(),
        Outcome::Deny {
            status: 453,
            rule_id: 913051
        }
    );
}

#[test]
fn source_name_counts_match_empty_and_invalid_operator_remains_typed_unsupported() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule &ARGS_GET_NAMES \"@eq 0\" \"id:913052,phase:1,deny,status:455\"\nSecRule &ARGS_POST_NAMES \"@eq 0\" \"id:913053,phase:2,deny,status:456\"\n",
        )
        .unwrap();
    let mut empty = rules.transaction(Request::new("POST"));
    assert_eq!(
        empty.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 455,
            rule_id: 913052
        }
    );
    assert_eq!(
        empty.process_request_body().unwrap(),
        Outcome::Deny {
            status: 456,
            rule_id: 913053
        }
    );

    let unsupported = Engine
        .load(
            r#"SecRuleEngine On
SecRule &ARGS_GET_NAMES "@unknownString 0" "id:913054,phase:1,pass"
"#,
        )
        .unwrap_err();
    assert_eq!(unsupported.kind(), LoadErrorKind::Unsupported);
}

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

#[test]
fn query_only_request_count_expands_live_tx_threshold() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:913040,phase:1,setvar:TX.limit=2,pass,nolog\"\nSecRule &ARGS \"@eq %{TX.limit}\" \"id:913041,phase:1,deny,status:451\"\n",
        )
        .unwrap();

    let mut positive = rules.transaction(Request::with_uri(b"GET", b"/x?fruit=pear&color=blue"));
    assert_eq!(
        positive.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 913041
        }
    );
    let mut negative = rules.transaction(Request::with_uri(b"GET", b"/x?fruit=pear"));
    assert_eq!(
        negative.process_request_headers().unwrap(),
        Outcome::Continue
    );

    let negative_rule = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:913045,phase:1,setvar:TX.limit=2,pass,nolog\"\nSecRule &ARGS \"!@eq %{TX.limit}\" \"id:913046,phase:1,deny,status:454\"\n",
        )
        .unwrap();
    let mut negated_positive =
        negative_rule.transaction(Request::with_uri(b"GET", b"/x?fruit=pear"));
    assert_eq!(
        negated_positive.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 454,
            rule_id: 913046
        }
    );
    let mut negated_negative =
        negative_rule.transaction(Request::with_uri(b"GET", b"/x?fruit=pear&color=blue"));
    assert_eq!(
        negated_negative.process_request_headers().unwrap(),
        Outcome::Continue
    );

    // Static numeric and TX-value controls exercise the same query input and
    // prove the initialization action is visible independently of count RHS.
    let control = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:913042,phase:1,setvar:TX.limit=2,pass,nolog\"\nSecRule &ARGS \"@eq 2\" \"id:913043,phase:1,deny,status:452\"\nSecRule TX:limit \"@streq 2\" \"id:913044,phase:1,deny,status:453\"\n",
        )
        .unwrap();
    let mut static_count =
        control.transaction(Request::with_uri(b"GET", b"/x?fruit=pear&color=blue"));
    assert_eq!(
        static_count.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 452,
            rule_id: 913043
        }
    );
    let mut initialized = control.transaction(Request::with_uri(b"GET", b"/x?fruit=pear"));
    assert_eq!(
        initialized.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 453,
            rule_id: 913044
        }
    );
}
