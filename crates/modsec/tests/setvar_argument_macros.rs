use modsec::{Argument, Engine, Outcome, Request};

#[test]
fn keyed_get_and_post_assignment_macros_feed_later_rules_and_reset_per_transaction() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:91301,phase:1,pass,nolog,setvar:TX.fruit=%{ARGS_GET:fruit},setvar:TX.color=%{ARGS_POST:color}\"\n",
        "SecRule TX:fruit \"@streq plum\" \"id:91302,phase:1,deny,status:419\"\n",
        "SecRule TX:color \"@streq blue\" \"id:91303,phase:1,deny,status:420\"\n",
    )).unwrap();
    let form = [Argument {
        name: b"color",
        value: b"blue",
    }];
    let mut positive = rules.transaction(
        Request::with_uri(b"POST", b"/?fruit=pear&fruit=plum")
            .with_argument_sources(None, Some(&form)),
    );
    assert_eq!(
        positive.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 91302
        }
    );
    assert_eq!(positive.tx_get("fruit").unwrap(), Some(b"plum".as_slice()));
    assert_eq!(positive.tx_get("color").unwrap(), Some(b"blue".as_slice()));

    let mut missing = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(
        missing.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(missing.tx_get("fruit").unwrap(), Some(b"".as_slice()));
    assert_eq!(missing.tx_get("color").unwrap(), Some(b"".as_slice()));
}

#[test]
fn keyed_argument_macros_are_case_insensitive_and_preserve_non_utf8_values() {
    let rules = Engine.load("SecRuleEngine On\nSecAction \"id:91304,phase:1,pass,nolog,setvar:TX.value=%{ARGS_GET:FRUIT}\"\n").unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?fruit=%FF"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("value").unwrap(), Some(&[0xff][..]));
}
