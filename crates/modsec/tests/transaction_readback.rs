use modsec::{Argument, Engine, Header, Request, TransactionReadError};

#[test]
fn public_readback_preserves_repeated_query_bytes_and_tx_compatibility() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let args = [
        Argument {
            name: b"q",
            value: b"apple",
        },
        Argument {
            name: b"q",
            value: b"banana",
        },
        Argument {
            name: b"Empty",
            value: b"",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    let before = tx.readback(b"ARGS:q").unwrap().unwrap();
    assert_eq!(
        before.iter().map(|v| v.bytes.as_ref()).collect::<Vec<_>>(),
        [b"apple".as_slice(), b"banana"]
    );
    assert_eq!(
        before.iter().map(|v| v.key.unwrap()).collect::<Vec<_>>(),
        [b"q".as_slice(), b"q"]
    );
    assert_eq!(
        tx.readback(b"ARGS:empty").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b""
    );
    assert_eq!(tx.readback(b"ARGS:missing").unwrap(), Some(vec![]));
    assert_eq!(
        tx.readback(b"REQUEST_BODY").unwrap_err(),
        TransactionReadError::UnsupportedSelector(b"REQUEST_BODY".to_vec())
    );
    tx.tx_set("fruit", b"mango").unwrap();
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"mango".as_slice()));
    assert_eq!(
        tx.readback(b"TX:fruit").unwrap().unwrap()[0].bytes.as_ref(),
        b"mango"
    );
    tx.process_request_headers().unwrap();
    assert_eq!(tx.readback(b"ARGS:q").unwrap().unwrap().len(), 2);
    let fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.readback(b"TX:fruit").unwrap(), None);
}

#[test]
fn public_readback_observes_processed_form_and_header_labels_without_processing() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let headers = [
        Header {
            name: b"Content-Type",
            value: b"application/x-www-form-urlencoded",
        },
        Header {
            name: b"X-Label",
            value: b"alpha",
        },
        Header {
            name: b"X-Label",
            value: b"beta",
        },
    ];
    let body = b"fruit=apple&fruit=banana&blank=";
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(body),
    );
    assert_eq!(tx.readback(b"ARGS_POST:fruit").unwrap(), Some(vec![]));
    tx.process_request_body().unwrap();
    let fruit = tx.readback(b"ARGS_POST:fruit").unwrap().unwrap();
    assert_eq!(
        fruit.iter().map(|v| v.bytes.as_ref()).collect::<Vec<_>>(),
        [b"apple".as_slice(), b"banana"]
    );
    assert_eq!(
        tx.readback(b"ARGS_POST:blank").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b""
    );
    assert_eq!(
        tx.readback(b"REQUEST_HEADERS:x-label")
            .unwrap()
            .unwrap()
            .iter()
            .map(|v| v.bytes.as_ref())
            .collect::<Vec<_>>(),
        [b"alpha".as_slice(), b"beta"]
    );
    assert_eq!(tx.readback(b"ARGS_POST:missing").unwrap(), Some(vec![]));
}

#[test]
fn form_value_matches_increment_tx_once_per_matching_argument() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule ARGS_POST \"@streq apple\" \"id:98001,phase:2,pass,log,msg:'post-fruit',setvar:TX.post_count=+1\"\nSecRule ARGS \"@streq apple\" \"id:98002,phase:2,pass,log,msg:'all-fruit',setvar:TX.all_count=+1\"\n",
        )
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let body = b"first=apple&second=apple";
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/fruit?")
            .with_headers(&headers)
            .with_request_body(body),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(tx.readback(b"ARGS_GET").unwrap(), Some(vec![]));
    assert_eq!(tx.readback(b"ARGS_POST:missing").unwrap(), Some(vec![]));
    assert_eq!(tx.readback(b"ARGS_POST:first").unwrap(), Some(vec![]));
    tx.process_request_body().unwrap();
    let post = tx.readback(b"ARGS_POST").unwrap().unwrap();
    assert_eq!(post.len(), 2);
    assert_eq!(
        post.iter()
            .map(|item| item.bytes.as_ref())
            .collect::<Vec<_>>(),
        [b"apple".as_slice(), b"apple"]
    );
    let all = tx.readback(b"ARGS").unwrap().unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(tx.tx_get("TX.post_count").unwrap(), Some(b"2".as_slice()));
    assert_eq!(tx.tx_get("TX.all_count").unwrap(), Some(b"2".as_slice()));
    assert_eq!(
        tx.messages()
            .iter()
            .filter(|m| m.message.as_deref() == Some("post-fruit"))
            .count(),
        1
    );
    assert_eq!(
        tx.messages()
            .iter()
            .filter(|m| m.message.as_deref() == Some("all-fruit"))
            .count(),
        1
    );

    let one_body = b"first=apple&second=pear";
    let mut one = rules.transaction(
        Request::with_uri(b"POST", b"/fruit?")
            .with_headers(&headers)
            .with_request_body(one_body),
    );
    one.process_request_headers().unwrap();
    one.process_request_body().unwrap();
    assert_eq!(one.readback(b"ARGS_POST").unwrap().unwrap().len(), 2);
    assert_eq!(one.readback(b"ARGS").unwrap().unwrap().len(), 2);
    assert_eq!(one.tx_get("TX.post_count").unwrap(), Some(b"1".as_slice()));
    assert_eq!(one.tx_get("TX.all_count").unwrap(), Some(b"1".as_slice()));
    assert_eq!(
        one.messages()
            .iter()
            .filter(|m| m.message.as_deref() == Some("post-fruit"))
            .count(),
        1
    );
    assert_eq!(
        one.messages()
            .iter()
            .filter(|m| m.message.as_deref() == Some("all-fruit"))
            .count(),
        1
    );

    let mut none = rules.transaction(
        Request::with_uri(b"POST", b"/fruit?")
            .with_headers(&headers)
            .with_request_body(b"first=pear&second=plum"),
    );
    none.process_request_headers().unwrap();
    none.process_request_body().unwrap();
    assert_eq!(none.readback(b"ARGS_POST").unwrap().unwrap().len(), 2);
    assert_eq!(none.readback(b"ARGS").unwrap().unwrap().len(), 2);
    assert_eq!(none.tx_get("TX.post_count").unwrap(), None);
    assert_eq!(none.tx_get("TX.all_count").unwrap(), None);
    assert!(none.messages().is_empty());
}

