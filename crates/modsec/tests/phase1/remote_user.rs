use modsec::{Engine, LoadErrorKind, Request};

#[test]
fn remote_user_is_host_supplied_and_missing_values_do_not_match() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REMOTE_USER \"@streq synthetic-label\" \"id:332201,phase:1,pass,msg:'label'\"\n",
        ))
        .expect("REMOTE_USER rules should load");

    let mut present = rules.transaction(Request::new("GET").with_remote_user(b"synthetic-label"));
    present.process_request_headers().expect("phase should run");
    assert_eq!(
        present
            .messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [332201]
    );
    let value = present.readback(b"REMOTE_USER").unwrap().unwrap();
    assert_eq!(value.len(), 1);
    assert_eq!(value[0].bytes.as_ref(), b"synthetic-label");
    assert_eq!(value[0].key, None);

    let empty_rules = Engine.load("SecRuleEngine On\n").unwrap();
    let mut empty = empty_rules.transaction(Request::new("GET").with_remote_user(b""));
    empty.process_request_headers().expect("phase should run");
    let value = empty.readback(b"REMOTE_USER").unwrap().unwrap();
    assert_eq!(value.len(), 1);
    assert_eq!(value[0].bytes.as_ref(), b"");

    let mut absent = rules.transaction(Request::new("GET"));
    absent.process_request_headers().expect("phase should run");
    assert!(absent.readback(b"REMOTE_USER").unwrap().is_none());
    assert!(absent.messages().is_empty(), "absent labels must not match");

    let mut different = rules.transaction(Request::new("GET").with_remote_user(b"other-label"));
    different
        .process_request_headers()
        .expect("phase should run");
    assert!(
        different.messages().is_empty(),
        "different labels must not match"
    );
}

#[test]
fn remote_user_accepts_arbitrary_label_bytes() {
    let bytes = [0xff, 0x00, b'x'];
    let rules = Engine
        .load("SecRuleEngine On\nSecRule REMOTE_USER \"@streq x\" \"id:332203,phase:1,pass\"\n")
        .expect("variable loads independently of request value");
    let mut tx = rules.transaction(Request::new("GET").with_remote_user(&bytes));
    tx.process_request_headers().expect("phase should run");
    assert_eq!(
        tx.readback(b"REMOTE_USER").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        bytes
    );
}

#[test]
fn remote_user_is_rejected_as_a_rule_name_when_misspelled() {
    let error = Engine
        .load("SecRuleEngine On\nSecRule REMOTE_USERS \"@streq x\" \"id:332204,phase:1,pass\"\n")
        .expect_err("unknown variable remains an explicit load error");
    assert_eq!(error.kind(), LoadErrorKind::Unsupported);
}
