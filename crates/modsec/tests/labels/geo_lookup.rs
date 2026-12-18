use modsec::{Engine, Header, LoadErrorKind, Outcome, Request};

#[test]
fn transformed_multi_match_arguments_then_positive_geo_lookup_keep_geo_rule_path() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS_GET \"@detectSQLi\" \"id:277810,phase:1,pass,multiMatch,t:urlDecodeUni\"\n",
            "SecRule ARGS_GET \"@detectXSS\" \"id:277811,phase:1,pass,multiMatch,t:urlDecodeUni\"\n",
            "SecRule ARGS_GET \"@geoLookup\" \"id:277812,phase:1,pass\"\n",
            "SecRule GEO:COUNTRY_CODE \"!@streq ZZ\" \"id:277813,phase:1,deny,status:409\"\n",
        ))
        .unwrap();

    let mut tx = rules.transaction(Request::with_uri(
        b"GET",
        b"/search?first=plain&second=still-plain",
    ));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn unconfigured_database_is_a_nonmatch_for_present_byte_values() {
    for value in [b"linen".as_slice(), b"", b"\xff\0cloth"] {
        let headers = [Header {
            name: b"X-Textile",
            value,
        }];
        for (operator, deny) in [
            ("@geoLookup", false),
            ("@GeOlOoKuP   ", false),
            ("!@geoLookup", true),
        ] {
            let source = format!(
                "SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Textile \"{operator}\" \"id:277801,phase:1,deny,status:409\"\n"
            );
            let rules = Engine.load(&source).unwrap();
            for _ in 0..2 {
                let mut tx = rules
                    .transaction(Request::with_uri(b"GET", b"/textile").with_headers(&headers));
                assert_eq!(
                    tx.process_request_headers().unwrap(),
                    if deny {
                        Outcome::Deny {
                            status: 409,
                            rule_id: 277801,
                        }
                    } else {
                        Outcome::Continue
                    }
                );
            }
        }
    }
}

#[test]
fn missing_candidates_do_not_make_negated_lookup_match() {
    for target in ["REQUEST_HEADERS:X-Missing", "TX:missing", "TX:/^missing$/"] {
        let rules = Engine.load(&format!("SecRuleEngine On\nSecRule {target} \"!@geoLookup\" \"id:277802,phase:1,deny,status:409\"\n")).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/textile"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Continue,
            "{target}"
        );
    }
}

#[test]
fn scalar_tx_chain_and_later_phase_use_the_real_candidate_path() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@geoLookup\" \"id:277803,phase:1,pass,log,msg:'must not run',setvar:tx.bad=1\"\n",
        "SecRule REQUEST_METHOD \"!@geoLookup\" \"id:277804,phase:1,pass,log,msg:'chain',chain\"\n",
        "SecRule REQUEST_URI \"@streq /textile\" \"setvar:tx.textile=linen\"\n",
        "SecRule TX:textile \"!@geoLookup\" \"id:277805,phase:2,deny,status:410\"\n"
    )).unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/textile"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            [277804]
        );
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Deny {
                status: 410,
                rule_id: 277805
            }
        );
    }
}

#[test]
fn invalid_database_configuration_is_rejected_not_ignored() {
    for keyword in ["SecGeoLookupDb", "sEcGeOlOoKuPdB"] {
        let error = Engine
            .load(&format!("{keyword} /inert/not-a-database\n"))
            .unwrap_err();
        assert_eq!(error.kind(), LoadErrorKind::Configuration);
        assert!(
            std::error::Error::source(&error)
                .unwrap()
                .is::<modsec::GeoError>()
        );
    }
    assert!(Engine.load("SecGeoLookupDb\n").is_err());
}

fn fixture() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/geo-city.mmdb")
}

