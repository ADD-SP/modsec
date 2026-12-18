use modsec::{Engine, Outcome, Request};

#[test]
fn environment_named_value_absence_and_transaction_isolation_are_rule_visible() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ENV:SAFE_TOKEN \"@streq synthetic-only\" \"id:302701,phase:1,deny,status:418\"\n",
        ))
        .unwrap();

    let supplied = [(b"SAFE_TOKEN".as_slice(), b"synthetic-only".as_slice())];
    let mut with_value =
        rules.transaction(Request::with_uri(b"GET", b"/").with_environment(&supplied));
    assert_eq!(
        with_value.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 302701
        }
    );

    let mut absent = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);

    // An empty snapshot in a subsequent transaction does not inherit values.
    let mut next = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(next.process_request_headers().unwrap(), Outcome::Continue);
}

// These public-path checks exercise the detector FFI callers with explicitly
// supplied ordinary bytes, without consulting process environment state.
#[test]
fn explicit_env_values_reach_sqli_and_xss_detector_callers() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ENV:SAFE_SYNTHETIC \"@detectSQLi\" \"id:302711,phase:1,deny,status:403\"\n",
            "SecRule ENV:SAFE_SYNTHETIC \"@detectXSS\" \"id:302712,phase:1,deny,status:404\"\n",
        ))
        .unwrap();

    for value in [&b"x"[..], &b""[..]] {
        let environment = [(b"SAFE_SYNTHETIC".as_slice(), value)];
        let mut tx =
            rules.transaction(Request::with_uri(b"GET", b"/").with_environment(&environment));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    }

    let environment = [(b"SAFE_SYNTHETIC".as_slice(), b"plain".as_slice())];
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let mut tx = rules
                    .transaction(Request::with_uri(b"GET", b"/").with_environment(&environment));
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            })
            .join()
            .unwrap();
    });
}

// The geo operator is another downstream native caller. A documentation-only
// address is supplied explicitly; the fixture database is local and immutable.
#[test]
fn explicit_env_value_reaches_geo_lookup_caller() {
    let database = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/geo-city.mmdb");
    let rules = Engine
        .load(&format!(
            "SecRuleEngine On\nSecGeoLookupDb {database}\nSecRule ENV:SAFE_ADDRESS \"@geoLookup\" \"id:302713,phase:1,pass,nolog\"\n"
        ))
        .unwrap();
    let environment = [(b"SAFE_ADDRESS".as_slice(), b"192.0.2.1".as_slice())];
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/").with_environment(&environment));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}
