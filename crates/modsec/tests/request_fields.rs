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
    let request = Request::new("GET")
        .with_uri(uri)
        .with_headers(&headers)
        .with_arguments(&args);
    assert_eq!(request.uri(), Some(&uri[..]));
    assert_eq!(request.uri_path(), Some(&b"/p%2Fq"[..]));
    assert_eq!(request.uri_query(), Some(&b"x=1&x=2"[..]));
    assert_eq!(request.headers(), &headers);
    assert_eq!(request.arguments(), &args);
}

#[test]
fn request_uri_without_query_and_empty_query_are_distinct() {
    assert_eq!(Request::new("GET").with_uri(b"/path").uri_query(), None);
    assert_eq!(
        Request::new("GET").with_uri(b"/path?").uri_query(),
        Some(&b""[..])
    );
}

#[test]
fn request_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<Request<'static>>();
}