fn legacy_fixture() -> std::path::PathBuf {
    // Use only the installed, unmodified Appendix A fixture. Its third-party
    // redistribution terms are not established, so it must not be vendored.
    std::path::PathBuf::from("/opt/modsecurity-3.0.17/test/test-cases/data/geo/GeoIPCity.dat")
}

#[test]
fn legacy_geoip_city_database_populates_fields_and_handles_misses() {
    let legacy_path = legacy_fixture();
    let expected_sha = "53a17782d60818a1860fb9a8a140dc6fc6807f02b01aef6f75c15e0f8bfa1583";
    let digest = std::process::Command::new("sha256sum")
        .arg(&legacy_path)
        .output()
        .expect("sha256sum is available in the Appendix A Linux test environment");
    assert!(digest.status.success());
    assert!(String::from_utf8_lossy(&digest.stdout).starts_with(expected_sha));
    let rules = Engine
        .load(&format!(
            "SecRuleEngine On\nSecGeoLookupDb {}\n\
             SecRule REQUEST_HEADERS:X-Address \"@geoLookup\" \"id:281001,phase:1,pass,log\"\n\
             SecRule GEO:COUNTRY_CODE \"@streq US\" \"id:281002,phase:1,pass,log\"\n\
             SecRule GEO:COUNTRY_NAME \"@streq United States\" \"id:281003,phase:1,pass,log\"\n\
             SecRule GEO:CITY \"@streq El Segundo\" \"id:281004,phase:1,pass,log\"\n\
             SecRule GEO:POSTAL_CODE \"@streq 90245\" \"id:281005,phase:1,pass,log\"\n\
             SecRule GEO:LATITUDE \"@streq 33.916401\" \"id:281006,phase:1,pass,log\"\n\
             SecRule GEO:LONGITUDE \"@streq -118.403999\" \"id:281007,phase:1,pass,log\"\n\
             SecRule GEO:COUNTRY_CODE3 \"@streq USA\" \"id:281008,phase:1,pass,log\"\n\
             SecRule GEO:REGION \"@streq California\" \"id:281009,phase:1,pass,log\"\n\
             SecRule GEO:AREA_CODE \"@streq 310\" \"id:281010,phase:1,pass,log\"\n\
             SecRule GEO:DMA_CODE \"@streq 803\" \"id:281011,phase:1,pass,log\"\n",
            legacy_path.display()
        ))
        .unwrap();

    for (address, expected) in [("64.17.254.216", 11), ("192.0.2.1", 0)] {
        let headers = [Header {
            name: b"X-Address",
            value: address.as_bytes(),
        }];
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let ids: Vec<_> = tx
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect();
        if expected == 11 {
            assert_eq!(
                ids,
                [
                    281001, 281002, 281003, 281004, 281005, 281006, 281007, 281008, 281009, 281010,
                    281011
                ]
            );
        } else {
            assert!(ids.is_empty());
        }
    }

    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..8)
            .map(|_| {
                let rules = &rules;
                scope.spawn(move || {
                    for _ in 0..16 {
                        let headers = [Header {
                            name: b"X-Address",
                            value: b"64.17.254.216",
                        }];
                        let mut tx = rules
                            .transaction(Request::with_uri(b"GET", b"/").with_headers(&headers));
                        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                        assert_eq!(tx.messages().len(), 11);
                    }
                })
            })
            .collect();
        for worker in workers {
            worker.join().unwrap();
        }
    });
}

