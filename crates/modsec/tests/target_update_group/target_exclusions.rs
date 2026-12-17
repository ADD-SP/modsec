use modsec::{Argument, Header, Request, target_list::Compiled};

#[test]
fn compiled_selectors_apply_exclusions_to_borrowed_candidates() {
    let headers = [
        Header {
            name: b"Cookie",
            value: b"secret",
        },
        Header {
            name: b"X-Trace",
            value: b"\xff",
        },
        Header {
            name: b"X-Trace",
            value: b"again",
        },
        Header {
            name: b"X-Skip",
            value: b"no",
        },
    ];
    let args = [
        Argument {
            name: b"alpha",
            value: b"1",
        },
        Argument {
            name: b"alpine",
            value: b"2",
        },
        Argument {
            name: b"empty",
            value: b"",
        },
    ];
    let request = Request::new("GET")
        .with_headers(&headers)
        .with_arguments(&args);

    let exact = Compiled::new(
        "REQUEST_HEADERS|!REQUEST_HEADERS:Cookie|!REQUEST_HEADERS:X-Skip|ARGS|!ARGS:empty",
    )
    .unwrap();
    let got = exact.select(&request).unwrap();
    assert_eq!(
        got.iter().map(|c| (c.name, c.value)).collect::<Vec<_>>(),
        [
            (&b"X-Trace"[..], &b"\xff"[..]),
            (&b"X-Trace"[..], &b"again"[..]),
            (&b"alpha"[..], &b"1"[..]),
            (&b"alpine"[..], &b"2"[..]),
        ]
    );
    assert!(std::ptr::eq(
        got[0].value.as_ptr(),
        headers[1].value.as_ptr()
    ));

    let patterned = Compiled::new("ARGS|!ARGS:/^alp/|ARGS:alpha").unwrap();
    let got = patterned.select(&request).unwrap();
    assert_eq!(
        got.iter().map(|c| c.name).collect::<Vec<_>>(),
        [&b"empty"[..]]
    );

    let alternation = Compiled::new("ARGS:/^(alpha|alpine)$/|!ARGS:alpha").unwrap();
    assert_eq!(
        alternation
            .select(&request)
            .unwrap()
            .iter()
            .map(|c| c.name)
            .collect::<Vec<_>>(),
        [&b"alpine"[..]]
    );

    // The ordinary positive request-header fallback remains literal when its
    // slash-delimited expression is malformed, but exclusions must reject it.
    assert!(Compiled::new("REQUEST_HEADERS:/[/").is_ok());
    assert!(Compiled::new("REQUEST_HEADERS|!REQUEST_HEADERS:/[/").is_err());
    assert!(Compiled::new("REQUEST_BODY|!REQUEST_BODY:foo").is_err());
    let absent = Request::new("GET");
    assert!(exact.select(&absent).unwrap().is_empty());
    let empty = Request::new("GET").with_arguments(&[]);
    assert!(exact.select(&empty).unwrap().is_empty());
}
