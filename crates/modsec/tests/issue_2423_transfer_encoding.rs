use modsec::{Engine, Header, Outcome, Request};

// Derived from the first three cases of ModSecurity 3.0.17's
// issue-2423-msg-in-chain.json. Keep the ordinary header values distinct.
#[test]
fn issue_2423_chained_request_headers_match_transfer_encoding() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_URI \"^.*$\" \"phase:2,deny,capture,id:1,msg:'MatchedVar On Msg: [%{MATCHED_VAR}]',logdata:'MatchedVar On LogData: %{MATCHED_VAR}',chain\"\n",
            "SecRule REQUEST_HEADERS \"^.*$\" \"status:437\"\n",
        ))
        .unwrap();
    for value in ["deflate", "gzip", "compress"] {
        let headers = [
            Header {
                name: b"Host",
                value: b"localhost",
            },
            Header {
                name: b"Content-Length",
                value: b"0",
            },
            Header {
                name: b"Transfer-Encoding",
                value: value.as_bytes(),
            },
        ];
        let request = Request::with_uri(b"GET", b"/match-this").with_headers(&headers);
        let mut tx = rules.transaction(request);
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Deny {
                status: 437,
                rule_id: 1
            }
        );
    }
}
