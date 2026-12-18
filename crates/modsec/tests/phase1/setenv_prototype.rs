//! Synthetic-only temporary prototype coverage; no process environment access.
use modsec::{Engine, Outcome, Request, state::SharedEnvironment};

#[test]
fn explicitly_shared_environment_persists_updates_between_transactions() {
    let writer = Engine
        .load(
            r#"
SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:83101,phase:1,pass,setenv:PROTO_SHARED=pear"
"#,
        )
        .unwrap();
    let reader = Engine
        .load("SecRuleEngine On\nSecRule ENV:PROTO_SHARED \"@streq pear\" \"id:83102,phase:1,deny,status:418\"\n")
        .unwrap();
    let environment = SharedEnvironment::default();
    let mut first = writer
        .transaction(Request::new("POST"))
        .with_shared_environment(environment.clone());
    assert_eq!(first.process_request_headers().unwrap(), Outcome::Continue);
    let mut second = reader
        .transaction(Request::new("GET"))
        .with_shared_environment(environment.clone());
    assert_eq!(
        second.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 83102
        }
    );
    assert_eq!(
        environment.get(b"PROTO_SHARED").unwrap().as_deref(),
        Some(&b"pear"[..])
    );
}

#[test]
fn update_is_seen_by_later_selectors_and_both_macro_spellings() {
    let rules = Engine.load(r#"
SecRuleEngine On
SecAction "id:83101,phase:1,pass,setenv:PROTO_COLOR=pear"
SecRule ENV:PROTO_COLOR "@streq pear" "id:83102,phase:1,pass,setvar:TX.dot=%{ENV.PROTO_COLOR},setvar:TX.colon=%{ENV:PROTO_COLOR}"
SecRule TX:dot "@streq pear" "id:83103,phase:1,deny,status:418"
"#).unwrap();
    let host = [(b"PROTO_COLOR".as_slice(), b"plum".as_slice())];
    let mut tx = rules.transaction(Request::new("GET").with_environment(&host));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 83103
        }
    );
    assert_eq!(tx.tx_get("dot").unwrap(), Some(b"pear".as_slice()));
    assert_eq!(tx.tx_get("colon").unwrap(), Some(b"pear".as_slice()));
    assert_eq!(host[0].1, b"plum");
}

#[test]
fn conditional_write_does_not_leak_across_transactions() {
    let rules = Engine
        .load(
            r#"
SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:83111,phase:1,pass,setenv:PROTO_LOCAL=written"
SecRule ENV:PROTO_LOCAL "@streq written" "id:83112,phase:1,deny,status:419"
"#,
        )
        .unwrap();
    for method in ["GET", "POST", "GET"] {
        let mut tx = rules.transaction(Request::new(method));
        let outcome = tx.process_request_headers().unwrap();
        assert_eq!(
            outcome,
            if method == "POST" {
                Outcome::Deny {
                    status: 419,
                    rule_id: 83112,
                }
            } else {
                Outcome::Continue
            }
        );
    }
}

#[test]
fn ordered_actions_expand_updated_values_and_macro_names() {
    let rules = Engine.load(r#"
SecRuleEngine On
SecAction "id:83121,phase:1,pass,setvar:TX.key=PROTO_DEST,setenv:PROTO_SOURCE=seed,setenv:%{TX.key}=%{ENV.PROTO_SOURCE}=tail,setvar:TX.saved=%{ENV:PROTO_DEST}"
SecRule ENV:PROTO_DEST "@streq seed=tail" "id:83122,phase:1,deny,status:420"
"#).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 420,
            rule_id: 83122
        }
    );
    assert_eq!(tx.tx_get("saved").unwrap(), Some(b"".as_slice()));
}

#[test]
fn writes_survive_phase_boundaries_and_replace_previous_values() {
    let rules = Engine
        .load(
            r#"
SecRuleEngine On
SecAction "id:83131,phase:1,pass,setenv:PROTO_PHASE=old,setenv:PROTO_PHASE=new"
SecRule ENV:PROTO_PHASE "@streq new" "id:83132,phase:2,deny,status:421"
"#,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 421,
            rule_id: 83132
        }
    );
}

#[test]
fn missing_equals_means_present_empty_and_invalid_name_is_ignored() {
    let rules = Engine
        .load(
            r#"
SecRuleEngine On
SecAction "id:83141,phase:1,pass,setenv:PROTO_EMPTY,setenv:=ignored"
SecRule ENV:PROTO_EMPTY "@rx ^$" "id:83142,phase:1,deny,status:422"
"#,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 422,
            rule_id: 83142
        }
    );
}