#[test]
fn configured_maxmind_lookup_populates_real_fields_and_drives_geo_rules() {
    let rules = Engine.load(&format!(
        "SecRuleEngine On\nSecGeoLookupDb {}\n         SecRule REQUEST_HEADERS:X-Address \"@geoLookup\" \"id:279301,phase:1,pass,setvar:tx.hit=1\"\n         SecRule GEO:COUNTRY_CODE \"@streq BR\" \"id:279302,phase:1,deny,status:409,msg:'%{{GEO.CITY}}'\"\n", fixture().display()
    )).unwrap();
    for (address, found) in [
        (b"200.249.12.31".as_slice(), true),
        (b"192.0.2.1", false),
        (b"::1", false),
        (b"", false),
        (b"not-an-address", false),
        (b"\xff\0", false),
        (b"200.249.12.31", true),
    ] {
        let headers = [Header {
            name: b"X-Address",
            value: address,
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        let result = tx.process_request_headers().unwrap();
        if found {
            assert_eq!(
                result,
                Outcome::Deny {
                    status: 409,
                    rule_id: 279302
                }
            );
            for (name, expected) in [
                ("COUNTRY_CODE", "BR"),
                ("COUNTRY_NAME", "Brazil"),
                ("COUNTRY_CONTINENT", "South America"),
                ("CITY", "Recife"),
                ("POSTAL_CODE", "50040090"),
                ("LATITUDE", "-8.051502"),
                ("LONGITUDE", "-34.874919"),
            ] {
                assert_eq!(tx.geo_value(name), Some(expected.as_bytes()), "{name}");
            }
            assert_eq!(
                tx.messages().last().unwrap().message.as_deref(),
                Some("Recife")
            );
        } else {
            assert_eq!(result, Outcome::Continue);
            assert_eq!(tx.geo_value("COUNTRY_CODE"), None);
        }
    }
}

#[test]
fn numeric_backend_boundary_errors_and_private_snapshot_lifetime() {
    use modsec::GeoDatabase;
    let source = fixture();
    let path =
        std::env::temp_dir().join(format!("modsec-geo-snapshot-{}.mmdb", std::process::id()));
    std::fs::copy(&source, &path).unwrap();
    let db = GeoDatabase::open(&path).unwrap();
    std::fs::write(&path, b"ordinary non-database text").unwrap();
    assert!(GeoDatabase::open(&path).is_err());
    std::fs::remove_file(&path).unwrap();
    for ip in [
        b"200.249.12.31".as_slice(),
        b"::200.249.12.31",
        b"200.249.12.255",
    ] {
        assert_eq!(db.lookup(ip).unwrap().unwrap()["COUNTRY_CODE"], b"BR");
    }
    for ip in [
        b"200.249.13.0".as_slice(),
        b"::1",
        b"192.0.2.1",
        b"localhost",
        b"200.249.12.31\0",
        b"\xff",
    ] {
        assert!(db.lookup(ip).unwrap().is_none());
    }
    assert!(GeoDatabase::open(std::path::Path::new("missing-local-geo-db")).is_err());
    assert_eq!(
        GeoDatabase::open(std::path::Path::new("nul\0path")).unwrap_err(),
        modsec::GeoError::InvalidPath
    );
}

#[test]
fn configured_geo_survives_miss_and_phases_but_not_transactions() {
    let rules = Engine.load(&format!(
        "SecRuleEngine On\nSecGeoLookupDb {}\n         SecRule REQUEST_HEADERS:X-Address \"@geoLookup\" \"id:279311,phase:1,pass\"\n         SecRule REQUEST_METHOD \"@geoLookup\" \"id:279312,phase:1,pass\"\n         SecRule GEO:CITY \"@streq Recife\" \"id:279313,phase:2,deny,status:410\"\n", fixture().display()
    )).unwrap();
    let headers = [Header {
        name: b"X-Address",
        value: b"200.249.12.31",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.geo_value("city"), Some(b"Recife".as_slice()));
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 410,
            rule_id: 279313
        }
    );
    let mut fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.process_request_body().unwrap(), Outcome::Continue);
}

