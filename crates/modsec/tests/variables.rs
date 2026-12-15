use modsec::{Argument, Header, Request, RequestVariables};
use std::borrow::Cow;

#[test]
fn public_resolution_keeps_order_duplicates_and_borrowed_bytes() {
    let headers = [
        Header {
            name: b"X-Trace",
            value: &[0xff, 0],
        },
        Header {
            name: b"x-trace",
            value: b"second",
        },
    ];
    let args = [
        Argument {
            name: b"mode",
            value: b"",
        },
        Argument {
            name: b"mode",
            value: b"safe",
        },
    ];
    let request = Request::with_uri(b"GET", b"/")
        .with_headers(&headers)
        .with_arguments(&args);

    let values = RequestVariables::request_header(&request, b"x-TRACE");
    assert_eq!(values.len(), 2);
    assert_eq!(values[0].key, Some(&b"X-Trace"[..]));
    assert_eq!(values[0].bytes.as_ref(), &[0xff, 0]);
    assert!(matches!(values[0].bytes, Cow::Borrowed(_)));
    assert_eq!(values[1].bytes.as_ref(), b"second");

    let values = RequestVariables::argument(&request, b"MODE");
    assert_eq!(values.len(), 2);
    assert_eq!(values[0].bytes.as_ref(), b"");
    assert_eq!(values[1].bytes.as_ref(), b"safe");
    assert!(matches!(values[1].bytes, Cow::Borrowed(_)));
}

#[test]
fn argument_name_resolution_preserves_multibyte_and_non_utf8_labels() {
    let names: [&[u8]; 2] = ["café".as_bytes(), &[b'x', 0xff]];
    let args = [
        Argument {
            name: names[0],
            value: b"green",
        },
        Argument {
            name: names[1],
            value: b"blue",
        },
    ];
    let request = Request::with_uri(b"GET", b"/").with_arguments(&args);
    let resolved = RequestVariables::resolve(&request, b"ARGS").unwrap();
    assert_eq!(resolved[0].key, Some(names[0]));
    assert_eq!(resolved[1].key, Some(names[1]));
    assert_eq!(resolved[0].key.unwrap().as_ptr(), names[0].as_ptr());
    assert_eq!(resolved[1].key.unwrap().as_ptr(), names[1].as_ptr());
}

#[test]
fn collection_selectors_count_occurrences_and_distinguish_absence() {
    let request = Request::with_uri(b"GET", b"/").with_headers(&[
        Header {
            name: b"X-A",
            value: b"1",
        },
        Header {
            name: b"X-A",
            value: b"2",
        },
    ]);
    let values = RequestVariables::resolve(&request, b"request_headers").unwrap();
    assert_eq!(values.len(), 2);
    assert_eq!(
        RequestVariables::resolve(&request, b"REQUEST_HEADERS_COUNT").unwrap()[0]
            .bytes
            .as_ref(),
        b"2"
    );
    assert_eq!(
        RequestVariables::resolve(&request, b"response_headers"),
        None
    );
    let empty = request.with_response_headers(&[]);
    assert_eq!(
        RequestVariables::resolve(&empty, b"RESPONSE_HEADERS"),
        Some(Vec::new())
    );
    assert_eq!(
        RequestVariables::resolve(&empty, b"RESPONSE_HEADERS_COUNT").unwrap()[0]
            .bytes
            .as_ref(),
        b"0"
    );
}

#[test]
fn response_header_key_lookup_is_case_insensitive_and_borrowed() {
    let response = [
        Header {
            name: b"Fruit",
            value: &[0xff, 0],
        },
        Header {
            name: b"COLOR",
            value: b"blue",
        },
        Header {
            name: b"fruit",
            value: b"pear",
        },
    ];
    let request = Request::new("GET").with_response_headers(&response);
    let values = RequestVariables::resolve(&request, b"response_headers:FRUIT").unwrap();
    assert_eq!(values.len(), 2);
    assert_eq!(values[0].key, Some(&b"Fruit"[..]));
    assert_eq!(values[0].bytes.as_ref(), &[0xff, 0]);
    assert!(matches!(values[0].bytes, Cow::Borrowed(_)));
    assert_eq!(values[1].bytes.as_ref(), b"pear");
    assert!(
        RequestVariables::resolve(&request, b"RESPONSE_HEADERS:missing")
            .unwrap()
            .is_empty()
    );
}
