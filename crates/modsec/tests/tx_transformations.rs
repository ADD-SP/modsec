use modsec::{Engine, EngineConfig, Outcome, Request, TransformationError, TransformationRegistry};

#[derive(Debug)]
struct FailingTransform;

impl modsec::CustomTransformation for FailingTransform {
    fn transform(&self, _: &[u8]) -> Result<Vec<u8>, TransformationError> {
        Err(TransformationError(
            "ordinary fruit transform failed".into(),
        ))
    }
}

#[test]
fn tx_scalar_transforms_match_without_mutating_state_and_preserve_subject_provenance() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:98001,phase:1,pass,setvar:TX.fruit=Apple\"\n",
        "SecRule TX:fruit \"@streq apple\" \"id:98002,phase:1,pass,t:lowercase,setvar:TX.seen=%{MATCHED_VAR}\"\n",
        "SecRule TX:seen \"@streq apple\" \"id:98003,phase:1,deny,status:418\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 98003
        }
    );
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"Apple".as_slice()));
    assert_eq!(tx.tx_get("seen").unwrap(), Some(b"apple".as_slice()));
}

#[test]
fn tx_chain_member_transforms_and_none_policy_are_local() {
    let lower = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:98100,phase:1,pass,setvar:TX.fruit=Apple\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:98101,phase:1,deny,status:419,chain\"\n",
        "SecRule TX:fruit \"@streq apple\" \"t:lowercase\"\n",
        "SecRule TX:captured \"@streq apple\" \"id:98102,phase:1,deny,status:419\"\n",
    )).unwrap();
    let mut tx = lower.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 98101
        }
    );
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"Apple".as_slice()));

    let none = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:98110,phase:1,pass,setvar:TX.fruit=Apple\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:98111,phase:1,deny,status:420,chain\"\n",
        "SecRule TX:fruit \"@streq Apple\" \"t:none\"\n",
        "SecRule TX:captured \"@streq Apple\" \"id:98112,phase:1,deny,status:420\"\n",
    )).unwrap();
    let mut tx = none.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 420,
            rule_id: 98111
        }
    );
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"Apple".as_slice()));
}

#[test]
fn tx_missing_values_do_not_match_and_transform_errors_are_typed() {
    let missing = Engine
        .load(
            "SecRuleEngine On\nSecRule TX:absent \"@rx ^$\" \"id:98210,phase:1,deny,status:422\"\n",
        )
        .unwrap();
    let mut tx = missing.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);

    // A present empty value is distinct from a missing TX key. The public
    // transaction API can supply it even though SecLang assignment rejects
    // an empty literal RHS.
    let empty = Engine
        .load("SecRuleEngine On\nSecRule TX:present_empty \"@rx ^$\" \"id:98213,phase:1,deny,status:425,t:lowercase\"\n")
        .unwrap();
    let mut tx = empty.transaction(Request::new("GET"));
    tx.tx_set("present_empty", b"").unwrap();
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 425,
            rule_id: 98213
        }
    );
}

#[test]
fn ordinary_request_subject_transformations_remain_unchanged() {
    let lower = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq get\" \"id:98211,phase:1,deny,status:423,t:lowercase\"\n")
        .unwrap();
    let mut tx = lower.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 423,
            rule_id: 98211
        }
    );

    let unchanged = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq get\" \"id:98212,phase:1,deny,status:424\"\n")
        .unwrap();
    let mut tx = unchanged.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn explicit_phase_one_default_transform_applies_to_ordinary_tx_only() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:98214,phase:1,pass,t:none,setvar:TX.fruit=ApPlE\"\n",
            "SecDefaultAction \"phase:1,pass,t:lowercase\"\n",
            "SecRule TX:fruit \"@streq apple\" \"id:98215,phase:1,pass,setvar:TX.matched=yes\"\n",
            "SecRule TX:fruit \"@streq ApPlE\" \"id:98216,phase:1,deny,status:426,t:none\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 426,
            rule_id: 98216
        }
    );
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"ApPlE".as_slice()));
    assert_eq!(tx.tx_get("matched").unwrap(), Some(b"yes".as_slice()));
}

#[test]
fn explicit_phase_one_default_transform_declared_after_rule_is_applied() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:98240,phase:1,pass,t:none,setvar:TX.fruit=ApPlE\"\n",
            "SecRule TX:fruit \"@streq apple\" \"id:98241,phase:1,pass,setvar:TX.matched=yes\"\n",
            "SecDefaultAction \"phase:1,pass,t:lowercase\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"ApPlE".as_slice()));
    assert_eq!(tx.tx_get("matched").unwrap(), Some(b"yes".as_slice()));
}

#[test]
fn tx_transform_rule_errors_remain_typed_load_errors() {
    let error = Engine
        .load("SecRuleEngine On\nSecRule TX:fruit \"@streq apple\" \"id:98220,phase:1,pass,t:not_a_real_transform\"\n")
        .unwrap_err();
    assert_eq!(error.kind(), modsec::LoadErrorKind::Syntax);
}

#[test]
fn tx_transform_failures_propagate_typed_runtime_errors() {
    let mut registry = TransformationRegistry::new();
    registry.register("fruitfail", FailingTransform).unwrap();
    let config = EngineConfig::default().with_transformations(registry);
    let rules = Engine
        .load_with_config(
            concat!(
                "SecRuleEngine On\n",
                "SecAction \"id:98230,phase:1,pass,setvar:TX.fruit=Apple\"\n",
                "SecRule TX:fruit \"@streq empty\" \"id:98231,phase:1,pass,t:fruitfail\"\n",
            ),
            &config,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    let error = tx.process_request_headers().unwrap_err();
    assert!(matches!(error, modsec::TransactionError::Transformation(_)));
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"Apple".as_slice()));
}