#[test]
fn configured_database_and_rules_are_shareable_without_global_reload_state() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<modsec::GeoDatabase>();
    send_sync::<modsec::RuleSet>();
    let rules = Engine.load(&format!(
        "SecRuleEngine On\nSecGeoLookupDb {}\n         SecRule REQUEST_METHOD \"@geoLookup\" \"id:279321,phase:1,deny,status:411\"\n", fixture().display()
    )).unwrap();
    std::thread::scope(|scope| {
        for _ in 0..8 {
            let rules = &rules;
            scope.spawn(move || {
                for _ in 0..16 {
                    let mut tx = rules.transaction(Request::new("200.249.12.31"));
                    assert_eq!(
                        tx.process_request_headers().unwrap(),
                        Outcome::Deny {
                            status: 411,
                            rule_id: 279321
                        }
                    );
                }
            });
        }
    });
    assert!(Engine.load("SecGeoLookupDb missing-db\n").is_err());
    let mut tx = rules.transaction(Request::new("200.249.12.31"));
    assert!(matches!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny { .. }
    ));
}

#[test]
fn patterned_geo_without_lookup_has_no_candidates() {
    for target in ["GEO:/CITY/", "GEO|!GEO:/CITY/"] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecRule {target} \"@streq x\" \"id:279331,phase:1,deny\"\n"
            ))
            .unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    }
    assert!(Engine.load("SecGeoLookupDb \"missing\"\n").is_err());
}

#[test]
fn configured_transaction_can_move_across_scoped_threads() {
    let rules = Engine.load(&format!(
        "SecRuleEngine On\nSecGeoLookupDb {}\n         SecRule REQUEST_METHOD \"@geoLookup\" \"id:279341,phase:1,pass\"\n", fixture().display()
    )).unwrap();
    let mut tx = rules.transaction(Request::new("200.249.12.31"));
    let tx = std::thread::scope(|scope| {
        scope
            .spawn(move || {
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                tx
            })
            .join()
            .unwrap()
    });
    assert_eq!(tx.geo_value("CITY"), Some(b"Recife".as_slice()));
}

#[test]
fn configured_whole_and_excluded_geo_targets_preserve_member_identity() {
    for (target, hit) in [
        ("GEO", true),
        ("geo:city", true),
        ("GEO|!GEO:COUNTRY_CODE", true),
        ("GEO|!GEO:CITY", false),
        ("GEO:CITY|!GEO:CITY", false),
        ("GEO|!GEO", false),
        ("GEO:UNKNOWN", false),
    ] {
        let rules = Engine.load(&format!(
            "SecRuleEngine On\nSecGeoLookupDb {}\nSecRule REQUEST_METHOD \"@geoLookup\" \"id:279351,phase:1,pass\"\nSecRule {target} \"@streq Recife\" \"id:279352,phase:1,deny,status:412,setvar:tx.name=%{{MATCHED_VAR_NAME}},setvar:tx.value=%{{MATCHED_VAR}}\"\n", fixture().display()
        )).unwrap();
        for address in ["200.249.12.31", "192.0.2.1"] {
            let mut tx = rules.transaction(Request::new(address));
            let expected = hit && address == "200.249.12.31";
            assert_eq!(
                matches!(
                    tx.process_request_headers().unwrap(),
                    Outcome::Deny { status: 412, .. }
                ),
                expected,
                "{target} {address}"
            );
            assert_eq!(
                tx.tx_get("name").unwrap(),
                expected.then_some(b"GEO:CITY".as_slice())
            );
            assert_eq!(
                tx.tx_get("value").unwrap(),
                expected.then_some(b"Recife".as_slice())
            );
        }
    }
}

