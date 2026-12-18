//! Legal public calls for the request-submission indirect native safety inventory.
use modsec::{Engine, GeoDatabase, Header, Outcome, Request};
use std::path::PathBuf;

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/geo-city.mmdb")
}

#[test]
fn geo_ownership_transfer_and_worker_lifecycle() {
    let db = GeoDatabase::open(&fixture()).unwrap();
    std::thread::spawn(move || {
        assert_eq!(
            db.lookup(b"200.249.12.31").unwrap().unwrap()["CITY"],
            b"Recife"
        );
        assert!(db.lookup(b"192.0.2.1").unwrap().is_none());
        drop(db);
        let local = GeoDatabase::open(&fixture()).unwrap();
        assert_eq!(
            local.lookup(b"::200.249.12.31").unwrap().unwrap()["COUNTRY_CODE"],
            b"BR"
        );
        drop(local);
    })
    .join()
    .unwrap();
}

#[test]
fn geo_shared_concurrent_lookup_and_errors() {
    let db = GeoDatabase::open(&fixture()).unwrap();
    std::thread::scope(|scope| {
        for _ in 0..8 {
            let db = &db;
            scope.spawn(move || {
                for _ in 0..64 {
                    assert_eq!(
                        db.lookup(b"200.249.12.31").unwrap().unwrap()["CITY"],
                        b"Recife"
                    );
                    for invalid in [
                        b"".as_slice(),
                        b"localhost",
                        b"\xff",
                        b"192.0.2.1",
                        b"200.249.12.31\0",
                    ] {
                        assert!(db.lookup(invalid).unwrap().is_none());
                    }
                }
            });
        }
    });
    assert!(GeoDatabase::open(&fixture().with_extension("missing")).is_err());
    assert!(GeoDatabase::open(&fixture().with_extension("ORIGIN.md")).is_err());
}

#[test]
fn submitted_reject_partial_and_boundary_compose_geo_and_detectors() {
    let ip = b"200.249.12.31";
    let over = b"200.249.12.31x";
    for action in ["Reject", "ProcessPartial"] {
        let rules = Engine.load(&format!(
            "SecRuleEngine On\nSecRequestBodyAccess On\nSecRequestBodyLimit {}\nSecRequestBodyLimitAction {action}\nSecGeoLookupDb {}\n\
             SecRule REQUEST_BODY \"@geoLookup\" \"id:827951,phase:2,pass,setvar:tx.geo_hit=1\"\n\
             SecRule REQUEST_BODY \"!@geoLookup\" \"id:827952,phase:2,pass,setvar:tx.geo_miss=1\"\n\
             SecRule REQUEST_BODY \"!@detectSQLi\" \"id:827953,phase:2,pass,setvar:tx.sqli_clear=1\"\n\
             SecRule REQUEST_BODY \"!@detectXSS\" \"id:827954,phase:2,pass,setvar:tx.xss_clear=1\"\n\
             SecRule GEO:CITY \"@streq Recife\" \"id:827955,phase:3,pass,setvar:tx.city=1\"\n\
             SecRule TX:sqli_clear \"!@detectSQLi\" \"id:827956,phase:3,pass,setvar:tx.later_sqli=1\"\n\
             SecRule TX:xss_clear \"!@detectXSS\" \"id:827957,phase:3,pass,setvar:tx.later_xss=1\"\n", ip.len(), fixture().display()
        )).unwrap();
        std::thread::scope(|scope| {
            for _ in 0..4 {
                let rules = &rules;
                scope.spawn(move || {
                    for body in [ip.as_slice(), over.as_slice()] {
                        let headers = [Header {
                            name: b"Content-Type",
                            value: b"text/plain",
                        }];
                        let mut tx = rules.transaction(Request::new("POST").with_headers(&headers));
                        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                        let submitted = tx.submit_request_body(body).unwrap();
                        let rejected = action == "Reject" && body.len() > ip.len();
                        assert_eq!(submitted.intervention_status, rejected.then_some(403));
                        assert_eq!(submitted.retained_len, if rejected { 0 } else { ip.len() });
                        // Moving the transaction after submission exercises Send with borrowed data.
                        std::thread::scope(|inner| {
                            inner
                                .spawn(move || {
                                    assert_eq!(
                                        tx.process_request_body().unwrap(),
                                        Outcome::Continue
                                    );
                                    assert_eq!(tx.tx_get("geo_hit").unwrap().is_some(), !rejected);
                                    assert_eq!(tx.tx_get("geo_miss").unwrap().is_some(), rejected);
                                    for key in ["sqli_clear", "xss_clear"] {
                                        assert_eq!(tx.tx_get(key).unwrap(), Some(b"1".as_slice()));
                                    }
                                    assert_eq!(
                                        tx.process_response_headers().unwrap(),
                                        Outcome::Continue
                                    );
                                    assert_eq!(tx.tx_get("city").unwrap().is_some(), !rejected);
                                    for key in ["later_sqli", "later_xss"] {
                                        assert_eq!(tx.tx_get(key).unwrap(), Some(b"1".as_slice()));
                                    }
                                    tx.process_logging().unwrap();
                                })
                                .join()
                                .unwrap();
                        });
                    }
                });
            }
        });
    }
}
