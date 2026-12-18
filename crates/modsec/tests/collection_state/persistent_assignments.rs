use modsec::{Engine, Outcome, Request};

#[test]
fn unbound_members_expand_update_and_survive_ordered_transactions() {
    for family in ["SESSION", "GLOBAL"] {
        let source = format!(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:880100,phase:1,pass,nolog,setvar:{family}.color=pear,setvar:{family}.number=+2,setvar:TX.key=shape,setvar:{family}.%{{TX.key}}=round,setvar:{family}.flag"
SecAction "id:880110,phase:1,pass,log,msg:read,logdata:'color=%{{{family}.color}};number=%{{{family}.number}};shape=%{{{family}.shape}};flag=%{{{family}.flag}}'"
"#
        );
        let rules = Engine.load(&source).unwrap();
        for (method, number) in [("POST", 2), ("GET", 2), ("POST", 4)] {
            let mut tx = rules.transaction(Request::new(method));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.messages().last().unwrap().logdata.as_deref(),
                Some(format!("color=pear;number={number};shape=round;flag=1").as_str())
            );
        }
        let isolated = Engine.load(&source).unwrap();
        let mut tx = isolated.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages().last().unwrap().logdata.as_deref(),
            Some("color=;number=;shape=;flag=")
        );
    }
}

#[test]
fn session_and_global_are_distinct_and_support_readback_and_deletion() {
    let rules = Engine.load(r#"SecRuleEngine On
SecAction "id:880200,phase:1,pass,nolog,setvar:SESSION.color=pear,setvar:GLOBAL.color=plum,setvar:TX.copy=%{SESSION.color},setvar:SESSION.flag,setvar:!SESSION.flag"
SecRule SESSION:color "@streq pear" "id:880201,phase:1,pass,log,msg:session"
SecAction "id:880202,phase:1,pass,log,msg:read,logdata:'%{SESSION.color}|%{GLOBAL.color}|%{TX.copy}|%{SESSION.flag}'"
"#).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert!(tx.messages().iter().any(|m| m.rule_id == 880201));
    assert_eq!(
        tx.messages().last().unwrap().logdata.as_deref(),
        Some("pear|plum|pear|")
    );
}

#[test]
fn persistent_arithmetic_handles_prefixes_invalid_values_and_typed_overflow() {
    for family in ["SESSION", "GLOBAL"] {
        let source = format!(
            r#"SecRuleEngine On
SecAction "id:880300,phase:1,pass,nolog,setvar:{family}.n=pear,setvar:{family}.n=+3fruit,setvar:{family}.n=-1"
SecAction "id:880301,phase:1,pass,log,msg:read,logdata:%{{{family}.n}}"
"#
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages().last().unwrap().logdata.as_deref(), Some("2"));

        let rules = Engine
            .load(&format!(
                r#"SecRuleEngine On
SecAction "id:880302,phase:1,pass,nolog,setvar:{family}.n=2147483647,setvar:{family}.n=+1"
"#
            ))
            .unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        let error = tx.process_request_headers().unwrap_err();
        assert!(matches!(
            error,
            modsec::TransactionError::State(modsec::state::StateError::Collection(
                modsec::collections::CollectionError::NumericOverflow
            ))
        ));
        use std::error::Error;
        assert!(error.source().and_then(|e| e.source()).is_some());
    }
}

#[test]
fn session_chain_writes_are_visible_to_the_next_member_without_duplicate_updates() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:880120,phase:1,pass,nolog,chain,setvar:SESSION.color=pear"
SecRule SESSION:color "@streq pear" "setvar:SESSION.number=+2"
SecAction "id:880121,phase:1,pass,log,msg:read,logdata:'%{SESSION.color}|%{SESSION.number}'"
"#,
        )
        .unwrap();
    for (method, expected) in [("POST", "pear|2"), ("GET", "pear|2"), ("POST", "pear|4")] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages().last().unwrap().logdata.as_deref(),
            Some(expected)
        );
    }
}