#[test]
fn unconfigured_lookup_evaluates_count_candidates_including_zero() {
    for target in [
        "&REQUEST_HEADERS:X-Textile",
        "&REQUEST_HEADERS:X-Missing",
        "&REQUEST_HEADERS:/^X-Textile$/",
        "&TX:missing",
    ] {
        for present in [false, true] {
            let headers = [Header {
                name: b"X-Textile",
                value: b"linen",
            }];
            for (operator, matched) in [("@geoLookup", false), ("!@geoLookup", true)] {
                let rules = Engine.load(&format!(
                    "SecRuleEngine On\nSecRule {target} \"{operator}\" \"id:277811,phase:1,deny,status:409\"\n"
                )).unwrap();
                let request = Request::with_uri(b"GET", b"/textile");
                let request = if present {
                    request.with_headers(&headers)
                } else {
                    request
                };
                let mut tx = rules.transaction(request);
                assert_eq!(
                    tx.process_request_headers().unwrap(),
                    if matched {
                        Outcome::Deny {
                            status: 409,
                            rule_id: 277811,
                        }
                    } else {
                        Outcome::Continue
                    },
                    "{target} {operator} present={present}"
                );
            }
        }
    }
}

#[test]
fn count_lookup_uses_transformations_and_preserves_transaction_reuse() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:277812,phase:1,pass,setvar:tx.textile=linen\"\n",
        "SecRule &TX:textile \"!@geoLookup\" \"id:277813,phase:1,pass,t:hexEncode,setvar:tx.count_hit=1\"\n",
        "SecRule &REQUEST_HEADERS:X-Missing \"!@geoLookup\" \"id:277814,phase:2,deny,status:410,t:hexEncode,chain\"\n",
        "SecRule TX:count_hit \"@streq 1\" \"t:none\"\n"
    )).unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/textile"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Deny {
                status: 410,
                rule_id: 277814
            }
        );
    }
}

#[test]
fn geo_patterns_counts_and_exclusions_follow_native_selector_identity() {
    for (target, operand, identity, hit, miss) in [
        ("GEO:/city/", "Recife", "GEO:CITY", true, false),
        (
            "GEO:'/^(?:CITY|POSTAL_CODE)$/'",
            "Recife",
            "GEO:CITY",
            true,
            false,
        ),
        ("GEO:/(?-i)city/", "Recife", "", false, false),
        ("GEO|!GEO:/city/", "Recife", "", false, false),
        ("GEO:CITY|!GEO:/CITY/", "Recife", "GEO:CITY", true, false),
        ("GEO:CITY|!GEO", "Recife", "GEO:CITY", true, false),
        ("GEO:CITY|!GEO:city", "Recife", "GEO:CITY", true, false),
        ("&GEO", "7", "GEO", true, false),
        ("&geo:city", "1", "GEO:city", true, false),
        ("&GEO:/country/", "3", "GEO:regex(country)", true, false),
        ("&GEO|!GEO:CITY", "7", "GEO", true, false),
        ("&GEO:/CITY/|!GEO", "1", "GEO:regex(CITY)", true, false),
        ("&GEO:/CITY/|!GEO:/CITY/", "0", "", false, false),
        ("&GEO:UNKNOWN", "0", "GEO:UNKNOWN", true, true),
        ("&GEO:/unknown/", "0", "GEO:regex(unknown)", true, true),
        ("GEO:CITY|&GEO:CITY", "1", "GEO:CITY", true, false),
        ("&GEO:COUNTRY_CODE|&GEO:CITY", "1", "GEO:CITY", true, false),
        ("&GEO:CITY|GEO:/city/", "Recife", "GEO:CITY", true, false),
    ] {
        let rules = Engine.load(&format!(
            "SecRuleEngine On\nSecGeoLookupDb {}\nSecRule REQUEST_METHOD \"@geoLookup\" \"id:280501,phase:1,pass\"\nSecRule {target} \"@streq {operand}\" \"id:280502,phase:1,pass,setvar:tx.name=%{{MATCHED_VAR_NAME}},setvar:tx.value=%{{MATCHED_VAR}},msg:'%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}'\"\n", fixture().display()
        )).unwrap();
        for (address, matched) in [("200.249.12.31", hit), ("192.0.2.1", miss)] {
            let mut tx = rules.transaction(Request::new(address));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.tx_get("name").unwrap(),
                matched.then_some(identity.as_bytes()),
                "{target} {address}"
            );
            assert_eq!(
                tx.tx_get("value").unwrap(),
                matched.then_some(operand.as_bytes()),
                "{target} {address}"
            );
            if matched {
                assert_eq!(
                    tx.messages().last().unwrap().message.as_deref(),
                    Some(format!("{identity}={operand}").as_str()),
                    "{target}"
                );
            }
        }
    }
}

