use modsec::{Engine, Header, Outcome, Request};

#[test]
fn setuid_expands_macros_and_is_visible_to_later_rules_and_host() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:932421,phase:1,pass,setuid:%{REQUEST_HEADERS:X-fruit}\"\nSecAction \"id:932422,phase:1,pass,log,msg:'selected',logdata:'%{USERID}'\"\n",
        )
        .expect("macro setuid should load");
    let headers = [Header {
        name: b"X-fruit",
        value: b"apple",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("apple"));
    let userid = tx.readback(b"USERID").unwrap().unwrap();
    assert_eq!(userid.len(), 1);
    assert_eq!(userid[0].key, None);
    assert_eq!(userid[0].bytes.as_ref(), b"apple");
}

#[test]
fn setuid_empty_macro_and_other_transactions_are_isolated() {
    let rules = Engine
        .load("SecRuleEngine On\nSecAction \"id:932431,phase:1,pass,setuid:%{TX.missing}\"\n")
        .expect("empty macro expansion remains valid input");
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.readback(b"USERID").unwrap().unwrap()[0].bytes.as_ref(),
        b""
    );

    let unset = Engine.load("SecRuleEngine On\n").unwrap();
    let fresh = unset.transaction(Request::new("GET"));
    assert_eq!(fresh.readback(b"USERID").unwrap(), None);
}

#[test]
fn setuid_rejects_empty_literal() {
    let error = Engine
        .load("SecRuleEngine On\nSecAction \"id:932441,phase:1,pass,setuid:\"\n")
        .expect_err("empty literal identifier is invalid");
    assert_eq!(error.line(), 2);
}
