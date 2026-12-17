//! Escaped delimiters in outer action arguments must not truncate metadata.
use modsec::{Engine, Outcome, Request};

#[test]
fn escaped_final_inner_quote_is_retained_in_logdata_and_controls() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            r#"SecRule REQUEST_METHOD "@streq GET" "id:78102,phase:1,pass,log,msg:'apple \"pear\"',logdata:'plum \"peach\"'"#,
            "\n",
            r#"SecRule REQUEST_METHOD "@streq GET" "id:78104,phase:1,pass,log"#,
            "\n",
            r#"SecRule REQUEST_METHOD "@streq HEAD" "id:78101,phase:1,pass,log,msg:'apple',logdata:'pear'"#,
            "\n",
            r#"SecRule REQUEST_METHOD "@streq POST" "id:78103,phase:1,pass,nolog,msg:'cherry',logdata:'melon'"#,
        ))
        .unwrap();

    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(tx.messages()[0].rule_id, 78102);
    assert_eq!(
        tx.messages()[0].message.as_deref(),
        Some(r#"apple \"pear\""#)
    );
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some(r#"plum \"peach\""#)
    );
    assert_eq!(tx.messages()[1].rule_id, 78104);
    assert_eq!(tx.messages()[1].message, None);
    assert_eq!(tx.messages()[1].logdata, None);

    let mut reused = rules.transaction(Request::new("GET"));
    assert_eq!(reused.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        reused.messages()[0].logdata.as_deref(),
        Some(r#"plum \"peach\""#)
    );
    assert_eq!(reused.messages().len(), 2);

    let mut control = rules.transaction(Request::new("HEAD"));
    assert_eq!(
        control.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(control.messages()[0].logdata.as_deref(), Some("pear"));

    let mut nolog = rules.transaction(Request::new("POST"));
    assert_eq!(nolog.process_request_headers().unwrap(), Outcome::Continue);
    assert!(nolog.messages().is_empty());
}
