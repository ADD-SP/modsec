use modsec::{Engine, Outcome, Request, RequestVariables};

const NAMES: [&str; 2] = ["MSC_PCRE_ERROR", "MSC_PCRE_LIMITS_EXCEEDED"];

#[test]
fn ordinary_status_before_after_matches_misses_phases_and_reuse() {
    for source in [
        include_str!("../../../../verification/gaps/evidence/pcre-status/default.conf"),
        include_str!("../../../../verification/gaps/evidence/pcre-status/explicit.conf"),
    ] {
        let rules = Engine.load(source).unwrap();
        for uri in [b"/pear".as_slice(), b"/fig", b"/pear"] {
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            for phase in [1, 2] {
                for point in ["before", "after"] {
                    for name in NAMES {
                        let key = format!("{point}{phase}{name}");
                        assert_eq!(tx.tx_get(&key).unwrap(), Some(b"v0z".as_slice()));
                        assert_eq!(
                            tx.tx_get(&format!("count{key}")).unwrap(),
                            Some(b"1".as_slice())
                        );
                        assert_eq!(tx.tx_get(&format!("empty{key}")).unwrap(), None);
                    }
                }
            }
            assert_eq!(
                tx.tx_get("hit").unwrap(),
                (uri == b"/pear").then_some(b"1".as_slice())
            );
        }
    }
}

#[test]
fn scalar_resolution_is_present_zero_case_insensitive_and_not_keyed() {
    let request = Request::new("GET");
    for name in NAMES {
        let values = RequestVariables::resolve(&request, name.as_bytes()).unwrap();
        assert_eq!(values.len(), 1);
        assert_eq!(values[0].key, None);
        assert_eq!(values[0].bytes.as_ref(), b"0");
        assert_eq!(
            RequestVariables::resolve(&request, name.to_lowercase().as_bytes()).unwrap(),
            values
        );
        assert!(RequestVariables::resolve(&request, format!("{name}:label").as_bytes()).is_none());
    }
    let rules = Engine.load("SecRuleEngine On\nSecAction \"id:74100,phase:1,pass,nolog,setvar:tx.MSC_PCRE_ERROR=1,setvar:tx.MSC_PCRE_LIMITS_EXCEEDED=1\"\nSecRule MSC_PCRE_ERROR|MSC_PCRE_LIMITS_EXCEEDED \"@streq 0\" \"id:74101,phase:1,deny,status:409,nolog\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 409,
            rule_id: 74101
        }
    );
}

#[test]
fn malformed_status_selectors_and_unknown_names_are_not_silently_accepted() {
    for selector in [
        "MSC_PCRE_OTHER",
        "MSC_PCRE_ERROR:label",
        "MSC_PCRE_LIMITS_EXCEEDED:label",
    ] {
        assert!(
            Engine
                .load(&format!(
                    "SecRule {selector} \"@streq 0\" \"id:74102,phase:1,pass,nolog\"\n"
                ))
                .is_err(),
            "{selector}"
        );
    }
}

#[test]
fn invalid_transaction_expanded_regex_sets_error_and_continues_phase() {
    let rules = Engine
        .load(
            "SecRuleEngine On\n\
             SecRule ARGS:subject \"@rxGlobal %{ARGS:patt}\" \"id:74103,phase:2,pass,nolog\"\n\
             SecRule MSC_PCRE_ERROR \"@streq 1\" \"id:74104,phase:2,deny,status:409,nolog\"\n",
        )
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"POST", b"/?patt=%28&subject=wwww"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 409,
            rule_id: 74104,
        }
    );
}

#[test]
fn invalid_transaction_expanded_rx_sets_error_and_continues_phase() {
    let rules = Engine
        .load(
            "SecRuleEngine On\n\
             SecRule ARGS:subject \"@rx %{ARGS:patt}\" \"id:74105,phase:2,pass,nolog\"\n\
             SecRule MSC_PCRE_ERROR \"@streq 1\" \"id:74106,phase:2,deny,status:409,nolog\"\n",
        )
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"POST", b"/?patt=%28&subject=wwww"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 409,
            rule_id: 74106,
        }
    );
}
