use modsec::{Engine, GeoDatabase, Header, Outcome, Request};

#[test]
fn file_profile_public_load_supports_concurrent_geo_and_empty_detector_calls() {
    let root = std::env::temp_dir().join(format!(
        "modsec-file-profile-lifecycle-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).unwrap();
    let database = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/modsec/tests/fixtures/geo-city.mmdb");
    let profile = root.join("profile.conf");
    std::fs::write(
        &profile,
        format!(
            "SecRuleEngine On\nSecGeoLookupDb {}\n\
             SecRule REQUEST_HEADERS:X-Address \"@geoLookup\" \"id:73071,phase:1,pass\"\n\
             SecRule GEO:CITY \"@streq Recife\" \"id:73072,phase:1,pass\"\n\
             SecRule REQUEST_BODY \"!@detectSQLi\" \"id:73073,phase:2,pass,setvar:tx.empty_sqli=1\"\n\
             SecRule REQUEST_BODY \"!@detectXSS\" \"id:73074,phase:2,pass,setvar:tx.empty_xss=1\"\n",
            database.display()
        ),
    )
    .unwrap();

    let (rules, reads) = Engine.load_file_with_receipt(&profile).unwrap();
    assert_eq!(reads.len(), 1, "only the profile file was included");
    std::thread::scope(|scope| {
        for _ in 0..8 {
            let rules = &rules;
            scope.spawn(move || {
                for _ in 0..8 {
                    let headers = [Header {
                        name: b"X-Address",
                        value: b"200.249.12.31",
                    }];
                    let mut tx = rules.transaction(
                        Request::with_uri(b"GET", b"/local")
                            .with_headers(&headers)
                            .with_request_body(b""),
                    );
                    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
                    assert_eq!(tx.tx_get("empty_sqli").unwrap(), Some(b"1".as_slice()));
                    assert_eq!(tx.tx_get("empty_xss").unwrap(), Some(b"1".as_slice()));
                }
            });
        }
    });
    let database = GeoDatabase::open(&database).unwrap();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            let database = &database;
            scope.spawn(move || {
                assert_eq!(
                    database.lookup(b"200.249.12.31").unwrap().unwrap()["CITY"],
                    b"Recife"
                );
                assert!(database.lookup(b"").unwrap().is_none());
            });
        }
    });
    std::thread::spawn(move || {
        assert!(database.lookup(b"192.0.2.1").unwrap().is_none());
        drop(database);
    })
    .join()
    .unwrap();
    assert!(GeoDatabase::open(&root.join("absent.mmdb")).is_err());
    std::fs::remove_dir_all(root).unwrap();
}
