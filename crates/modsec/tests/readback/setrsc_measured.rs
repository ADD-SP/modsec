//! Public message readback regressions from the preserved paired fruit inputs.
//! These assert logged RESOURCE values, not TX host-map visibility.
use modsec::{Engine, Outcome, Request};

fn check(source: &str, expected: &[&[(&str, &str)]]) {
    let rules = Engine.load(source).expect("measured input must load");
    let requests: &[(&[u8], &[u8])] = &[
        (b"GET", b"/apple"),
        (b"POST", b"/pear"),
        (b"GET", b"/apple"),
    ];
    assert_eq!(expected.len(), requests.len());
    for (index, ((method, uri), expected)) in requests.iter().zip(expected).enumerate() {
        let mut tx = rules.transaction(Request::with_uri(method, uri).with_protocol(b"HTTP/1.1"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let actual: Vec<_> = tx
            .messages()
            .iter()
            .map(|m| {
                (
                    m.message.as_deref().unwrap_or(""),
                    m.logdata.as_deref().unwrap_or(""),
                )
            })
            .collect();
        assert_eq!(
            actual, *expected,
            "ordered messages for transaction {index}"
        );
    }
}

#[test]
fn deferred_binding_writes_old_record_before_switch() {
    let expected: &[(&str, &str)] = &[
        ("bind-apple", ""),
        ("write-pear", ""),
        ("switch-write", "plum"),
        ("quince-read", ""),
        ("return-apple", ""),
        ("apple-read", "plum"),
    ];
    check(
        include_str!("setrsc_measured/core-deferred-write.conf"),
        &[expected; 3],
    );
}

#[test]
fn freshly_bound_transaction_reads_persisted_record_not_previous_binding() {
    let first: &[(&str, &str)] = &[
        ("earlier-fruit", ""),
        ("bind", ""),
        ("bound-fruit", ""),
        ("write", ""),
        ("later-fruit", "pear"),
        ("predicate-pear", ""),
    ];
    let later: &[(&str, &str)] = &[
        ("earlier-fruit", ""),
        ("bind", ""),
        ("bound-fruit", "pear"),
        ("write", ""),
        ("later-fruit", "pear"),
        ("predicate-pear", ""),
    ];
    check(
        include_str!("setrsc_measured/core-separate-apple.conf"),
        &[first, later, later],
    );
}

#[test]
fn changed_key_isolates_records_and_rebinding_restores_each_value() {
    let first: &[(&str, &str)] = &[
        ("apple-bind", ""),
        ("apple-write", ""),
        ("apple-fruit", "pear"),
        ("quince-bind", ""),
        ("quince-fruit", ""),
        ("quince-write", ""),
        ("apple-return", ""),
        ("apple-return-fruit", "pear"),
        ("quince-return", ""),
        ("quince-return-fruit", "plum"),
    ];
    let later: &[(&str, &str)] = &[
        ("apple-bind", ""),
        ("apple-write", ""),
        ("apple-fruit", "pear"),
        ("quince-bind", ""),
        ("quince-fruit", "plum"),
        ("quince-write", ""),
        ("apple-return", ""),
        ("apple-return-fruit", "pear"),
        ("quince-return", ""),
        ("quince-return-fruit", "plum"),
    ];
    check(
        include_str!("setrsc_measured/core-separate-rebind.conf"),
        &[first, later, later],
    );
}

#[test]
fn unbound_fresh_transaction_does_not_inherit_post_binding() {
    let unbound: &[(&str, &str)] = &[("before-write-fruit", ""), ("after-write-fruit", "")];
    let bound: &[(&str, &str)] = &[
        ("post-bind", ""),
        ("before-write-fruit", ""),
        ("post-write", ""),
        ("after-write-fruit", "pear"),
    ];
    check(
        include_str!("setrsc_measured/core-fresh-control.conf"),
        &[unbound, bound, unbound],
    );
}

#[test]
fn setrsc_binding_is_shared_only_for_same_key_across_rule_generations() {
    use modsec::collections::ResourceCollection;

    let shared = ResourceCollection::new();
    let first_generation = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:215101,phase:1,pass,nolog,setrsc:apple\"\n",
            "SecAction \"id:215102,phase:1,pass,nolog,setvar:RESOURCE.color=red\"\n",
        ))
        .unwrap()
        .with_resource_state(&shared);
    let mut first = first_generation.transaction(Request::new("GET"));
    first.process_request_headers().unwrap();

    let second_generation = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:215103,phase:1,pass,nolog,setrsc:apple\"\n",
            "SecRule RESOURCE:color \"@streq red\" \"id:215104,phase:1,pass,log,msg:'shared-generation'\"\n",
        ))
        .unwrap()
        .with_resource_state(&shared);
    let mut second = second_generation.transaction(Request::new("GET"));
    second.process_request_headers().unwrap();
    assert_eq!(
        second
            .messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [215104]
    );

    let isolated_generation = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:215105,phase:1,pass,nolog,setrsc:apple\"\n",
            "SecRule RESOURCE:color \"@streq red\" \"id:215106,phase:1,pass,log,msg:'must-not-leak'\"\n",
        ))
        .unwrap();
    let mut isolated = isolated_generation.transaction(Request::new("GET"));
    isolated.process_request_headers().unwrap();
    assert!(isolated.messages().is_empty());

    let different_key_generation = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:215107,phase:1,pass,nolog,setrsc:pear\"\n",
            "SecRule RESOURCE:color \"@streq red\" \"id:215108,phase:1,pass,log,msg:'must-not-cross-key'\"\n",
        ))
        .unwrap()
        .with_resource_state(&shared);
    let mut different_key = different_key_generation.transaction(Request::new("GET"));
    different_key.process_request_headers().unwrap();
    assert!(different_key.messages().is_empty());
}

