use modsec::{Engine, Header, Request, TransactionReadError};

#[test]
fn response_content_type_readback_borrows_effective_last_header_token() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let headers = [
        Header {
            name: b"Content-Type",
            value: b"text/plain; charset=utf-8",
        },
        Header {
            name: b"x-fruit",
            value: b"pear",
        },
        Header {
            name: b"content-type",
            value: b"application/fruit",
        },
    ];
    let tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    let values = tx.readback(b"response_content_type").unwrap().unwrap();
    assert_eq!(values.len(), 1);
    assert_eq!(values[0].key, None);
    assert_eq!(values[0].bytes.as_ref(), b"application/fruit");
    assert!(matches!(values[0].bytes, std::borrow::Cow::Borrowed(_)));
}

#[test]
fn absent_headers_differ_from_attached_headers_without_content_type() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let absent = rules.transaction(Request::new("GET"));
    assert_eq!(absent.readback(b"RESPONSE_CONTENT_TYPE").unwrap(), None);
    let empty_headers: [Header<'_>; 0] = [];
    let attached = rules.transaction(Request::new("GET").with_response_headers(&empty_headers));
    let values = attached
        .readback(b"RESPONSE_CONTENT_TYPE")
        .unwrap()
        .unwrap();
    assert_eq!(values.len(), 1);
    assert_eq!(values[0].bytes.as_ref(), b"");
    assert!(matches!(values[0].bytes, std::borrow::Cow::Borrowed(_)));
    assert!(matches!(
        attached.readback(b"RESPONSE_CONTENT_TYPE:foo"),
        Err(TransactionReadError::UnsupportedSelector(_))
    ));
}

#[test]
fn response_content_type_preserves_value_whitespace_and_empty_field() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let empty = [Header {
        name: b"Content-Type",
        value: b"",
    }];
    let tx = rules.transaction(Request::new("GET").with_response_headers(&empty));
    assert_eq!(
        tx.readback(b"RESPONSE_CONTENT_TYPE").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b""
    );
    let spaced = [Header {
        name: b"Content-Type",
        value: b" text/plain ; charset=utf-8",
    }];
    let tx = rules.transaction(Request::new("GET").with_response_headers(&spaced));
    assert_eq!(
        tx.readback(b"RESPONSE_CONTENT_TYPE").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b" text/plain "
    );
}

#[test]
fn non_static_borrowed_response_headers_can_move_with_transaction_to_scoped_thread() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let value = String::from("text/plain; charset=utf-8");
    let headers = [Header {
        name: b"Content-Type",
        value: value.as_bytes(),
    }];
    let tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    std::thread::scope(|scope| {
        scope
            .spawn(move || {
                let values = tx.readback(b"RESPONSE_CONTENT_TYPE").unwrap().unwrap();
                assert_eq!(values[0].bytes.as_ref(), b"text/plain");
                assert!(matches!(values[0].bytes, std::borrow::Cow::Borrowed(_)));
            })
            .join()
            .unwrap();
    });
}
