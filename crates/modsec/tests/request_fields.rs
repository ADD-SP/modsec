use modsec::{Argument, Header, Request};

#[test]
fn request_fields_borrow_bytes_and_preserve_duplicates() {
    let uri = b"/p%2Fq?x=1&x=2";
    let headers = [
        Header {
            name: b"X-A",
            value: b"\xff",
        },
        Header {
            name: b"X-A",
            value: b"two",
        },
    ];
    let args = [
        Argument {
            name: b"x",
            value: b"1",
        },
        Argument {
            name: b"x",
            value: b"2",
        },
    ];
    let request = Request::with_uri(b"GET", uri)
        .with_headers(&headers)
        .with_arguments(&args);
    assert_eq!(request.uri(), &uri[..]);
    assert_eq!(request.uri_path(), Some(&b"/p%2Fq"[..]));
    assert_eq!(request.uri_query(), Some(&b"x=1&x=2"[..]));
    assert_eq!(request.headers(), &headers);
    assert_eq!(request.arguments(), &args);
}

#[test]
fn request_uri_without_query_and_empty_query_are_distinct() {
    assert_eq!(Request::with_uri(b"GET", b"/path").uri_query(), None);
    assert_eq!(
        Request::with_uri(b"GET", b"/path?").uri_query(),
        Some(&b""[..])
    );
}

#[test]
fn request_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<Request<'static>>();
}

#[test]
fn uri_splits_only_at_first_question_mark_and_preserves_bytes() {
    let uri = b"/p?x=1?y=%ff";
    let request = Request::with_uri(b"GET", uri);
    assert_eq!(request.uri_path(), Some(&b"/p"[..]));
    assert_eq!(request.uri_query(), Some(&b"x=1?y=%ff"[..]));
    assert_eq!(request.uri(), uri.as_slice());
}

#[test]
fn empty_uri_and_non_utf8_argument_values_are_borrowed() {
    let uri: &[u8] = b"";
    let args = [Argument {
        name: b"k",
        value: &[0xff, 0x00],
    }];
    let request = Request::with_uri(b"GET", uri).with_arguments(&args);
    assert_eq!(request.uri_path(), Some(&b""[..]));
    assert_eq!(request.uri_query(), None);
    assert_eq!(request.arguments()[0].value, &[0xff, 0]);
    assert_eq!(
        request.arguments()[0].value.as_ptr(),
        args[0].value.as_ptr()
    );
}

#[test]
fn method_bytes_are_borrowed_without_utf8_conversion() {
    let method = [0xff, b'X'];
    let request = Request::with_uri(&method, b"/example");
    assert_eq!(request.method(), &method);
    assert_eq!(request.method().as_ptr(), method.as_ptr());
}
