use modsec::{Engine, Header, Outcome, Request};

#[test]
fn strict_decode_prefix_chains_and_isolates_transactions() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq 4150504c45\" \"id:27901,phase:1,deny,status:409,t:none,t:base64Decode,t:uppercase,t:hexEncode,chain\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"t:none\"\n",
    )).unwrap();
    for (input, method, matches) in [
        (b"YXBwbGU=\0cGVhcg==".as_slice(), b"GET".as_slice(), true),
        (b"YXBwbGU=\0!", b"GET", true),
        (b"YXBwbGU=\0!", b"POST", false),
        (b"YXBwbGU\0=", b"GET", false),
        (b"YXBwbGU=\x01", b"GET", false),
        (b"\0YXBwbGU=", b"GET", false),
        (b"YXBwbGU=", b"GET", true),
        (b"cGVhcg==", b"GET", false),
    ] {
        let headers = [Header {
            name: b"X-Fruit",
            value: input,
        }];
        let mut tx = rules.transaction(Request::with_uri(method, b"/fruit").with_headers(&headers));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            if matches {
                Outcome::Deny {
                    status: 409,
                    rule_id: 27901,
                }
            } else {
                Outcome::Continue
            },
            "{input:?}, {method:?}"
        );
    }
}

#[test]
fn rejected_prefix_retains_suffix_for_later_transformation() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq YXBWBGC=\" \"id:27902,phase:1,deny,t:none,t:base64Decode,t:removeNulls,t:uppercase\"\n",
    )).unwrap();
    // The invalid, unpadded prefix is not decoded. Fallback includes NUL and '='.
    let headers = [Header {
        name: b"X-Fruit",
        value: b"YXBwbgc\0=",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 27902
        }
    );
    assert!(
        Engine
            .load(
                "SecRule REQUEST_METHOD \"@streq apple\" \"id:27903,phase:1,t:base64DecodeMissing\""
            )
            .is_err()
    );
}
