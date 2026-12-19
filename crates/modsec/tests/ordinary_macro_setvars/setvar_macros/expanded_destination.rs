use modsec::state::StateError;
use modsec::{Engine, Header, Outcome, Request, TransactionError};

#[test]
fn screened_original_completes_and_preserves_expanded_member_for_later_rules() {
    let source = include_str!("../../../../../verification/tx-expanded-destination/original.rules");
    // Keep all original declarations, then observe their effect via a later rule.
    let source = format!(
        "{source}\nSecRule TX \"@streq 1\" \"id:81103,phase:2,pass,log,logdata:'%{{MATCHED_VAR_NAME}}|%{{MATCHED_VAR}}'\"\n"
    );
    let rules = Engine.load(&source).unwrap();
    let headers = [Header {
        name: b"Cookie",
        value: b"PHPSESSID=rAAAAAAA2t5uvjq435r4q7ib3vtdjq120",
    }];
    let request = Request::with_uri(b"GET", b"/test.pl?param1=   test   &param2=test2")
        .with_headers(&headers);
    let mut tx = rules.transaction(request);
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    let message = tx.messages().iter().find(|m| m.rule_id == 81103).unwrap();
    assert_eq!(
        message.logdata.as_deref(),
        Some("TX:somethingPHPSESSID=rAAAAAAA2t5uvjq435r4q7ib3vtdjq120|1")
    );
}

#[test]
fn expanded_punctuation_is_data_for_assignment_update_and_later_readback() {
    for label in [
        "fruit=peach",
        "fruit.branch:ripe/+",
        "fruit%{TX.absent}",
        "-fruit-",
        "fruit label",
        "fruit,tag",
        "fruit'quote",
    ] {
        let rules = Engine.load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:81201,phase:1,pass,nolog,setvar:TX.pre%{REQUEST_HEADERS:X-Label}%=2\"\n",
            "SecAction \"id:81202,phase:1,pass,nolog,setvar:TX.pre%{REQUEST_HEADERS:X-Label}=+3\"\n",
            "SecRule TX \"@streq 5\" \"id:81203,phase:2,pass,log,logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'\"\n",
        )).unwrap();
        for _ in 0..2 {
            let headers = [Header {
                name: b"X-Label",
                value: label.as_bytes(),
            }];
            let request = Request::with_uri(b"GET", b"/fruit").with_headers(&headers);
            let mut tx = rules.transaction(request);
            assert_eq!(
                tx.process_request_headers().unwrap(),
                Outcome::Continue,
                "{label}"
            );
            assert_eq!(
                tx.process_request_body().unwrap(),
                Outcome::Continue,
                "{label}"
            );
            assert_eq!(tx.messages().len(), 1, "{label}");
            assert_eq!(
                tx.messages()[0].logdata.as_deref(),
                Some(format!("TX:pre{label}|5").as_str())
            );
        }
    }
}

#[test]
fn literal_selector_and_rhs_macro_read_punctuation_members() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:81301,phase:1,pass,nolog,setvar:TX.%{REQUEST_HEADERS:X-Label}=plum\"\n",
        "SecAction \"id:81302,phase:1,pass,nolog,setvar:TX.copy=%{TX.fruit=peach}\"\n",
        "SecRule TX:fruit=peach \"@streq plum\" \"id:81303,phase:1,pass,nolog,setvar:TX.marker=yes\"\n",
        "SecRule &TX:fruit=peach \"@eq 1\" \"id:81304,phase:1,pass,nolog,setvar:TX.counted=yes\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"X-Label",
        value: b"fruit=peach",
    }];
    let request = Request::with_uri(b"GET", b"/fruit").with_headers(&headers);
    let mut tx = rules.transaction(request);
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("copy").unwrap(), Some(b"plum".as_slice()));
    assert_eq!(tx.tx_get("marker").unwrap(), Some(b"yes".as_slice()));
    assert_eq!(tx.tx_get("counted").unwrap(), Some(b"yes".as_slice()));
    assert!(matches!(
        tx.tx_get("fruit=peach"),
        Err(StateError::InvalidName(_))
    ));
}

#[test]
fn missing_empty_and_typed_error_controls_remain_distinct() {
    let rules = Engine.load("SecRuleEngine On\nSecAction \"id:81401,phase:1,pass,nolog,setvar:TX.%{TX.absent}=plum,setvar:TX.marker=yes\"\n").unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("marker").unwrap(), Some(b"yes".as_slice()));
    // Native accepts control bytes in a dynamically expanded destination;
    // malformed UTF-8 cannot become a Rust string/key and retains its typed error.
    {
        let label = b"bad\xfflabel".as_slice();
        let rules = Engine.load("SecRuleEngine On\nSecAction \"id:81402,phase:1,pass,nolog,setvar:TX.%{REQUEST_HEADERS:X-Label}=plum\"\n").unwrap();
        let headers = [Header {
            name: b"X-Label",
            value: label,
        }];
        let request = Request::with_uri(b"GET", b"/fruit").with_headers(&headers);
        let mut tx = rules.transaction(request);
        assert!(matches!(
            tx.process_request_headers(),
            Err(TransactionError::State(StateError::InvalidName(_)))
        ));
    }
    assert!(
        Engine
            .load("SecAction \"id:81403,phase:1,setvar:TX.fruit=plum=pear\"\n")
            .is_err()
    );
}

#[test]
fn expanded_destination_preserves_unicode_space_and_control_labels() {
    for label in [
        "café".as_bytes(),
        b"fruit label",
        b"tab\there",
        b"soh\x01here",
        b"del\x7fhere",
        b"us\x1fhere",
        b"line\nfeed",
    ] {
        let rules = Engine.load("SecRuleEngine On\nSecAction \"id:81404,phase:1,pass,nolog,setvar:TX.pre%{REQUEST_HEADERS:X-Label}=plum\"\nSecRule TX \"@streq plum\" \"id:81405,phase:1,pass,log,logdata:'%{MATCHED_VAR_NAME}'\"\n").unwrap();
        let headers = [Header {
            name: b"X-Label",
            value: label,
        }];
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert!(tx.messages().iter().any(|message| {
            message.logdata.as_deref()
                == Some(format!("TX:pre{}", String::from_utf8_lossy(label)).as_str())
        }));
    }
}
