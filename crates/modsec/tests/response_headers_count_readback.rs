use modsec::{Engine, Header, Request, TransactionReadError};

#[test]
fn typed_count_distinguishes_absent_empty_and_counts_duplicates_and_empty_values() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let absent = rules.transaction(Request::new("GET"));
    assert_eq!(absent.response_headers_count(), None);
    assert_eq!(
        absent.readback(b"RESPONSE_HEADERS_COUNT"),
        Err(TransactionReadError::UnsupportedSelector(
            b"RESPONSE_HEADERS_COUNT".to_vec()
        ))
    );

    let empty: [Header<'_>; 0] = [];
    let attached_empty = rules.transaction(Request::new("GET").with_response_headers(&empty));
    assert_eq!(attached_empty.response_headers_count(), Some(0));

    let headers = [
        Header {
            name: b"X-Fruit",
            value: b"pear",
        },
        Header {
            name: b"x-fruit",
            value: b"",
        },
        Header {
            name: b"X-Fruit",
            value: b"plum",
        },
    ];
    let tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    assert_eq!(tx.response_headers_count(), Some(3));
    assert_eq!(tx.response_headers().unwrap().as_ptr(), headers.as_ptr());
    assert_eq!(
        tx.readback(b"RESPONSE_HEADERS:x-fruit")
            .unwrap()
            .unwrap()
            .len(),
        3
    );
    assert!(matches!(
        tx.readback(b"NOT_A_SELECTOR"),
        Err(TransactionReadError::UnsupportedSelector(_))
    ));
}