#[test]
fn geo_selector_errors_are_not_silently_ignored() {
    for target in ["!&GEO", "&!GEO", "GEO:", "&GEO:", "GEO:/CITY|POSTAL_CODE/"] {
        assert!(
            Engine
                .load(&format!(
                    "SecRule {target} \"@streq 0\" \"id:280503,phase:1,pass\"\n"
                ))
                .is_err(),
            "{target}"
        );
    }
}

#[test]
fn geo_count_and_pattern_survive_a_later_miss_and_phase_boundary() {
    let rules = Engine.load(&format!(
        "SecRuleEngine On\nSecGeoLookupDb {}\nSecRule REQUEST_HEADERS:X-Address \"@geoLookup\" \"id:280504,phase:1,pass\"\nSecRule REQUEST_METHOD \"@geoLookup\" \"id:280505,phase:1,pass\"\nSecRule &GEO:/country/ \"@eq 33\" \"id:280506,phase:1,pass,t:hexEncode,setvar:tx.count=%{{MATCHED_VAR}}\"\nSecRule GEO:/city/ \"@streq Recife\" \"id:280507,phase:2,deny,status:413,chain\"\nSecRule &GEO:CITY \"@streq 1\"\n", fixture().display()
    )).unwrap();
    let headers = [Header {
        name: b"X-Address",
        value: b"200.249.12.31",
    }];
    for present in [true, false, true] {
        let request = Request::new("192.0.2.1");
        let request = if present {
            request.with_headers(&headers)
        } else {
            request
        };
        let mut tx = rules.transaction(request);
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        // Hexadecimal encoding turns the decimal count 3 into numeric 33.
        assert_eq!(
            tx.tx_get("count").unwrap(),
            present.then_some(b"33".as_slice())
        );
        assert_eq!(
            matches!(
                tx.process_request_body().unwrap(),
                Outcome::Deny { status: 413, .. }
            ),
            present
        );
    }
}

