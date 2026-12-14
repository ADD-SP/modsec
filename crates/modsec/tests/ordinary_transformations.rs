use modsec::{Engine, Outcome, Request};

fn run(rule: &str, value: &[u8]) -> Outcome {
    let source = format!("SecRuleEngine On\n{rule}\n");
    let rules = Engine.load(&source).unwrap();
    let mut tx = rules.transaction(Request::with_uri(value, b"/"));
    tx.process_request_headers().unwrap()
}

#[test]
fn ordinary_rules_execute_new_transformations_and_preserve_order_and_reset() {
    assert_eq!(
        run(
            "SecRule REQUEST_METHOD \"@streq FUJI\" \"id:93302,phase:1,deny,status:403,t:uppercase\"",
            b"fuji"
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 93302
        }
    );
    assert_eq!(
        run(
            "SecRule REQUEST_METHOD \"@streq pear\t \" \"id:93303,phase:1,deny,status:403,t:trimLeft\"",
            b" \tpear\t "
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 93303
        }
    );
    assert_eq!(
        run(
            "SecRule REQUEST_METHOD \"@streq  \tpear\" \"id:93304,phase:1,deny,status:403,t:trimRight\"",
            b" \tpear\t "
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 93304
        }
    );
    assert_eq!(
        run(
            "SecRule REQUEST_METHOD \"@streq a  b\" \"id:93305,phase:1,deny,status:403,t:replaceNulls\"",
            b"a\0\0b"
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 93305
        }
    );
    assert_eq!(
        run(
            "SecRule REQUEST_METHOD \"@streq fuji\" \"id:93306,phase:1,deny,status:403,t:uppercase,t:none\"",
            b"fuji"
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 93306
        }
    );
    assert!(Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq x\" \"id:93307,phase:1,pass,t:notARealTransform\"\n").is_err());
}
