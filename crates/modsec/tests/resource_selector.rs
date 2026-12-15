use modsec::{Engine, Outcome, Request};

#[test]
fn resource_literal_selector_reads_bound_shared_member_on_fresh_transactions() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:51108,phase:1,pass,nolog,initcol:resource=basket-apple"
SecRule REQUEST_METHOD "@streq HEAD" "id:51109,phase:1,pass,nolog,initcol:resource=basket-pear"
SecRule RESOURCE:apple "@streq pear" "id:51101,phase:1,deny,status:403,nolog"
SecRule RESOURCE:plum "@rx ^$" "id:51103,phase:1,deny,status:404,nolog"
"#,
        )
        .unwrap();

    let writer = rules.transaction(Request::new("PUT"));
    writer
        .bind_resource("basket-apple")
        .unwrap()
        .set("apple", b"pear".as_slice())
        .unwrap();

    let mut reader = rules.transaction(Request::new("GET"));
    assert_eq!(
        reader.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 51101
        }
    );

    let absent_rules = Engine.load("SecRuleEngine On\nSecRule RESOURCE:apple \"@streq pear\" \"id:51111,phase:1,deny,status:403,nolog\"\n").unwrap();
    let mut absent = absent_rules.transaction(Request::new("GET"));
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);
    assert!(absent.messages().is_empty());

    let mut other_key = rules.transaction(Request::new("HEAD"));
    assert_eq!(
        other_key.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert!(other_key.messages().is_empty());
}

#[test]
fn resource_selector_rejects_unsupported_selector_forms() {
    for target in ["RESOURCE:", "RESOURCE:bad-key", "RESOURCE:%{TX.key}"] {
        let source = format!(
            "SecRuleEngine On\nSecRule {target} \"@streq pear\" \"id:51120,phase:1,pass,nolog\"\n"
        );
        assert!(Engine.load(&source).is_err(), "accepted {target}");
    }
}
