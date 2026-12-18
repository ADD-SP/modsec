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

/// Keep the lookup input alive independently of the discarded over-limit body.
/// This exercises the successful native returned-slice path, not just a GEO miss.
#[test]
fn omitted_overflow_live_header_geo_shared_and_transferred() {
    let rules = Engine
        .load(&format!(
            "SecRuleEngine On\nSecRequestBodyAccess On\nSecRequestBodyLimit 4\nSecGeoLookupDb {}\n\
             SecRule REQUEST_HEADERS:X-Address \"@geoLookup\" \"id:827961,phase:2,pass,setvar:tx.hit=1\"\n\
             SecRule GEO:CITY \"@streq Recife\" \"id:827962,phase:2,pass,setvar:tx.city=1\"\n\
             SecRule REQUEST_HEADERS:X-Address \"!@detectSQLi\" \"id:827963,phase:2,pass,setvar:tx.sqli=1\"\n\
             SecRule REQUEST_HEADERS:X-Address \"!@detectXSS\" \"id:827964,phase:2,pass,setvar:tx.xss=1\"\n\
             SecRule GEO:CITY \"@streq Recife\" \"id:827965,phase:3,pass,setvar:tx.later_city=1\"\n",
            fixture().display()
        ))
        .unwrap();
    let rendezvous = std::sync::Barrier::new(4);
    std::thread::scope(|scope| {
        for worker in 0..4 {
            let rules = &rules;
            let rendezvous = &rendezvous;
            scope.spawn(move || {
                for iteration in 0..8 {
                    // Rendezvous before fallible/asserting operations: a failed
                    // worker must not leave others waiting at a later barrier.
                    // Only the first iteration synchronizes; later iterations
                    // intentionally overlap transaction creation and cleanup.
                    if iteration == 0 {
                        rendezvous.wait();
                    }
                    let hit = (worker + iteration) % 2 == 0;
                    let address: &[u8] = if hit { b"200.249.12.31" } else { b"192.0.2.1" };
                    let headers = [Header {
                        name: b"X-Address",
                        value: address,
                    }];
                    let body: &[u8] = if iteration % 2 == 0 {
                        b"abcd"
                    } else {
                        b"abcde"
                    };
                    let mut tx = rules.transaction(Request::new("POST").with_headers(&headers));
                    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                    let submitted = tx.submit_request_body(body).unwrap();
                    assert_eq!(submitted.intervention_status, None);
                    assert_eq!(submitted.retained_len, if body.len() == 4 { 4 } else { 0 });
                    // The borrowed header and body outlive the destination
                    // thread, and rules outlive every transaction using them.
                    std::thread::scope(|inner| {
                        inner
                            .spawn(move || {
                                if worker % 2 == 0 {
                                    std::thread::yield_now();
                                }
                                assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
                                for key in ["hit", "city"] {
                                    assert_eq!(tx.tx_get(key).unwrap().is_some(), hit);
                                }
                                for key in ["sqli", "xss"] {
                                    assert_eq!(tx.tx_get(key).unwrap(), Some(b"1".as_slice()));
                                }
                                assert_eq!(
                                    tx.process_response_headers().unwrap(),
                                    Outcome::Continue
                                );
                                assert_eq!(tx.tx_get("later_city").unwrap().is_some(), hit);
                                tx.process_logging().unwrap();
                            })
                            .join()
                            .unwrap();
                    });
                }
            });
        }
    });
    drop(rules);
}

#[test]
fn geo_copied_fields_survive_owner_drop_on_destination_thread() {
    let db = GeoDatabase::open(&fixture()).unwrap();
    let fields = std::thread::spawn(move || {
        let fields = db.lookup(b"200.249.12.31").unwrap().unwrap();
        drop(db);
        // Safe API returns owned bytes, not a borrowed native slice.
        assert_eq!(fields["CITY"], b"Recife");
        fields
    })
    .join()
    .unwrap();
    assert_eq!(fields["COUNTRY_CODE"], b"BR");
    assert_eq!(fields["CITY"], b"Recife");
}