#[test]
fn readback_exposes_phase_one_parsed_query_source_without_parsing_implicitly() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/x?q=apple&q=&q=pear&empty"));
    assert_eq!(tx.readback(b"ARGS_GET:q").unwrap(), None);
    tx.process_request_headers().unwrap();
    let values = tx.readback(b"ARGS_GET:q").unwrap().unwrap();
    assert_eq!(
        values
            .iter()
            .map(|value| value.bytes.as_ref())
            .collect::<Vec<_>>(),
        [b"pear".as_slice(), b"", b"apple"]
    );
    assert_eq!(
        tx.readback(b"ARGS:empty").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b""
    );
    assert_eq!(tx.readback(b"ARGS_GET:missing").unwrap(), Some(vec![]));

    let absent = rules.transaction(Request::with_uri(b"GET", b"/x"));
    assert_eq!(absent.readback(b"ARGS_GET").unwrap(), None);
    let mut present_empty = rules.transaction(Request::with_uri(b"GET", b"/x?"));
    present_empty.process_request_headers().unwrap();
    assert_eq!(present_empty.readback(b"ARGS_GET").unwrap(), Some(vec![]));
}

#[test]
fn keyed_query_readback_reverses_only_selected_members() {
    let rules = Engine.load("").unwrap();
    let mut tx = rules.transaction(Request::with_uri(
        b"GET",
        b"/x?fruit=pear&berry=lime&fruit=plum",
    ));
    tx.process_request_headers().unwrap();
    let values = |name: &[u8], tx: &mut modsec::Transaction<'_, '_>| {
        tx.readback(name)
            .unwrap()
            .unwrap()
            .into_iter()
            .map(|value| value.bytes.into_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        values(b"ARGS_GET:fruit", &mut tx),
        [b"plum".to_vec(), b"pear".to_vec()]
    );
    assert_eq!(
        values(b"ARGS_GET", &mut tx),
        [b"pear".to_vec(), b"lime".to_vec(), b"plum".to_vec()]
    );

    let mut swapped = rules.transaction(Request::with_uri(
        b"GET",
        b"/x?fruit=plum&berry=lime&fruit=pear",
    ));
    swapped.process_request_headers().unwrap();
    assert_eq!(
        values(b"ARGS_GET:fruit", &mut swapped),
        [b"pear".to_vec(), b"plum".to_vec()]
    );
    assert_eq!(values(b"ARGS_GET:berry", &mut swapped), [b"lime".to_vec()]);
    assert!(values(b"ARGS_GET:missing", &mut swapped).is_empty());
    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/x?fruit=apple"));
    fresh.process_request_headers().unwrap();
    assert_eq!(values(b"ARGS_GET:fruit", &mut fresh), [b"apple".to_vec()]);
}

#[test]
fn readback_keeps_explicit_query_source_precedence_after_phase_one() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let supplied = [Argument {
        name: b"q",
        value: b"host",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/x?q=uri").with_argument_sources(Some(&supplied), None),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.readback(b"ARGS_GET:q").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"host"
    );
}
