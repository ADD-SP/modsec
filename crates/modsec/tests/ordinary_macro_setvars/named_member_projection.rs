use modsec::{Engine, Header, LoadErrorKind, Outcome, Request};

const RULES: &str = include_str!("../../../../verification/ordinary-member-macros/garden.conf");

#[test]
fn ordinary_members_choose_newest_value_in_logdata_and_assignment_without_leaking() {
    let rules = Engine.load(RULES).unwrap();
    let queries = [
        ("/garden?resource=peach", "peach"),
        ("/garden?resource=peach&resource=plum", "plum"),
        ("/garden?RESOURCE=plum&resource=peach", "peach"),
        ("/garden?resource=", ""),
        ("/garden", ""),
        ("/garden?resource=peach", "peach"),
    ];
    let cookies = [
        ("orchard=peach; orchard=plum", "plum"),
        ("orchard=plum; ORCHARD=peach", "peach"),
        ("orchard=peach; orchard=", ""),
        ("orchard=", ""),
        ("other=plum", ""),
        ("", ""),
    ];
    let mut count = 0;
    for (cookie, expected_cookie) in cookies {
        for (uri, expected_arg) in queries {
            let headers = [Header {
                name: b"Cookie",
                value: cookie.as_bytes(),
            }];
            let mut tx =
                rules.transaction(Request::with_uri(b"GET", uri.as_bytes()).with_headers(&headers));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            let expected_copy = format!("{expected_arg}|{expected_arg}|fruit|{expected_cookie}");
            assert_eq!(
                tx.tx_get("copy").unwrap(),
                Some(expected_copy.as_bytes()),
                "{uri} {cookie}"
            );
            assert_eq!(tx.messages().len(), 2);
            assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit"));
            let expected_logdata =
                format!("colon={expected_arg};dot={expected_arg};rule=;cookie={expected_cookie}");
            assert_eq!(
                tx.messages()[0].logdata.as_deref(),
                Some(expected_logdata.as_str())
            );
            assert_eq!(tx.messages()[1].rule_id, 286002);
            assert_eq!(
                tx.messages()[1].logdata.as_deref(),
                Some(expected_copy.as_str())
            );
            count += 1;
        }
    }
    assert_eq!(count, 36);
    let mut miss = rules.transaction(Request::new("POST"));
    miss.process_request_headers().unwrap();
    assert_eq!(miss.tx_get("copy").unwrap(), None);
    assert!(miss.messages().is_empty());
}

#[test]
fn member_macro_errors_remain_typed_and_do_not_corrupt_a_fresh_transaction() {
    for selector in ["ARGS:", "ARGS.", "REQUEST_COOKIES:", "REQUEST_COOKIES."] {
        let source = format!(
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:286010,phase:1,pass,log,logdata:'%{{{selector}}}'\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert!(
            matches!(
                tx.process_request_headers(),
                Err(modsec::TransactionError::State(
                    modsec::state::StateError::InvalidMacro(_)
                ))
            ),
            "{selector}"
        );
    }
    let unknown = Engine
        .load("SecAction \"id:286012,phase:1,pass,log,logdata:'%{GARDEN.resource}'\"\n")
        .unwrap_err();
    assert_eq!(unknown.kind(), LoadErrorKind::Syntax);
    // An unclosed runtime assignment remains a typed state error, not an empty
    // expansion fallback, even after another assignment succeeded.
    let rules = Engine.load("SecAction \"id:286011,phase:1,pass,nolog,setvar:TX.before=peach,setvar:TX.copy=%{REQUEST_COOKIES.orchard\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(matches!(
        tx.process_request_headers(),
        Err(modsec::TransactionError::State(
            modsec::state::StateError::InvalidMacro(_)
        ))
    ));
    let clean = rules.transaction(Request::new("GET"));
    assert_eq!(clean.tx_get("before").unwrap(), None);
}
