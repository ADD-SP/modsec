use modsec::{Engine, LoadErrorKind, Observation};

const SAMPLE: &str =
    "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\"";

/// The public loading and transaction API handles the required three requests.
/// ```
/// use modsec::{Engine, Observation};
/// let engine = Engine::new();
/// let rules = engine.load_rules("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\"").unwrap();
/// let mut get = engine.transaction(&rules, b"GET", b"/example");
/// assert_eq!(get.process_request_headers(), None);
/// let mut post = engine.transaction(&rules, b"POST", b"/example");
/// assert_eq!(post.process_request_headers(), Some(Observation { rule_id: 1001, status: 403 }));
/// let mut get_again = engine.transaction(&rules, b"GET", b"/example");
/// assert_eq!(get_again.process_request_headers(), None);
/// ```
#[test]
fn exact_sample_via_public_api_and_independent_transactions() {
    let engine = Engine::new();
    let rules = engine.load_rules(SAMPLE).unwrap();
    for (method, expected) in [
        (b"GET".as_slice(), None),
        (
            b"POST",
            Some(Observation {
                rule_id: 1001,
                status: 403,
            }),
        ),
        (b"GET", None),
    ] {
        let mut tx = engine.transaction(&rules, method, b"/example");
        assert_eq!(tx.process_request_headers(), expected);
        assert_eq!(tx.path(), b"/example");
    }
}

#[test]
fn supports_configurable_method_id_and_status() {
    let engine = Engine::new();
    let rules = engine.load_rules("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq PATCH\" \"id:77,phase:1,deny,status:451\"").unwrap();
    let mut tx = engine.transaction(&rules, b"PATCH", b"/");
    assert_eq!(
        tx.process_request_headers(),
        Some(Observation {
            rule_id: 77,
            status: 451
        })
    );
}

#[test]
fn unsupported_syntax_has_typed_error_and_source_location() {
    let error = Engine::new()
        .load_rules("SecRuleEngine On\nSecRule REQUEST_URI nope")
        .unwrap_err();
    assert_eq!(error.kind(), LoadErrorKind::Syntax);
    assert_eq!(error.location().map(|(line, _)| line), Some(2));
    assert!(std::error::Error::source(&error).is_none());
}

#[test]
fn numeric_overflow_has_distinct_typed_error() {
    let error = Engine::new().load_rules("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:18446744073709551616,phase:1,deny,status:403\"").unwrap_err();
    assert_eq!(error.kind(), LoadErrorKind::NumericRange);
    assert_eq!(error.location().map(|(line, _)| line), Some(2));
    assert!(std::error::Error::source(&error).is_some());
    let status = Engine::new().load_rules("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1,phase:1,deny,status:4294967296\"").unwrap_err();
    assert_eq!(status.kind(), LoadErrorKind::NumericRange);
    assert_eq!(status.location().map(|(line, _)| line), Some(2));
    assert!(std::error::Error::source(&status).is_some());
}