#[test]
fn geo_multi_field_patterns_retain_dictionary_order_and_all_actions() {
    for (target, expected_name, expected_value, times) in [
        (
            "GEO:/country/",
            "GEO:COUNTRY_CONTINENT",
            "South America",
            "3",
        ),
        ("GEO", "GEO:LONGITUDE", "-34.874919", "7"),
        (
            "GEO:/country/|!GEO:COUNTRY_CODE",
            "GEO:COUNTRY_CONTINENT",
            "South America",
            "2",
        ),
        (
            "&GEO:'/^(CITY|POSTAL_CODE)$/'",
            "GEO:regex(^(CITY|POSTAL_CODE)$)",
            "2",
            "1",
        ),
    ] {
        let rules = Engine.load(&format!(
            "SecRuleEngine On\nSecGeoLookupDb {}\nSecRule REQUEST_METHOD \"@geoLookup\" \"id:280508,phase:1,pass\"\nSecRule {target} \"@rx .\" \"id:280509,phase:1,pass,setvar:tx.times=+1,setvar:tx.name=%{{MATCHED_VAR_NAME}},setvar:tx.value=%{{MATCHED_VAR}}\"\n", fixture().display()
        )).unwrap();
        let mut tx = rules.transaction(Request::new("200.249.12.31"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.tx_get("name").unwrap(),
            Some(expected_name.as_bytes()),
            "{target}"
        );
        assert_eq!(
            tx.tx_get("value").unwrap(),
            Some(expected_value.as_bytes()),
            "{target}"
        );
        assert_eq!(
            tx.tx_get("times").unwrap(),
            Some(times.as_bytes()),
            "{target}"
        );
    }
}

#[test]
fn ignored_geo_operand_is_accepted_without_expansion_or_state_leak() {
    for operand in ["cloth", "TestCase", "%{TX:missing}", "linen cotton"] {
        for (negation, expected) in [
            ("", Outcome::Continue),
            (
                "!",
                Outcome::Deny {
                    status: 409,
                    rule_id: 286101,
                },
            ),
        ] {
            let rules = Engine.load(&format!(
                "SecRuleEngine On\nSecRule REQUEST_METHOD \"{negation}@geoLookup {operand}\" \"id:286101,phase:1,deny,status:409\"\n"
            )).unwrap();
            for method in [b"GET".as_slice(), b"", b"POST"] {
                let mut tx = rules.transaction(Request::with_uri(method, b"/"));
                assert_eq!(tx.process_request_headers().unwrap(), expected);
            }
        }
    }
}

#[test]
fn ignored_geo_operand_keeps_configured_lookup_and_field_effects() {
    for operand in ["cloth", "%{TX:missing}", "linen cotton"] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecGeoLookupDb {}\nSecRule REQUEST_METHOD \"@geoLookup {operand}\" \"id:286102,phase:1,pass,log\"\n",
                fixture().display()
            ))
            .unwrap();
        for (input, hit) in [(b"200.249.12.31".as_slice(), true), (b"", false)] {
            let mut tx = rules.transaction(Request::with_uri(input, b"/"));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(!tx.messages().is_empty(), hit);
            assert_eq!(
                tx.geo_value("COUNTRY_CODE"),
                hit.then_some(b"BR".as_slice())
            );
        }
    }
}

#[test]
fn standalone_shared_database_returns_owned_results_across_threads() {
    use modsec::GeoDatabase;
    use std::sync::{Arc, Barrier};

    let db = Arc::new(GeoDatabase::open(&fixture()).unwrap());
    assert_eq!(db.as_ref(), db.as_ref());
    assert_ne!(db.as_ref(), &GeoDatabase::open(&fixture()).unwrap());
    let start = Arc::new(Barrier::new(8));
    let workers: Vec<_> = (0..8)
        .map(|_| {
            let db = Arc::clone(&db);
            let start = Arc::clone(&start);
            std::thread::spawn(move || {
                start.wait();
                let mut retained = Vec::new();
                for _ in 0..64 {
                    for address in [
                        b"200.249.12.31".as_slice(),
                        b"::200.249.12.31",
                        b"200.249.12.255",
                    ] {
                        let fields = db.lookup(address).unwrap().unwrap();
                        assert_eq!(fields["CITY"], b"Recife");
                        assert_eq!(fields["COUNTRY_CODE"], b"BR");
                        retained.push(fields);
                    }
                    for address in [
                        b"".as_slice(),
                        b"localhost",
                        b"\xff",
                        b"200.249.12.31\0",
                        b"200.249.13.0",
                        b"::1",
                    ] {
                        assert_eq!(db.lookup(address).unwrap(), None);
                    }
                    assert!(GeoDatabase::open(&fixture().with_extension("missing")).is_err());
                }
                retained
            })
        })
        .collect();
    drop(db);
    let results: Vec<_> = workers
        .into_iter()
        .flat_map(|w| w.join().unwrap())
        .collect();
    // The final worker has closed the database. No returned field borrows it.
    assert_eq!(results.len(), 8 * 64 * 3);
    for fields in results {
        assert_eq!(fields["CITY"], b"Recife");
        assert_eq!(fields["COUNTRY_CODE"], b"BR");
    }

    let db = GeoDatabase::open(&fixture()).unwrap();
    std::thread::spawn(move || {
        assert_eq!(
            db.lookup(b"200.249.12.31").unwrap().unwrap()["CITY"],
            b"Recife"
        );
        // Close on a thread different from open.
    })
    .join()
    .unwrap();
}
