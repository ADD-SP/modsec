use modsec::{Cookie, CookieHeaders, Header};

#[test]
fn preserves_order_duplicates_and_bytes_across_cookie_headers() {
    let headers = [
        Header {
            name: b"cookie",
            value: b"a=1; A=2; malformed; empty=; quoted=\"x y\"",
        },
        Header {
            name: b"Cookie",
            value: b"a=\xff",
        },
        Header {
            name: b"X-Cookie",
            value: b"ignored=yes",
        },
    ];
    let view = CookieHeaders::new(&headers);
    let actual: Vec<_> = view.iter().collect();
    assert_eq!(
        actual,
        [
            Cookie {
                name: b"a",
                value: b"1"
            },
            Cookie {
                name: b"A",
                value: b"2"
            },
            Cookie {
                name: b"empty",
                value: b""
            },
            Cookie {
                name: b"quoted",
                value: b"x y"
            },
            Cookie {
                name: b"a",
                value: b"\xff"
            },
        ]
    );
    assert_eq!(
        view.find(b"a").map(|c| c.value).collect::<Vec<_>>(),
        [b"1".as_slice(), b"\xff"]
    );
}

#[test]
fn handles_empty_headers_and_malformed_fragments() {
    let headers = [Header {
        name: b"Cookie",
        value: b"; =bad; noeq; \t",
    }];
    assert_eq!(CookieHeaders::new(&headers).iter().count(), 0);
    assert_eq!(CookieHeaders::new(&[]).iter().next(), None);
}
