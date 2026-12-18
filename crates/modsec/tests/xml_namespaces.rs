use modsec::{Engine, Outcome, Request};

fn run(selector: &str, bindings: &str, body: &[u8]) -> Outcome {
    let source = format!(
        "SecRuleEngine On\nSecAction \"id:318301,phase:1,pass,nolog,ctl:requestBodyProcessor=XML\"\nSecRule {selector} \"@streq pear\" \"id:318302,phase:2,deny,status:403{suffix}\"\n",
        suffix = if bindings.is_empty() {
            String::new()
        } else {
            format!(",{bindings}")
        }
    );
    let rules = Engine.load(&source).unwrap();
    let mut tx = rules.transaction(Request::new("POST").with_request_body(body));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    tx.process_request_body().unwrap()
}

#[test]
fn namespace_bindings_resolve_element_prefixes_and_repeated_prefixes() {
    let xml = br#"<r xmlns:a="http://one" xmlns:b="http://two"><a:item>pear</a:item><b:item>pear</b:item></r>"#;
    assert_eq!(
        run("XML:/r/a:item", "xmlns:a=http://one", xml),
        Outcome::Deny {
            status: 403,
            rule_id: 318302_u64
        }
    );
    assert_eq!(
        run(
            "XML:/r/a:item/a:child",
            "xmlns:a=http://one",
            br#"<r xmlns:a="http://one"><a:item><a:child>pear</a:child></a:item></r>"#
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 318302_u64
        }
    );
    assert_eq!(
        run(
            "XML:/r/b:item",
            "xmlns:a=http://one,xmlns:b=http://two",
            xml
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 318302_u64
        }
    );
    assert_eq!(
        run("XML:/r/a:item", "xmlns:a=http://different", xml),
        Outcome::Continue
    );
}

#[test]
fn unprefixed_element_selector_does_not_match_namespaced_element() {
    let xml = br#"<r xmlns="urn:default"><item>pear</item></r>"#;
    assert_eq!(run("XML:/r/item", "", xml), Outcome::Continue);
}

#[test]
fn xmlns_rejects_malformed_or_unsupported_bindings() {
    for action in [
        "xmlns",
        "xmlns:a",
        "xmlns:=http://one",
        "xmlns:a=https://one",
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule XML:/r/a:item \"@streq pear\" \"id:318399,phase:2,pass,{action}\"\n"
        );
        assert!(Engine.load(&source).is_err(), "accepted {action}");
    }
}

#[test]
fn native_single_quoted_namespace_uri_is_accepted_and_matches_xml() {
    let rules = Engine
        .load("SecRuleEngine On\nSecAction \"id:318300,phase:1,pass,nolog,ctl:requestBodyProcessor=XML\"\nSecRule XML:/r/a:item \"@streq pear\" \"id:318398,phase:2,deny,status:403,xmlns:a='http://one'\"\n")
        .expect("native namespace action syntax loads");
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_request_body(br#"<r xmlns:a="http://one"><a:item>pear</a:item></r>"#),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 318398
        }
    );
}
