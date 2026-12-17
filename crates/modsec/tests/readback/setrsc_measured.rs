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
        let mut tx = rules.transaction(Request::with_uri(*method, *uri).with_protocol(b"HTTP/1.1"));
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
