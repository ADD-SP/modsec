use modsec::{Engine, Header, Outcome, Request};

#[test]
fn ordinary_ip_message_rhs_aliases_absence_and_persistent_readback() {
    for (message, selector, expected) in [
        (Some("plum"), "RULE.msg", "plum"),
        (Some("fruit-%{TX.fruit}"), "RULE.msg", "fruit-pear"),
        (Some("fruit-%{TX.absent}"), "RULE.msg", "fruit-"),
        (Some("plum"), "RULE:msg", "plum"),
        (Some("plum"), "rule.msg", "plum"),
        (Some("plum"), "RULE.MSG", ""),
        (None, "RULE.msg", ""),
    ] {
        let msg = message.map_or(String::new(), |value| format!(",msg:'{value}'"));
        let rules = Engine.load(&format!(
            "SecRuleEngine On\nSecAction \"id:289600,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n\
             SecRule REQUEST_METHOD \"@streq POST\" \"id:289601,phase:1,pass,nolog{msg},setvar:IP.copy=%{{{selector}}}\"\n\
             SecAction \"id:289602,phase:1,pass,log,msg:read,logdata:'%{{IP.copy}}'\"\n"
        )).unwrap();
        for method in ["POST", "GET", "POST"] {
            let mut tx = rules.transaction(Request::new(method));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.messages()[0].logdata.as_deref(),
                Some(expected),
                "{selector}"
            );
        }
    }
}

#[test]
fn screened_original_response_phase_and_closing_percent_readback() {
    // The original rules, including the optional closing percent, are unchanged.
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule rule:msg \"@contains message\" \"id:1,msg:'message123',setvar:'ip.block_reason=%{RULE.msg}%',phase:3,pass,t:trim\"\n",
        "SecAction \"id:289602,phase:3,pass,log,msg:read,logdata:'%{IP.block_reason}'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("message123"));
    assert_eq!(tx.messages()[1].logdata.as_deref(), Some("message123"));
}

#[test]
fn chain_and_tx_pattern_effects_receive_their_effective_message_context() {
    for writer in [
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:289601,phase:1,pass,nolog,msg:value-%{TX.fruit},chain\"\nSecRule REQUEST_URI \"@streq /fruit\" \"setvar:IP.copy=%{RULE.msg}\"",
        "SecRule TX:/fruit/ \"@streq pear\" \"id:289601,phase:1,pass,nolog,msg:value-%{MATCHED_VAR},setvar:IP.copy=%{RULE.msg}\"",
    ] {
        let rules = Engine.load(&format!("SecRuleEngine On\nSecAction \"id:289600,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n{writer}\nSecAction \"id:289602,phase:1,pass,log,msg:read,logdata:'%{{IP.copy}}'\"\n")).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"POST", b"/fruit"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().last().unwrap().logdata.as_deref(),
            Some("value-pear")
        );
    }
}

#[test]
fn message_substitution_stores_literal_bytes_and_does_not_reparse_them() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:289600,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:289601,phase:1,pass,nolog,msg:%{REQUEST_HEADERS:X-Fruit},setvar:IP.copy=%{RULE.msg}\"\n",
        "SecRule IP:copy \"@rx ^%[{]TX[.]fruit[}]$\" \"id:289603,phase:1,pass,log,msg:literal-confirmed\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"X-Fruit",
        value: b"%{TX.fruit}",
    }];
    let mut tx = rules.transaction(Request::new("POST").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[0].rule_id, 289603);
}

#[test]
fn secaction_does_not_acquire_ordinary_rule_message_metadata() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:289601,phase:1,pass,nolog,msg:plum,setvar:IP.copy=%{RULE.msg}\"\n",
            "SecAction \"id:289602,phase:1,pass,log,msg:read,logdata:'[%{IP.copy}]'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("[]"));
}

#[test]
fn invalid_ip_operand_macro_returns_a_typed_error_without_a_write() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:289601,phase:1,pass,nolog,msg:plum,setvar:IP.copy=%{TX.absent}\"\nSecAction \"id:289602,phase:1,pass,log,msg:read,logdata:'[%{IP.copy}]'\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert!(matches!(
        tx.process_request_headers(),
        Err(modsec::TransactionError::State(
            modsec::state::StateError::MissingVariable(_)
        ))
    ));
    let mut read = rules.transaction(Request::new("GET"));
    assert_eq!(read.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(read.messages()[0].logdata.as_deref(), Some("[]"));
}

#[test]
fn unknown_ip_operand_macro_is_rejected_at_load() {
    assert!(Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:289601,phase:1,pass,nolog,setvar:IP.copy=%{UNKNOWN.fruit}\"\n").is_err());
}

#[test]
fn expanded_tx_destination_composes_with_ip_rule_message_assignment() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:289710,phase:1,pass,nolog,setvar:TX.key=fruit-tag,setvar:'TX.%{TX.key}=pear'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:289711,phase:1,pass,nolog,msg:'value-%{TX.fruit-tag}',setvar:'IP.copy=%{RULE.msg}%'\"\n",
        "SecAction \"id:289712,phase:1,pass,log,msg:read,logdata:'%{TX.fruit-tag}|%{IP.copy}'\"\n",
    )).unwrap();
    for method in ["POST", "GET", "POST"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().last().unwrap().logdata.as_deref(),
            Some("pear|value-pear")
        );
    }
}

#[test]
fn expanded_tx_destination_composes_with_redirect_retention() {
    for delivery in ["log", "nolog,auditlog"] {
        let rules = Engine.load(&format!(
            "SecRuleEngine On\n\
             SecAction \"id:289720,phase:1,pass,nolog,setvar:TX.key=fruit-tag,setvar:'TX.%{{TX.key}}=pear'\"\n\
             SecRule REQUEST_METHOD \"@streq POST\" \"id:289721,phase:1,redirect:'/fruit/%{{TX.fruit-tag}}',status:307,{delivery},msg:'value-%{{TX.fruit-tag}}',logdata:'%{{TX.fruit-tag}}'\"\n\
             SecAction \"id:289722,phase:1,pass,log,msg:after\"\n"
        )).unwrap();
        for method in ["POST", "GET", "POST"] {
            let mut tx = rules.transaction(Request::new(method));
            let outcome = tx.process_request_headers().unwrap();
            if method == "POST" {
                assert_eq!(
                    outcome,
                    Outcome::Redirect {
                        status: 307,
                        rule_id: 289721,
                        path: "/fruit/pear".into(),
                    }
                );
                assert_eq!(tx.retained_messages().len(), 1);
                let message = &tx.retained_messages()[0];
                assert_eq!(message.rule_id, 289721);
                assert_eq!(message.message.as_deref(), Some("value-pear"));
                assert_eq!(message.logdata.as_deref(), Some("pear"));
                assert_eq!(tx.retained_message_is_disruptive(0), Some(true));
            } else {
                assert_eq!(outcome, Outcome::Continue);
                assert_eq!(tx.retained_messages().len(), 1);
                assert_eq!(tx.retained_messages()[0].rule_id, 289722);
                assert_eq!(tx.retained_message_is_disruptive(0), Some(false));
            }
        }
    }
}
