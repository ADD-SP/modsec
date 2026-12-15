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
        ))
        .unwrap();

    for (value, expected) in [
        (br"\u0061pple".as_slice(), Some(82401)),
        (br"\u0041pple", None),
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
