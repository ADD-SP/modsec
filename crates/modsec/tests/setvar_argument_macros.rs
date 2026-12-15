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

#[test]
fn combined_keyed_assignment_prefers_form_and_is_available_to_later_predicate() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:91305,phase:1,pass,nolog,setvar:TX.fruit=%{ARGS:fruit}\"\n",
            "SecRule TX:fruit \"@streq green\" \"id:91306,phase:1,deny,status:421\"\n",
        ))
        .unwrap();
    let query = [Argument {
        name: b"fruit",
        value: b"red",
    }];
    let form = [Argument {
        name: b"fruit",
        value: b"green",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/").with_argument_sources(Some(&query), Some(&form)),
    );
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 421,
            rule_id: 91306
        }
    );
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"green".as_slice()));

    // Combined lookup sees source slices directly, even though the legacy flat view is empty.
    let mut absent = rules
        .transaction(Request::with_uri(b"POST", b"/").with_argument_sources(Some(&[]), Some(&[])));
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(absent.tx_get("fruit").unwrap(), Some(b"".as_slice()));

    let mut reused = rules
        .transaction(Request::with_uri(b"POST", b"/").with_argument_sources(Some(&query), None));
    assert_eq!(reused.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(reused.tx_get("fruit").unwrap(), Some(b"red".as_slice()));
}

#[test]
fn combined_argument_size_scalar_assignment_is_byte_count_and_transaction_local() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:91307,phase:1,pass,nolog,setvar:TX.size=%{ARGS_COMBINED_SIZE}\"\n",
            "SecRule TX:size \"@streq 10\" \"id:91308,phase:1,deny,status:422\"\n",
        ))
        .unwrap();
    let args = [
        Argument {
            name: b"fruit",
            value: b"pear",
        },
        Argument {
            name: b"x",
            value: b"",
        },
    ];
    let mut tx =
        rules.transaction(Request::with_uri(b"GET", b"/").with_argument_sources(Some(&args), None));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 422,
            rule_id: 91308
        }
    );
    assert_eq!(tx.tx_get("size").unwrap(), Some(b"10".as_slice()));

    let mut empty = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(empty.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(empty.tx_get("size").unwrap(), Some(b"0".as_slice()));
}