#[test]
fn malformed_action_reports_load_error() {
    assert!(
        Engine
            .load("SecAction \"id:83151,phase:1,pass,setenv\"\n")
            .is_err()
    );
}

#[test]
fn multimatch_setenv_runs_per_successful_round_and_miss_is_inert() {
    let rules = Engine.load(r#"
SecRuleEngine On
SecRule ARGS_GET:PROTO_VALUE "@streq set" "id:83156,phase:1,pass,multiMatch,setenv:PROTO_RESULT=written"
SecRule ENV:PROTO_RESULT "@streq written" "id:83157,phase:1,deny,status:424"
"#).unwrap();
    let mut matched = rules.transaction(Request::with_uri(
        b"GET",
        b"/?PROTO_VALUE=set&PROTO_VALUE=set",
    ));
    assert_eq!(
        matched.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 424,
            rule_id: 83157
        }
    );
    let mut missed = rules.transaction(Request::with_uri(b"GET", b"/?PROTO_VALUE=no"));
    assert_eq!(missed.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn binary_host_value_is_c_string_truncated_only_when_written() {
    let rules = Engine
        .load(
            r#"
SecRuleEngine On
SecAction "id:83161,phase:1,pass,setenv:PROTO_OUT=%{ENV.PROTO_IN}"
SecRule ENV:PROTO_OUT "@streq raw" "id:83162,phase:1,deny,status:423"
"#,
        )
        .unwrap();
    let host = [(b"PROTO_IN".as_slice(), b"raw\0tail\xff".as_slice())];
    let mut tx = rules.transaction(Request::new("GET").with_environment(&host));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 423,
            rule_id: 83162
        }
    );
}

#[test]
fn chained_setenv_runs_only_after_full_chain_success() {
    let rules = Engine
        .load(
            r#"
SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:83171,phase:1,pass,setenv:PROTO_CHAIN=written,chain"
SecRule REQUEST_URI "@streq /ok" "setenv:PROTO_MEMBER=member"
SecRule ENV:PROTO_CHAIN "@streq written" "id:83172,phase:1,pass,setvar:TX.root_seen=1"
SecRule ENV:PROTO_MEMBER "@streq member" "id:83173,phase:1,pass,setvar:TX.member_seen=1"
"#,
        )
        .unwrap();
    let mut ok = rules.transaction(Request::with_uri(b"GET", b"/ok"));
    assert_eq!(ok.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(ok.tx_get("root_seen").unwrap(), Some(b"1".as_slice()));
    assert_eq!(ok.tx_get("member_seen").unwrap(), Some(b"1".as_slice()));
    let mut failed = rules.transaction(Request::with_uri(b"GET", b"/no"));
    assert_eq!(failed.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(failed.tx_get("root_seen").unwrap(), None);
    assert_eq!(failed.tx_get("member_seen").unwrap(), None);
}

#[test]
fn same_rule_setvar_expands_before_setenv_on_cold_and_warm_transactions() {
    let rules = Engine.load(r#"
SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:83181,phase:1,pass,setenv:PROTO_ORDER=ready,setvar:TX.observed=%{ENV.PROTO_ORDER}"
SecRule TX:observed "@rx ^$" "id:83182,phase:1,deny,status:418"
SecRule TX:observed "@streq ready" "id:83183,phase:1,deny,status:419"
"#).unwrap();
    let environment = SharedEnvironment::default();
    for (status, rule_id, expected) in [
        (418, 83182, b"".as_slice()),
        (419, 83183, b"ready".as_slice()),
    ] {
        let mut tx = rules
            .transaction(Request::new("GET"))
            .with_shared_environment(environment.clone());
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny { status, rule_id }
        );
        assert_eq!(tx.tx_get("observed").unwrap(), Some(expected));
    }
}

#[test]
fn same_rule_reverse_action_order_and_initialized_env_control() {
    let rules = Engine.load(r#"
SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:83191,phase:1,pass,setvar:TX.before=%{ENV.PROTO_REV},setenv:PROTO_REV=ready"
SecRule TX:before "@streq ready" "id:83192,phase:1,deny,status:418"
"#).unwrap();
    let host = [(b"PROTO_REV".as_slice(), b"initial".as_slice())];
    let mut tx = rules.transaction(Request::new("GET").with_environment(&host));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("before").unwrap(), Some(b"initial".as_slice()));
}
