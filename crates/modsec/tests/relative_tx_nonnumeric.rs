use modsec::{Engine, Outcome, Request};

#[test]
fn relative_updates_replace_nonnumeric_values_and_are_visible_later_without_leaking() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:82801,phase:1,pass,nolog,setvar:TX.fruit=+%{TX.increment},setvar:TX.signed=-3,setvar:TX.missing=+2,setvar:TX.negative=-2\"\n",
            "SecRule TX:fruit \"@streq 2\" \"id:82802,phase:2,pass,nolog,setvar:TX.later=1\"\n",
        ))
        .unwrap();
    let mut first = rules.transaction(Request::with_uri(b"POST", b"/"));
    first.tx_set("TX.fruit", b"pear").unwrap();
    first.tx_set("TX.signed", b"pear").unwrap();
    first.tx_set("TX.increment", b"2").unwrap();
    first.tx_set("TX.negative", b"pear").unwrap();
    assert_eq!(first.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(first.tx_get("TX.fruit").unwrap(), Some(&b"2"[..]));
    assert_eq!(first.tx_get("TX.signed").unwrap(), Some(&b"-3"[..]));
    assert_eq!(first.tx_get("TX.negative").unwrap(), Some(&b"-2"[..]));
    assert_eq!(first.tx_get("TX.missing").unwrap(), Some(&b"2"[..]));
    assert_eq!(first.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(first.tx_get("TX.later").unwrap(), Some(&b"1"[..]));

    let mut second = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(second.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(second.tx_get("TX.fruit").unwrap(), None);
    assert_eq!(second.tx_get("TX.later").unwrap(), None);
}

#[test]
fn relative_update_error_controls_remain_errors() {
    let rules = Engine
        .load("SecRuleEngine On\nSecAction \"id:82803,phase:1,pass,nolog,setvar:TX.value=+not-a-number\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert!(tx.process_request_headers().is_err());
}

#[test]
fn relative_update_message_labels_later_phase_match() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:82810,phase:1,pass,nolog,setvar:TX.fruit=+2\"\n",
        "SecRule TX:fruit \"@streq 2\" \"id:82811,phase:2,deny,status:451,msg:'fruit_plus_label'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"POST", b"/"));
    tx.tx_set("TX.fruit", b"pear").unwrap();
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 82811
        }
    );
    assert_eq!(
        tx.messages()[0].message.as_deref(),
        Some("fruit_plus_label")
    );
}
