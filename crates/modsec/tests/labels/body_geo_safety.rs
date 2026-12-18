//! Legal public calls for native instrumentation; no fabricated FFI results.
use modsec::{Engine, GeoDatabase, GeoError, Header, Outcome, Request};
use std::path::PathBuf;

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/geo-city.mmdb")
}

fn hit_and_misses(db: &GeoDatabase) {
    let fields = db.lookup(b"200.249.12.31").unwrap().unwrap();
    assert_eq!(fields.get("CITY").unwrap(), b"Recife");
    assert_eq!(fields.get("COUNTRY_CODE").unwrap(), b"BR");
    for input in [
        b"".as_slice(),
        b"ordinary-name",
        b"\xff",
        b"a\0b",
        b"192.0.2.1",
    ] {
        assert_eq!(db.lookup(input).unwrap(), None, "{input:?}");
    }
}

#[test]
fn public_owner_transfer_shared_lookup_errors_and_composition() {
    // Open, use and destroy on a worker; then transfer a separately opened owner.
    std::thread::spawn(|| {
        let db = GeoDatabase::open(&fixture()).unwrap();
        hit_and_misses(&db);
        drop(db);
    })
    .join()
    .unwrap();
    let db = GeoDatabase::open(&fixture()).unwrap();
    std::thread::spawn(move || {
        hit_and_misses(&db);
        drop(db);
    })
    .join()
    .unwrap();

    let db = GeoDatabase::open(&fixture()).unwrap();
    std::thread::scope(|scope| {
        for _ in 0..8 {
            let db = &db;
            scope.spawn(move || {
                for _ in 0..64 {
                    hit_and_misses(db);
                }
            });
        }
    });
    let owned = db.lookup(b"200.249.12.31").unwrap().unwrap();
    drop(db);
    assert_eq!(owned.get("CITY").unwrap(), b"Recife");

    let dir = std::env::temp_dir().join(format!("modsec-body-geo-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let missing = dir.join("missing.mmdb");
    assert!(matches!(
        GeoDatabase::open(&missing),
        Err(GeoError::Backend(_))
    ));
    let empty = dir.join("empty.mmdb");
    std::fs::write(&empty, []).unwrap();
    assert!(matches!(
        GeoDatabase::open(&empty),
        Err(GeoError::Backend(_))
    ));
    let text = dir.join("ordinary.mmdb");
    std::fs::write(&text, b"ordinary non-database text").unwrap();
    assert!(matches!(
        GeoDatabase::open(&text),
        Err(GeoError::Backend(_))
    ));
    assert_eq!(
        GeoDatabase::open(std::path::Path::new("ordinary\0path")).unwrap_err(),
        GeoError::InvalidPath
    );
    std::fs::remove_dir_all(&dir).unwrap();

    let source = format!(
        "SecRuleEngine On\nSecRequestBodyAccess On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecGeoLookupDb {}\nSecRule REQUEST_BODY \"@geoLookup\" \"id:882001,phase:2,pass,log,msg:'request-hit',setvar:tx.req=1\"\nSecRule GEO:CITY \"@streq Recife\" \"id:882002,phase:2,pass,log,msg:'request-city',setvar:tx.city=1\"\nSecRule RESPONSE_BODY \"@geoLookup\" \"id:882003,phase:4,pass,log,msg:'response-hit',setvar:tx.res=1\"\nSecRule GEO:COUNTRY_CODE \"@streq BR\" \"id:882004,phase:5,pass,log,msg:'retained-country',setvar:tx.retained=1\"\n",
        fixture().display()
    );
    let rules = Engine.load(&source).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    std::thread::scope(|scope| {
        for _ in 0..4 {
            let rules = &rules;
            let headers = &headers;
            scope.spawn(move || {
                let mut tx = rules.transaction(
                    Request::new("POST")
                        .with_headers(headers)
                        .with_request_body(b"200.249.12.31"),
                );
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
                tx.attach_response_headers(headers).unwrap();
                assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
                tx.submit_response_body(b"200.249.12.31").unwrap();
                assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
                assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
                for key in ["req", "city", "res", "retained"] {
                    assert_eq!(tx.tx_get(key).unwrap(), Some(b"1".as_slice()));
                }
                assert_eq!(tx.messages().len(), 4);
            });
        }
    });
    drop(rules);
    println!(
        "public GEO: worker open/drop, owner move/drop, 8x64 shared hit/miss, owned result after drop, ordinary errors, 4 composed transactions"
    );
}
