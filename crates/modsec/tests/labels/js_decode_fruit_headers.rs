use modsec::{Engine, Header, Outcome, Request};

// These are ordinary synthetic header values, not URI inputs. Native v3.0.17
// rule evaluation evidence and exact fixtures are indexed in the PR's §5.5 note.
#[test]
fn js_decode_matches_native_fruit_header_rules() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq apple\" \"id:82401,phase:1,deny,status:451,t:jsDecode\"\n",
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq peach\" \"id:82402,phase:1,deny,status:452,t:jsDecode\"\n",
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq Apple\" \"id:82403,phase:1,deny,status:453,t:jsDecode\"\n",
        ))
        .unwrap();

    for (value, expected) in [
        (br"\u0061pple".as_slice(), Some(82401)),
        (br"\u0041pple", Some(82403)),
        (br"\141pple", Some(82401)),
        (br"p\145ach", Some(82402)),
        (br"a\pple", Some(82401)),
        (br"a\p\p\l\e", Some(82401)),
        (br"\p\ea\c\h", Some(82402)),
        (br"\x61pple", Some(82401)),
        (b"apple", Some(82401)),
        (b"", None),
        (br"\uZZZZ", None),
    ] {
        let headers = [Header {
            name: b"X-Fruit",
            value,
        }];
        let request = Request::with_uri(b"GET", b"/fruit").with_headers(&headers);
        let mut tx = rules.transaction(request);
        let outcome = tx.process_request_headers().unwrap();
        match expected {
            Some(82401) => assert_eq!(
                outcome,
                Outcome::Deny {
                    status: 451,
                    rule_id: 82401
                }
            ),
            Some(82403) => assert_eq!(
                outcome,
                Outcome::Deny {
                    status: 453,
                    rule_id: 82403
                }
            ),
            Some(82402) => assert_eq!(
                outcome,
                Outcome::Deny {
                    status: 452,
                    rule_id: 82402
                }
            ),
            None => assert_eq!(outcome, Outcome::Continue),
            _ => unreachable!(),
        }
    }
}

// Isolated rule sets prevent an earlier successful predicate from concealing
// a wrong transformation result in ordering and t:none controls.
#[test]
fn js_decode_order_and_none_have_independent_public_assertions() {
    for (id, transform, target) in [
        (82411, "t:jsDecode,t:lowercase", "apple"),
        (82412, "t:lowercase,t:jsDecode", "Apple"),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@streq {target}\" \"id:{id},phase:1,deny,status:454,{transform}\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let headers = [Header {
            name: b"X-Fruit",
            value: br"\u0041PPLE",
        }];
        let request = Request::with_uri(b"GET", b"/fruit").with_headers(&headers);
        let mut tx = rules.transaction(request);
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 454,
                rule_id: id
            }
        );
    }

    for (id, input) in [(82413, br"\u0061pple".as_slice()), (82414, br"\141pple")] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@streq {}\" \"id:{id},phase:1,deny,status:455,t:none\"\n",
            String::from_utf8_lossy(input)
        );
        let rules = Engine.load(&source).unwrap();
        let headers = [Header {
            name: b"X-Fruit",
            value: input,
        }];
        let request = Request::with_uri(b"GET", b"/fruit").with_headers(&headers);
        let mut tx = rules.transaction(request);
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 455,
                rule_id: id
            }
        );
    }
}