#[test]
fn ordinary_message_expands_explicitly_selected_resource_member() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:215120,phase:1,pass,log,setrsc:apple,setvar:RESOURCE.label=pear,msg:'selected=%{RESOURCE.label}'\"\n",
            "SecAction \"id:215121,phase:1,pass,log,setvar:RESOURCE.label=pear,msg:'later=%{RESOURCE.label}'\"\n",
        ))
        .expect("ordinary message rule loads");
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    let messages: Vec<_> = tx
        .messages()
        .iter()
        .map(|message| message.message.as_deref().unwrap_or(""))
        .collect();
    assert_eq!(messages, ["selected=pear", "later=pear"]);
}

#[test]
fn ordinary_message_and_logdata_distinguish_unbound_from_selected_empty_key() {
    use modsec::{Header, collections::ResourceCollection};

    let shared = ResourceCollection::new();
    let writer = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:215130,phase:1,pass,nolog,initcol:resource=%{REQUEST_HEADERS:X-Bucket}\"\n",
            "SecAction \"id:215131,phase:1,pass,nolog,setvar:RESOURCE.label=plum\"\n",
        ))
        .expect("empty dynamic RESOURCE key rules load")
        .with_resource_state(&shared);
    let empty_bucket = [Header {
        name: b"X-Bucket",
        value: b"",
    }];
    let mut write = writer.transaction(Request::new("GET").with_headers(&empty_bucket));
    write.process_request_headers().unwrap();
    assert_eq!(write.resource_collection_key(), Some(""));

    let reader = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:215127,phase:1,pass,log,msg:'empty=%{RESOURCE.label}',logdata:'empty=%{RESOURCE.label}'\"\n",
            "SecAction \"id:215128,phase:1,pass,nolog,setvar:RESOURCE.label=pear\"\n",
            "SecAction \"id:215132,phase:1,pass,log,msg:'unbound=%{RESOURCE.label}',logdata:'unbound=%{RESOURCE.label}'\"\n",
            "SecAction \"id:215133,phase:1,pass,nolog,initcol:resource=%{REQUEST_HEADERS:X-Bucket}\"\n",
            "SecAction \"id:215134,phase:1,pass,log,msg:'selected=%{RESOURCE.label}',logdata:'selected=%{RESOURCE.label}'\"\n",
        ))
        .expect("empty-key readback rules load")
        .with_resource_state(&shared);
    let mut read = reader.transaction(Request::new("GET").with_headers(&empty_bucket));
    read.process_request_headers().unwrap();
    assert_eq!(
        read.messages()
            .iter()
            .map(|message| (
                message.message.as_deref().unwrap_or(""),
                message.logdata.as_deref().unwrap_or(""),
            ))
            .collect::<Vec<_>>(),
        [
            ("empty=", "empty="),
            ("unbound=pear", "unbound=pear"),
            ("selected=plum", "selected=plum"),
        ]
    );
}
