use modsec::collections::Collection;
use modsec::{Engine, Header, Outcome, Request, TransactionError};

#[test]
fn original_ip_expiry_freezes_own_logdata_but_not_later_reads() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/own-rule-expiry/original.conf"
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET").with_remote_addr(b"127.0.0.1"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(tx.messages()[0].rule_id, 9632);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("m=pear"));
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("d=pear"));
    assert_eq!(tx.message_logdata_bytes(0), Some(b"d=pear".as_slice()));
    assert_eq!(tx.messages()[0].tags, ["fruit-expiry"]);
    assert_eq!(tx.messages()[1].rule_id, 9633);
    assert_eq!(tx.messages()[1].logdata.as_deref(), Some("later="));
    assert_eq!(
        rules
            .collections()
            .get(Collection::Ip, "127.0.0.1:label")
            .unwrap(),
        None
    );
}

#[test]
fn own_logdata_collection_expiry_matrix_preserves_tx_and_match_projection() {
    for family in ["ip", "global", "resource"] {
        for expiry in [Some(0), Some(60), None] {
            let init = if family == "ip" { "127.0.0.1" } else { "fruit" };
            let action = expiry.map_or_else(String::new, |seconds| {
                format!(",expirevar:{family}.label={seconds}")
            });
            let separator = if family == "global" { "." } else { ":" };
            let source = format!(
                r#"SecRuleEngine On
SecAction "id:9640,phase:1,initcol:{family}={init},pass,nolog"
SecAction "id:9641,phase:1,setvar:{family}.label=pear,pass,nolog"
SecRule REQUEST_METHOD "@streq GET" "id:9642,phase:1,pass,log,logdata:'%{{{family}.label}}|%{{{family}{separator}label}}|%{{TX.after}}|%{{MATCHED_VAR}}',setvar:tx.after=plum{action},tag:matrix"
SecRule REQUEST_METHOD "@streq GET" "id:9643,phase:1,pass,log,logdata:'later=%{{{family}.label}}'"
"#
            );
            let rules = Engine.load(&source).unwrap();
            let mut tx = rules.transaction(Request::new("GET").with_remote_addr(b"127.0.0.1"));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.messages().len(), 2);
            assert_eq!(
                tx.message_logdata_bytes(0),
                Some(b"pear|pear|plum|GET".as_slice()),
                "{family} {expiry:?}"
            );
            let later = if expiry == Some(0) {
                "later="
            } else {
                "later=pear"
            };
            assert_eq!(
                tx.messages()[1].logdata.as_deref(),
                Some(later),
                "{family} {expiry:?}"
            );
        }
    }
}

#[test]
fn expired_member_capture_preserves_bytes_and_never_reexpands_stored_macros() {
    for value in [
        b"%{TX.fruit}".as_slice(),
        b"\xff%{TX.fruit}\0",
        b"",
        b"%{",
        b"%",
    ] {
        let rules = Engine.load(r#"SecRuleEngine On
SecAction "id:9650,phase:1,initcol:ip=127.0.0.1,pass,nolog"
SecRule REQUEST_METHOD "@streq GET" "id:9651,phase:1,pass,nolog,msg:%{REQUEST_HEADERS:X-Fruit},setvar:IP.copy=%{RULE.msg}"
SecRule REQUEST_METHOD "@streq GET" "id:9652,phase:1,pass,log,logdata:'[%{IP.copy}][%{ip:COPY}]%{TX.fruit}',expirevar:ip.copy=0,setvar:tx.fruit=plum"
SecRule &IP:copy "@eq 0" "id:9653,phase:1,pass,log,msg:gone"
"#).unwrap();
        let headers = [Header {
            name: b"X-Fruit",
            value,
        }];
        let mut tx = rules.transaction(
            Request::new("GET")
                .with_headers(&headers)
                .with_remote_addr(b"127.0.0.1"),
        );
        tx.process_request_headers().unwrap();
        let mut expected = b"[".to_vec();
        expected.extend_from_slice(value);
        expected.extend_from_slice(b"][");
        expected.extend_from_slice(value);
        expected.extend_from_slice(b"]plum");
        assert_eq!(tx.message_logdata_bytes(0), Some(expected.as_slice()));
        assert_eq!(tx.messages()[1].message.as_deref(), Some("gone"));
    }
}

#[test]
fn absent_and_unrelated_members_and_action_updated_logdata_keep_their_semantics() {
    let rules = Engine.load(r#"SecRuleEngine On
SecAction "id:9660,phase:1,initcol:ip=127.0.0.1,pass,nolog"
SecAction "id:9661,phase:1,setvar:ip.keep=peach,setvar:ip.gone=pear,pass,nolog"
SecRule REQUEST_METHOD "@streq GET" "id:9662,phase:1,pass,log,expirevar:ip.absent=0,expirevar:ip.gone=0,setvar:ip.keep=plum"
SecRuleUpdateActionById 9662 "logdata:'%{IP.gone}|%{IP:absent}|%{IP.keep}'"
"#).unwrap();
    let mut tx = rules.transaction(Request::new("GET").with_remote_addr(b"127.0.0.1"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.message_logdata_bytes(0), Some(b"pear||plum".as_slice()));
}

#[test]
fn invalid_expiry_returns_structured_error_without_recording_a_partial_event() {
    let rules = Engine.load(r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:9670,phase:1,pass,log,logdata:'%{IP.label}',expirevar:ip.label=invalid"
"#).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(matches!(
        tx.process_request_headers(),
        Err(TransactionError::State(_))
    ));
    assert!(tx.messages().is_empty());
}
